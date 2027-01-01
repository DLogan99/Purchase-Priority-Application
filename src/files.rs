//! Safe CSV export and bounded CSV reading, shared with no UI.
#![cfg(unix)]

use crate::storage::{self, SavedState};
use std::path::{Path, PathBuf};

/// File name to suggest in the export dialog.
pub const EXPORT_NAME: &str = "purchase-register.csv";

// Resolve existing symlinks even when the final file does not exist yet.
fn resolve_export_path(path: &std::path::Path, depth: usize) -> std::io::Result<PathBuf> {
    use std::path::Component;
    if depth > 40 {
        return Err(std::io::Error::other("Too many symbolic links"));
    }
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut resolved = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::RootDir | Component::Prefix(_) => resolved.push(component.as_os_str()),
            Component::CurDir => (),
            Component::ParentDir => {
                resolved.pop();
            }
            Component::Normal(name) => {
                let next = resolved.join(name);
                match std::fs::symlink_metadata(&next) {
                    Ok(meta) if meta.file_type().is_symlink() => {
                        let link = std::fs::read_link(&next)?;
                        let target = if link.is_absolute() {
                            link
                        } else {
                            resolved.join(link)
                        };
                        resolved = resolve_export_path(&target, depth + 1)?;
                    }
                    Ok(_) => resolved = next,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => resolved = next,
                    Err(e) => return Err(e),
                }
            }
        }
    }
    Ok(resolved)
}

// Write beside the destination and rename only after a complete write. This avoids
// truncating an existing file through a link or leaving a partial CSV on failure.

fn write_export(
    path: &std::path::Path,
    snapshot: &std::path::Path,
    bytes: &[u8],
    overwrite_confirmed: bool,
) -> std::io::Result<()> {
    use std::io::{Error, ErrorKind, Write};
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    if resolve_export_path(path, 0)? == resolve_export_path(snapshot, 0)? {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "Choose a file other than the application data file.",
        ));
    }
    if let (Ok(target), Ok(data)) = (std::fs::metadata(path), std::fs::metadata(snapshot)) {
        if target.dev() == data.dev() && target.ino() == data.ino() {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "The selected file is linked to the application data file.",
            ));
        }
    }
    if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "Choose a regular file instead of a symbolic link.",
        ));
    }
    // The GTK file chooser asked before overwriting; here the caller reports the answer.
    if !overwrite_confirmed && std::fs::symlink_metadata(path).is_ok() {
        return Err(already_exists());
    }
    let parent = path
        .parent()
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "Missing destination directory."))?;
    for _ in 0..100 {
        let temp = parent.join(format!(
            ".ppa-export-{}-{}.tmp",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let mut file = match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temp)
        {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let result = (|| {
            file.write_all(bytes)?;
            file.sync_all()?;
            if overwrite_confirmed {
                return std::fs::rename(&temp, path);
            }
            // Linking cannot overwrite a file that appeared after the check above.
            match std::fs::hard_link(&temp, path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => Err(already_exists()),
                // Some file systems, such as FAT, have no hard links.
                Err(_) if std::fs::symlink_metadata(path).is_err() => std::fs::rename(&temp, path),
                Err(e) => Err(e),
            }
        })();
        // Gone already after a rename; otherwise it is a leftover.
        let _ = std::fs::remove_file(&temp);
        return result;
    }
    Err(Error::new(
        ErrorKind::AlreadyExists,
        "Cannot create a temporary export file.",
    ))
}

fn already_exists() -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "The file already exists.",
    )
}

/// Write `state` to `destination` as a CSV backup; `register` is the data file in use.
///
/// Step 4: pass `overwrite_confirmed = true` only if the user agreed to replace this exact path.
/// The file dialog's own question counts, so do not ask twice. Until the swap (step 8), also
/// refuse the released app's register, as `refuse_released` in the preview does. Show an error
/// under the title "Export failed".
pub fn export_csv(
    state: &SavedState,
    destination: &Path,
    register: &Path,
    overwrite_confirmed: bool,
) -> Result<(), String> {
    let csv = storage::export_csv(state)?;
    write_export(destination, register, csv.as_bytes(), overwrite_confirmed)
        .map_err(|error| format!("Cannot write {}: {error}", destination.display()))
}

/// Read and fully validate a CSV backup. Nothing on disk changes.
///
/// Step 4: show an error under the title "Restore failed". Otherwise ask "Replace the current
/// register and settings with this backup? The restored data will be saved automatically." and,
/// if accepted, hand the state to the session, which must keep the local register's revision.
pub fn read_backup(path: &Path) -> Result<SavedState, String> {
    use std::io::Read;
    let file =
        std::fs::File::open(path).map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
    let mut csv = String::new();
    file.take(48 * 1024 * 1024 + 1)
        .read_to_string(&mut csv)
        .map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    storage::import_csv(&csv)
}
