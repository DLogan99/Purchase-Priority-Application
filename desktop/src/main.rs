//! Slint desktop app, a preview until step 8 of #78. Scoring, budget, dates, storage and every
//! change to the register come from the library.

mod actions;
mod helpers;
mod preview;
mod startup;
mod view;

slint::include_modules!();

use purchase_priority::session::Session;
use slint::{CloseRequestResponse, ComponentHandle};
use startup::Outcome;
use std::{process::ExitCode, time::Duration};

fn main() -> ExitCode {
    startup::run(app)
}

fn app(message: Option<String>) -> Result<Outcome, slint::PlatformError> {
    if let Some(message) = message {
        let (title, details) = message.split_once('\n').unwrap_or((&message, ""));
        return show_error(title, details);
    }
    match open() {
        Ok(session) => {
            let window = AppWindow::new()?;
            actions::connect(&window, session);
            start(&window)?;
            Ok(Outcome::Finished)
        }
        Err(error) => {
            eprintln!("ppa-slint: {error}");
            // Without a window, the reason must still reach the last message.
            show_error(startup::NOT_STARTED, &error).map_err(|e| format!("{error}\n\n{e}").into())
        }
    }
}

fn open() -> Result<Session, String> {
    let path = preview::data_file()?;
    preview::refuse_released(&path)?;
    let mut session = Session::open(path)?;
    // Ranking finds the remaining faults in the data, so do it before there is a window.
    session.view()?;
    Ok(session)
}

fn show_error(title: &str, message: &str) -> Result<Outcome, slint::PlatformError> {
    let window = ErrorWindow::new()?;
    window.set_heading(title.into());
    window.set_message(message.into());
    window.on_dismissed(|| {
        startup::closing(&Outcome::Reported);
        let _ = slint::quit_event_loop();
    });
    window.window().on_close_requested(|| {
        startup::closing(&Outcome::Reported);
        CloseRequestResponse::HideWindow
    });
    start(&window)?;
    Ok(Outcome::Reported)
}

/// Show a window until it is closed.
fn start(window: &impl ComponentHandle) -> Result<(), slint::PlatformError> {
    slint::set_xdg_app_id("io.github.dlogan99.PurchasePriority.Preview")?;
    // A window that cannot be drawn ends the event loop before this.
    slint::Timer::single_shot(Duration::from_secs(1), startup::started);
    window.run()
}
