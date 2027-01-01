//! Start-up safety. A broken graphics driver can end the process, and Slint does not change
//! renderer once a window exists. So the first process only watches: it runs the app as a child
//! process and starts it again in a safer way if the window cannot be drawn.

use std::{
    env,
    ffi::{c_char, c_int, c_ulong, c_void, CStr, OsStr},
    io::{Read, Write},
    os::unix::process::{CommandExt, ExitStatusExt},
    path::Path,
    process::{Child, Command, ExitCode, ExitStatus, Stdio},
};

/// Marks the child process.
const CHILD: &str = "PPA_SLINT_CHILD";
/// Makes the child process show only this message.
const MESSAGE: &str = "PPA_SLINT_MESSAGE";
/// Slint's own setting for the renderer. A value set by the user is never replaced.
const RENDERER: &str = "SLINT_BACKEND";
/// Exit codes of the child process.
const REPORTED: u8 = 2;
const NOT_DRAWN: u8 = 3;

extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
    fn prctl(option: c_int, ...) -> c_int;
}

/// What the child process found out.
pub enum Outcome {
    Finished,
    /// The app could not start, and the user has seen why.
    Reported,
}

/// Run `app` in a child process. It gets a message if it should show only that.
pub fn run(app: fn(Option<String>) -> Result<Outcome, slint::PlatformError>) -> ExitCode {
    if env::var_os(CHILD).is_none() {
        return watch();
    }
    std::panic::set_hook(Box::new(|panic| {
        eprintln!("ppa-slint: {panic}");
        explain(&panic.to_string());
    }));
    match app(env::var(MESSAGE).ok()) {
        Ok(Outcome::Finished) => ExitCode::SUCCESS,
        Ok(Outcome::Reported) => ExitCode::from(REPORTED),
        Err(error) => {
            explain(&error.to_string());
            ExitCode::from(NOT_DRAWN)
        }
    }
}

/// Pass the reason for a failure to the watching process, which logs it.
fn explain(error: &str) {
    let _ = write!(std::io::stdout(), "{error}");
    let _ = std::io::stdout().flush();
}

/// One line for bug reports, written once the window is up.
pub fn log_session() {
    eprintln!(
        "ppa-slint {}: session {}, window system {}, renderer {}",
        env!("CARGO_PKG_VERSION"),
        env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into()),
        if has_wayland() { "wayland" } else { "x11" },
        env::var(RENDERER).unwrap_or_else(|_| "default".into()),
    );
}

fn is_set(name: &str) -> bool {
    env::var_os(name).is_some_and(|value| !value.is_empty())
}

/// The same test that winit uses to choose the window system.
fn has_wayland() -> bool {
    is_set("WAYLAND_DISPLAY") || is_set("WAYLAND_SOCKET")
}

fn watch() -> ExitCode {
    let wayland = has_wayland();
    let mut attempts = if is_set(RENDERER) {
        vec![(None, wayland)]
    } else {
        vec![
            (Some("winit-femtovg"), wayland),
            (Some("winit-software"), wayland),
        ]
    };
    if wayland && is_set("DISPLAY") {
        let safest = attempts[attempts.len() - 1].0;
        attempts.push((safest, false));
    }

    let mut problem = String::new();
    for &(renderer, wayland) in &attempts {
        match attempt(renderer, wayland, None) {
            Ok(code) => return code,
            Err(error) => {
                eprintln!(
                    "ppa-slint: could not run with {} on {}: {error}",
                    renderer.unwrap_or("the chosen renderer"),
                    if wayland { "wayland" } else { "x11" },
                );
                problem = error;
            }
        }
    }

    let message = format!(
        "The window could not be opened or stopped working.\n\n{problem}\n\n\
         Purchases that were already saved are not affected."
    );
    let &(renderer, wayland) = attempts.last().expect("there is always an attempt");
    if attempt(renderer, wayland, Some(&message)).is_err() {
        notify(&message);
    }
    ExitCode::FAILURE
}

/// Run the app once. An error means that it is worth trying another way to draw.
fn attempt(
    renderer: Option<&str>,
    wayland: bool,
    message: Option<&str>,
) -> Result<ExitCode, String> {
    let program = env::current_exe().map_err(|e| format!("cannot locate the program: {e}"))?;
    let mut command = Command::new(program);
    command.env(CHILD, "1").stdout(Stdio::piped());
    if let Some(renderer) = renderer {
        command.env(RENDERER, renderer);
    }
    if let Some(message) = message {
        command.env(MESSAGE, message);
    }
    if !wayland {
        command
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("WAYLAND_SOCKET");
    }
    if let Some(folder) = spare_keyboard_libraries(wayland) {
        command.env("LD_LIBRARY_PATH", folder);
    }
    // SAFETY: prctl only makes a system call, which is allowed between fork and exec.
    unsafe {
        command.pre_exec(|| {
            const PR_SET_PDEATHSIG: c_int = 1;
            const SIGTERM: c_ulong = 15;
            // Stopping the watching process also stops the app.
            prctl(PR_SET_PDEATHSIG, SIGTERM);
            Ok(())
        });
    }
    let mut child = command
        .spawn()
        .map_err(|e| format!("cannot start the program: {e}"))?;
    let status = child
        .wait()
        .map_err(|e| format!("cannot watch the program: {e}"))?;
    judge(status, &mut child)
}

fn judge(status: ExitStatus, child: &mut Child) -> Result<ExitCode, String> {
    const RUST_PANIC: i32 = 101;
    // Illegal instruction, trap, abort, bus error, arithmetic error and segmentation fault.
    const CRASHES: [i32; 6] = [4, 5, 6, 7, 8, 11];
    match (status.code(), status.signal()) {
        (Some(0), _) => Ok(ExitCode::SUCCESS),
        (Some(code), _) if code == i32::from(NOT_DRAWN) || code == RUST_PANIC => {
            let mut text = [0; 2000];
            let length = child
                .stdout
                .as_mut()
                .and_then(|out| out.read(&mut text).ok())
                .unwrap_or(0);
            // The environment cannot carry a zero byte.
            Err(String::from_utf8_lossy(&text[..length]).replace('\0', ""))
        }
        (_, Some(signal)) if CRASHES.contains(&signal) => Err(format!("it crashed ({status})")),
        _ => Ok(ExitCode::FAILURE),
    }
}

/// The AppImage carries the keyboard libraries only for systems without their own. Newer systems
/// have newer keyboard data, which the bundled copies cannot read completely.
fn spare_keyboard_libraries(wayland: bool) -> Option<impl AsRef<OsStr>> {
    const RTLD_NOW: c_int = 2;
    let needed: &CStr = if wayland {
        c"libxkbcommon.so.0"
    } else {
        c"libxkbcommon-x11.so.0"
    };
    let folder = Path::new(&env::var_os("APPDIR")?).join("usr/lib/keyboard");
    // SAFETY: the name is a valid C string, and loading this library has no side effects.
    let found = unsafe { !dlopen(needed.as_ptr(), RTLD_NOW).is_null() };
    (!found && folder.is_dir()).then_some(folder)
}

/// Slint cannot open any window, so ask the desktop to show the message.
fn notify(message: &str) {
    const TITLE: &str = "Purchase Priority could not start";
    eprintln!("ppa-slint: {TITLE}. {message}");
    let tools: [(&str, &[&str]); 3] = [
        (
            "zenity",
            &[
                "--error",
                "--no-markup",
                "--title",
                TITLE,
                "--text",
                message,
            ],
        ),
        ("kdialog", &["--title", TITLE, "--error", message]),
        ("notify-send", &["--urgency=critical", TITLE, message]),
    ];
    for (tool, arguments) in tools {
        let result = Command::new(tool)
            .args(arguments)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if result.is_ok_and(|status| status.success()) {
            return;
        }
    }
}
