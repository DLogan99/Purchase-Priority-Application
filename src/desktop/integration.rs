//! Optional desktop registration for Linux taskbars and application menus.

use super::{cs, ffi::*, null_mut};
use std::{
    env,
    fs::{self, OpenOptions},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

pub const APP_ID: &str = "io.github.dlogan99.PurchasePriority";
pub const APP_ID_C: &[u8] = b"io.github.dlogan99.PurchasePriority\0";
const DESKTOP: &str = include_str!("../../packaging/ppa.desktop");
const ICON: &str = include_str!("../../packaging/ppa.svg");
const DESKTOP_MARKER: &str = "X-PPA-Managed=true";
const ICON_MARKER: &str = "<!-- Purchase Priority Application -->";

/// Set the same identity for GTK, X11 and the installed desktop entry.
pub unsafe fn create_window() -> (Widget, Ptr) {
    let id = cs(APP_ID);
    // G_APPLICATION_NON_UNIQUE allows independent sessions.
    let application = gtk_application_new(id.as_ptr(), 1 << 5);
    let mut error = null_mut();
    let registered =
        !application.is_null() && g_application_register(application, null_mut(), &mut error) != 0;
    let (window, application) = if registered {
        (gtk_application_window_new(application), application)
    } else {
        if !error.is_null() {
            g_error_free(error);
        }
        if !application.is_null() {
            g_object_unref(application);
        }
        (gtk_window_new(0), null_mut())
    };
    gtk_window_set_wmclass(window, id.as_ptr(), id.as_ptr());
    (window, application)
}

fn data_home() -> Result<PathBuf, String> {
    if let Some(path) = env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
        if path.is_absolute() {
            return Ok(path);
        }
    }
    env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .map(|p| p.join(".local/share"))
        .ok_or_else(|| "Cannot determine the user data directory.".into())
}

// Desktop Entry values are unescaped before Exec arguments are parsed.
fn exec_argument(path: &Path) -> Result<String, String> {
    let path = path
        .to_str()
        .ok_or("The executable path is not valid UTF-8.")?;
    if path.chars().any(char::is_control) {
        return Err("The executable path contains control characters.".into());
    }
    let mut quoted = String::from("\"");
    for c in path.chars() {
        match c {
            '%' => quoted.push_str("%%"),
            '\\' => quoted.push_str("\\\\\\\\"),
            '"' | '$' | '\u{60}' => {
                quoted.push_str("\\\\");
                quoted.push(c);
            }
            _ => quoted.push(c),
        }
    }
    quoted.push('"');
    Ok(quoted)
}

fn existing(path: &Path, marker: &str) -> Result<Option<String>, String> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() && meta.len() <= 1_048_576 => {
            let contents = fs::read_to_string(path)
                .map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
            if !contents.lines().any(|line| line == marker) {
                return Err(format!(
                    "{} belongs to another application.",
                    path.display()
                ));
            }
            Ok(Some(contents))
        }
        Ok(_) => Err(format!("Cannot replace {}.", path.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Cannot inspect {}: {e}", path.display())),
    }
}

fn write_managed(path: &Path, contents: &str, previous: Option<&str>) -> Result<(), String> {
    if previous == Some(contents) {
        return Ok(());
    }
    let parent = path.parent().ok_or("Invalid integration path.")?;
    fs::create_dir_all(parent).map_err(|e| format!("Cannot create {}: {e}", parent.display()))?;
    let mut temporary = None;
    for suffix in 0..32 {
        let candidate = parent.join(format!(
            ".ppa-integration-{}-{suffix}.tmp",
            std::process::id()
        ));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => {
                temporary = Some((candidate, file));
                break;
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("Cannot write {}: {e}", path.display())),
        }
    }
    let (temp, mut file) = temporary.ok_or("Cannot create a temporary integration file.")?;
    let result = (|| -> std::io::Result<()> {
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
        drop(file);
        if previous.is_some() {
            fs::rename(&temp, path)
        } else {
            // Linking creates the destination without overwriting a concurrent file.
            fs::hard_link(&temp, path)
        }
    })();
    let _ = fs::remove_file(&temp);
    result.map_err(|e| format!("Cannot install {}: {e}", path.display()))
}

/// Install only after the user chooses the action in Settings.
pub fn install() -> Result<(), String> {
    let executable = match env::var_os("APPIMAGE").filter(|v| !v.is_empty()) {
        Some(path) => PathBuf::from(path),
        None => env::current_exe().map_err(|e| format!("Cannot locate the application: {e}"))?,
    };
    if !executable.is_absolute() || !executable.is_file() {
        return Err("The application executable must be an existing absolute path.".into());
    }
    let executable = exec_argument(&executable)?;
    let home = data_home()?;
    let desktop_path = home.join("applications").join(format!("{APP_ID}.desktop"));
    let icon_path = home
        .join("icons/hicolor/scalable/apps")
        .join(format!("{APP_ID}.svg"));
    let desktop_previous = existing(&desktop_path, DESKTOP_MARKER)?;
    let icon_previous = existing(&icon_path, ICON_MARKER)?;
    let desktop = DESKTOP.replace("Exec=ppa-desktop", &format!("Exec={executable}"));
    write_managed(&icon_path, ICON, icon_previous.as_deref())?;
    write_managed(&desktop_path, &desktop, desktop_previous.as_deref())
}
