//! GTK must be initialized on the process main thread.
#![allow(dead_code)]

#[cfg(target_os = "linux")]
#[path = "../src/desktop/mod.rs"]
mod desktop;

#[cfg(target_os = "linux")]
fn main() {
    if std::env::var_os("PPA_GTK_INTEGRATION").as_deref() != Some(std::ffi::OsStr::new("1")) {
        eprintln!("GTK integration check skipped; set PPA_GTK_INTEGRATION=1 to run.");
        return;
    }
    desktop::verify_gtk_ui();
    println!("GTK theme and keyboard accelerator checks passed.");
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("GTK integration check skipped on non-Linux platforms.");
}
