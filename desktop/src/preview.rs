//! What keeps the preview apart from the released app. Goes away at the swap (step 8 of #78).

use std::{
    env,
    fs::{self, DirBuilder, OpenOptions},
    io::{ErrorKind, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

const DEMO: &str = include_str!("../demo.ppa");

/// The register to open: PPA_DATA_FILE, or a preview register that starts as a demo.
pub fn data_file() -> Result<PathBuf, String> {
    if let Some(path) = env::var_os("PPA_DATA_FILE").filter(|p| !p.is_empty()) {
        return Ok(path.into());
    }
    let path = data_folders()
        .next()
        .ok_or("HOME or XDG_DATA_HOME must be set to a full path.")?
        .join("ppa-preview/state.ppa");
    create_demo(&path).map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    Ok(path)
}

/// Possible user data folders, in order of preference.
fn data_folders() -> impl Iterator<Item = PathBuf> {
    let folder = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    [
        folder("XDG_DATA_HOME"),
        folder("HOME").map(|home| home.join(".local/share")),
    ]
    .into_iter()
    .flatten()
}

/// Write the demo register if nothing has the name yet.
fn create_demo(path: &Path) -> std::io::Result<()> {
    if fs::symlink_metadata(path).is_ok() {
        return Ok(());
    }
    refuse_released(path).map_err(std::io::Error::other)?;
    let folder = path.parent().unwrap_or(Path::new("/"));
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let temporary = folder.join(format!(".demo.{}.tmp", std::process::id()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temporary)?;
    let result = file
        .write_all(DEMO.as_bytes())
        .and_then(|()| file.sync_all())
        // Linking never replaces a file, and the name never holds half a register.
        .and_then(|()| fs::hard_link(&temporary, path));
    let _ = fs::remove_file(&temporary);
    match result {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
        other => other,
    }
}

/// Until the switch to Slint, the register of the released app is off limits, under any name.
pub fn refuse_released(path: &Path) -> Result<(), String> {
    // The file may not exist yet, so its folder also counts.
    let resolve = |path: &Path| {
        path.canonicalize().ok().or_else(|| {
            let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
            let parent = parent.unwrap_or(Path::new(".")).canonicalize().ok()?;
            Some(parent.join(path.file_name()?))
        })
    };
    let identity = |path: &Path| fs::metadata(path).ok().map(|m| (m.dev(), m.ino()));
    for released in data_folders().map(|folder| folder.join("ppa/state.ppa")) {
        if path == released
            || resolve(path).is_some_and(|p| Some(p) == resolve(&released))
            || identity(path).is_some_and(|i| Some(i) == identity(&released))
        {
            return Err(format!(
                "{} is the register of the released application. The preview does not touch it. Use another file.",
                path.display()
            ));
        }
    }
    Ok(())
}
