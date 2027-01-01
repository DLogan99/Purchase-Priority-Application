//! Start-up safety. A broken graphics driver can end the process, and Slint does not change
//! renderer once a window exists. So the first process only watches: it runs the app as a child
//! process and starts it again in a safer way if the window cannot be drawn.

use std::{
    env,
    ffi::{c_char, c_int, c_ulong, c_void, CStr, OsStr},
    io::{Read, Write},
    os::unix::process::{CommandExt, ExitStatusExt},
    path::{Path, PathBuf},
    process::{Command, ExitCode, ExitStatus, Stdio},
    sync::OnceLock,
};

/// The text shown when there was never a window.
pub const NOT_STARTED: &str = "Purchase Priority could not start";
const STOPPED: &str = "Purchase Priority stopped";

/// Marks the child process and names its renderer. Empty if the user chose one.
const CHILD: &str = "PPA_SLINT_CHILD";
/// Makes the child process show only this message. The first line is the title.
const MESSAGE: &str = "PPA_SLINT_MESSAGE";
/// Slint's own setting for the renderer. The app reads it but never sets it.
const RENDERER: &str = "SLINT_BACKEND";

/// Where programs look for libraries first.
const LIBRARIES: &str = "LD_LIBRARY_PATH";

/// Exit codes of the child process.
const REPORTED: u8 = 2;
const NOT_DRAWN: u8 = 3;

/// What the child process writes to the watching process, apart from the text of an error.
const WORKS: u8 = 1;
const CLOSED_FINISHED: u8 = 2;
const CLOSED_REPORTED: u8 = 3;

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
    let Ok(renderer) = env::var(CHILD) else {
        return watch();
    };
    let message = env::var(MESSAGE).ok();
    // Programs started later, such as a browser, must not inherit these. Nothing else has run yet,
    // so there is no other thread that could be reading the environment.
    env::remove_var(CHILD);
    env::remove_var(MESSAGE);
    // Nor may they load the keyboard libraries of the AppImage. This process read the setting when
    // it started, so it still finds them.
    if env::var_os(LIBRARIES).is_some_and(|folder| Some(folder.into()) == keyboard_folder()) {
        env::remove_var(LIBRARIES);
    }
    std::panic::set_hook(Box::new(|panic| {
        eprintln!("ppa-desktop: {panic}");
        explain(&panic.to_string());
    }));
    match select(renderer).and_then(|()| app(message)) {
        Ok(Outcome::Finished) => ExitCode::SUCCESS,
        Ok(Outcome::Reported) => ExitCode::from(REPORTED),
        Err(error) => {
            explain(&error.to_string());
            ExitCode::from(NOT_DRAWN)
        }
    }
}

/// Use the renderer that the watching process asked for.
fn select(renderer: String) -> Result<(), slint::PlatformError> {
    if !renderer.is_empty() {
        slint::BackendSelector::new()
            .backend_name(renderer.clone())
            .select()?;
    }
    let _ = CHOSEN.set(renderer);
    Ok(())
}

/// The renderer that the watching process asked for.
static CHOSEN: OnceLock<String> = OnceLock::new();

fn tell(bytes: &[u8]) {
    let mut pipe = std::io::stdout();
    let _ = pipe.write_all(bytes).and_then(|()| pipe.flush());
}

/// Pass the reason for a failure to the watching process, which logs it.
fn explain(error: &str) {
    tell(error.as_bytes());
}

/// The user is closing the window. Call this before Slint starts to take it down: on Wayland that
/// already happens before the event loop ends, and a broken graphics driver can crash there.
pub fn closing(outcome: &Outcome) {
    tell(&[match outcome {
        Outcome::Finished => CLOSED_FINISHED,
        Outcome::Reported => CLOSED_REPORTED,
    }]);
}

/// The window has worked for a moment. Writes one line for bug reports.
pub fn started() {
    tell(&[WORKS]);
    let chosen = CHOSEN.get().filter(|name| !name.is_empty()).cloned();
    eprintln!(
        "ppa-desktop {}: session {}, window system {}, renderer {}",
        env!("CARGO_PKG_VERSION"),
        env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into()),
        if has_wayland() { "wayland" } else { "x11" },
        chosen
            .or_else(|| env::var(RENDERER).ok())
            .unwrap_or_else(|| "default".into()),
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
    let mut title = NOT_STARTED;
    let mut working_system = None;
    for &(renderer, wayland) in &attempts {
        let (stopped, error) = match attempt(renderer, wayland, None) {
            End::Closed(code) => return code,
            End::NotDrawn(error) => (false, error),
            End::Stopped(error) => (true, error),
        };
        eprintln!(
            "ppa-desktop: {} with {} on {}: {error}",
            if stopped { "stopped" } else { "could not run" },
            renderer.unwrap_or("the chosen renderer"),
            if wayland { "wayland" } else { "x11" },
        );
        problem = error;
        // Opening again by itself would hide that unsaved input is gone.
        if stopped {
            title = STOPPED;
            working_system = Some(wayland);
            break;
        }
    }

    let program = env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .or_else(|| env::current_exe().ok())
        .unwrap_or_else(|| "ppa-desktop".into());
    let message = format!(
        "{title}\n{problem}\n\nPurchases that were already saved are safe.\n\n\
         If this happens again, start it from a terminal with the software renderer:\n\
         {RENDERER}=winit-software \"{}\"",
        program.display()
    );
    let &(renderer, wayland) = attempts.last().expect("there is always an attempt");
    if let End::NotDrawn(_) = attempt(renderer, working_system.unwrap_or(wayland), Some(&message)) {
        notify(&message);
    }
    ExitCode::FAILURE
}

/// How a run of the child process ended.
enum End {
    /// The user closed the window, or something stopped the app on purpose.
    Closed(ExitCode),
    /// No working window appeared, so it is worth trying another way to draw.
    NotDrawn(String),
    /// It failed after the window had worked.
    Stopped(String),
}

/// Run the app once.
fn attempt(renderer: Option<&str>, wayland: bool, message: Option<&str>) -> End {
    match run_child(renderer, wayland, message) {
        Ok((status, output)) => judge(status, &output),
        Err(error) => End::NotDrawn(format!("cannot run the program: {error}")),
    }
}

/// Returns how the child process ended and what it wrote to its pipe.
fn run_child(
    renderer: Option<&str>,
    wayland: bool,
    message: Option<&str>,
) -> std::io::Result<(ExitStatus, Vec<u8>)> {
    let mut command = Command::new(env::current_exe()?);
    command
        .env(CHILD, renderer.unwrap_or_default())
        .stdout(Stdio::piped());
    if let Some(message) = message {
        command.env(MESSAGE, message);
    }
    if !wayland {
        command
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("WAYLAND_SOCKET");
    }
    if let Some(folder) = spare_keyboard_libraries(wayland) {
        command.env(LIBRARIES, folder);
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
    let mut child = command.spawn()?;
    let status = child.wait()?;
    let mut output = vec![0; 4000];
    // One read gets everything that is in the pipe.
    let length = match &mut child.stdout {
        Some(pipe) => pipe.read(&mut output)?,
        None => 0,
    };
    output.truncate(length);
    Ok((status, output))
}

fn judge(status: ExitStatus, output: &[u8]) -> End {
    const RUST_PANIC: i32 = 101;
    // Illegal instruction, trap, abort, bus error, arithmetic error and segmentation fault.
    const CRASHES: [i32; 6] = [4, 5, 6, 7, 8, 11];
    let error = match (status.code(), status.signal()) {
        (Some(0), _) => return End::Closed(ExitCode::SUCCESS),
        (Some(code), _) if code == i32::from(NOT_DRAWN) || code == RUST_PANIC => {
            String::from_utf8_lossy(output)
                .chars()
                .filter(|c| !c.is_control() || *c == '\n')
                .collect()
        }
        (_, Some(signal)) if CRASHES.contains(&signal) => format!("It crashed ({status})."),
        _ => return End::Closed(ExitCode::FAILURE),
    };
    if output.contains(&CLOSED_FINISHED) {
        End::Closed(ExitCode::SUCCESS)
    } else if output.contains(&CLOSED_REPORTED) {
        End::Closed(ExitCode::FAILURE)
    } else if output.contains(&WORKS) {
        End::Stopped(error)
    } else {
        End::NotDrawn(error)
    }
}

fn keyboard_folder() -> Option<PathBuf> {
    Some(Path::new(&env::var_os("APPDIR")?).join("usr/lib/keyboard"))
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
    let folder = keyboard_folder()?;
    // SAFETY: the name is a valid C string, and loading this library has no side effects.
    let found = unsafe { !dlopen(needed.as_ptr(), RTLD_NOW).is_null() };
    (!found && folder.is_dir()).then_some(folder)
}

/// Slint cannot open any window, so ask the desktop to show the message.
fn notify(message: &str) {
    let (title, details) = message.split_once('\n').unwrap_or((message, ""));
    eprintln!("ppa-desktop: {message}");
    let tools: [(&str, &[&str]); 3] = [
        (
            "zenity",
            &[
                "--error",
                "--no-markup",
                "--title",
                title,
                "--text",
                details,
            ],
        ),
        ("kdialog", &["--title", title, "--error", details]),
        ("notify-send", &["--urgency=critical", title, details]),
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
