//! Other programs: the desktop's file window and the browser.

use std::{
    path::PathBuf,
    process::{Command, Stdio},
    sync::Mutex,
};

/// What a file is chosen for.
#[derive(Clone, Copy)]
pub enum Purpose {
    Export,
    Restore,
}

impl Purpose {
    pub fn title(self) -> &'static str {
        match self {
            Self::Export => "Export register as CSV",
            Self::Restore => "Restore CSV backup",
        }
    }
}

/// The last error of the file window library.
static LAST_ERROR: Mutex<Option<String>> = Mutex::new(None);

/// `rfd` returns nothing both when the user cancels and when no file window can be opened. Only
/// its log tells them apart.
struct Log;

impl log::Log for Log {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.target().starts_with("rfd")
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            let error = record.args().to_string();
            eprintln!("ppa-desktop: {error}");
            *LAST_ERROR.lock().unwrap_or_else(|e| e.into_inner()) = Some(error);
        }
    }

    fn flush(&self) {}
}

/// Let the user choose a file in the desktop's own window. Returns None if they cancel.
///
/// This tries the desktop portal first and then `zenity`, on a thread of its own, so the window
/// keeps running. Both ask before they return an existing file to save to.
pub async fn choose_file(
    window: slint::WindowHandle,
    purpose: Purpose,
) -> Result<Option<PathBuf>, String> {
    if log::set_logger(&Log).is_ok() {
        log::set_max_level(log::LevelFilter::Error);
    }
    *LAST_ERROR.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let dialog = rfd::AsyncFileDialog::new()
        .set_parent(&window)
        .set_title(purpose.title());
    let file = match purpose {
        Purpose::Export => {
            let name = purchase_priority::files::EXPORT_NAME;
            dialog.set_file_name(name).save_file().await
        }
        Purpose::Restore => dialog.pick_file().await,
    };
    if let Some(file) = file {
        return Ok(Some(file.path().into()));
    }
    // `zenity` is the last resort, so only its failure means that there was no window.
    let error = LAST_ERROR.lock().unwrap_or_else(|e| e.into_inner()).take();
    if error.is_some_and(|error| error.contains("with zenity")) {
        return Err(
            "Cannot open the file chooser. Install a desktop portal (xdg-desktop-portal) or zenity."
                .into(),
        );
    }
    Ok(None)
}

/// Open a checked link in the browser. `failed` runs on another thread, and only on a failure.
pub fn open_link(url: &str, failed: impl FnOnce(String) + Send + 'static) {
    let mut command = Command::new("xdg-open");
    command
        .arg(url)
        .stdin(Stdio::null())
        // Standard output is the pipe to the process that watches this one.
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    std::thread::spawn(move || match command.status() {
        Ok(status) if status.success() => {}
        Ok(_) => failed("No desktop browser could open the link.".into()),
        Err(error) => failed(format!("Cannot run xdg-open: {error}")),
    });
}
