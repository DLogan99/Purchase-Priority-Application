//! What keeps the preview apart from the released app. Goes away at the swap (step 8 of #78).

use std::{
    env,
    fs::{self, DirBuilder, OpenOptions},
    io::{ErrorKind, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Component, Path, PathBuf},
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
    let folder = path.parent().unwrap_or(Path::new("/"));
    if !apart_from_released(folder) {
        let error = "this folder belongs to the released application";
        return Err(std::io::Error::other(error));
    }
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    refuse_released(path).map_err(std::io::Error::other)?;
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

/// Creating `folder` also creates its missing parents. None of them may be the released app's.
fn apart_from_released(folder: &Path) -> bool {
    // Where a path leads once its missing folders exist. None if it goes back up through one.
    let resolve = |path: &Path| {
        let (real, existing) = path
            .ancestors()
            .find_map(|existing| Some((existing.canonicalize().ok()?, existing)))?;
        let missing = path.strip_prefix(existing).ok()?;
        let plain = missing
            .components()
            .all(|part| matches!(part, Component::Normal(_)));
        plain.then(|| real.join(missing))
    };
    resolve(folder).is_some_and(|folder| {
        data_folders()
            .filter_map(|data| resolve(&data.join("ppa")))
            .all(|released| !folder.starts_with(released))
    })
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
    // Saving would create a missing folder, and that could be the released app's.
    let Some(real) = resolve(path) else {
        return Err(format!("The folder of {} does not exist.", path.display()));
    };
    let identity = |path: &Path| fs::metadata(path).ok().map(|m| (m.dev(), m.ino()));
    for released in data_folders().map(|folder| folder.join("ppa/state.ppa")) {
        if path == released
            || resolve(&released).is_some_and(|released| released == real)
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
