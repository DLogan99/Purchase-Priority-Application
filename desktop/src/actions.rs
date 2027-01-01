//! Every action of the window: what it asks, what it calls in the library, and what it says.
//!
//! An action only starts while nothing else is open. A question is answered later, so what to do
//! with the answer waits in [`Desk::asked`].

use crate::{
    helpers::{self, Purpose},
    startup::{self, Outcome},
    view::{self, Shown},
    App, AppWindow, Ask, Draft, Explain, Page, Prefs, Sheet,
};
use purchase_priority::{
    files, integration,
    search::{Entry, Level, Query},
    session::{Column, Form, Session, Settings, View, NAME_LIMIT, URL_LIMIT},
    storage::SavedState,
};
use slint::{CloseRequestResponse, ComponentHandle, ModelRc, SharedString, VecModel};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    mem,
    path::Path,
    rc::{Rc, Weak},
    time::{Duration, Instant},
};

/// What the open message or question is about.
#[derive(Default)]
enum Asked {
    /// Only a message.
    #[default]
    Nothing,
    Remove(u32),
    Restore(Box<SavedState>),
    Reload,
    /// The file window is open. The number tells an abandoned one from the current one.
    File(u32),
    DiscardForm,
    Close,
}

struct Desk {
    session: Session,
    /// The whole register, in the order shown.
    view: View,
    /// What the window lists of it: everything, or what the search finds.
    shown: Vec<Shown>,
    /// The searchable words of each row in `view`, once a search needs them.
    entries: Option<Vec<Entry>>,
    /// The item that the user selected, and the one that a search selected while that is not found.
    chosen: Option<u32>,
    offered: Option<u32>,
    /// The open form as it was filled in, and as it was last accepted while typing.
    form: Option<(Form, Form)>,
    settings: Option<Settings>,
    asked: Asked,
    files_asked: u32,
    /// The start of an item name, and when its last character was typed.
    find: (String, Instant),
    this: Weak<RefCell<Desk>>,
}

thread_local! {
    /// When the open message or question appeared.
    static ASKED_AT: Cell<Option<Instant>> = const { Cell::new(None) };
}

type Action = fn(&AppWindow, &mut Desk);

pub fn connect(window: &AppWindow, mut session: Session) {
    let view = session.view().expect("the register was checked before");
    let count = view.rows.len();
    let desk = Rc::new_cyclic(|this| {
        RefCell::new(Desk {
            session,
            view,
            shown: Vec::new(),
            entries: None,
            chosen: None,
            offered: None,
            form: None,
            settings: None,
            asked: Asked::Nothing,
            files_asked: 0,
            find: (String::new(), Instant::now()),
            this: this.clone(),
        })
    });
    view::set_names(&window.global::<Draft>(), &window.global::<Prefs>());
    show(window, &mut desk.borrow_mut());
    say(window, &format!("{} loaded.", items(count)));

    // Callbacks hold a weak handle so that the window can close.
    let run = {
        let (window, desk) = (window.as_weak(), desk.clone());
        move |action: Action| {
            if let Some(window) = window.upgrade() {
                action(&window, &mut desk.borrow_mut());
            }
        }
    };
    let always = |action: Action| {
        let run = run.clone();
        move || run(action)
    };
    // Screen readers can still press a button behind a dialog, so this cannot be left to the window.
    let in_register = |action: Action| {
        let (run, window) = (run.clone(), window.as_weak());
        move || {
            let free = |app: App| app.get_page() == Page::Register && !app.get_blocked();
            if window.upgrade().is_some_and(|w| free(w.global())) {
                run(select_shown);
                run(action);
            }
        }
    };

    let app = window.global::<App>();
    app.on_open_add(in_register(add));
    app.on_edit(in_register(edit));
    app.on_remove(in_register(remove));
    app.on_score_details(in_register(details));
    app.on_open_link(in_register(open_link));
    app.on_settings(in_register(settings));
    app.on_save(in_register(|window, desk| {
        save(window, desk, "Saved.");
    }));
    app.on_export_csv(in_register(|window, desk| {
        choose_file(window, desk, Purpose::Export);
    }));
    app.on_restore_csv(in_register(|window, desk| {
        choose_file(window, desk, Purpose::Restore);
    }));
    app.on_reload(in_register(|window, desk| {
        if desk.session.dirty() {
            let question = "Discard unsaved changes and reload?";
            let answers = ["Cancel", "Discard and reload"];
            ask(
                window,
                desk,
                Asked::Reload,
                "Reload register",
                question,
                &answers,
            );
        } else {
            reload(window, desk);
        }
    }));
    app.on_sort_by({
        let (window, desk) = (window.as_weak(), desk.clone());
        move |heading| {
            if let (Some(window), Some(&column)) =
                (window.upgrade(), Column::ALL.get(heading as usize))
            {
                let desk = &mut *desk.borrow_mut();
                select_shown(&window, desk);
                desk.session.sort_by(column);
                if show(&window, desk) {
                    say(&window, &sorted(&desk.session));
                }
            }
        }
    });
    // Like `sort-by`, also used from the Sort dialog, so not `in_register`.
    app.on_undo_sort({
        let (window, desk) = (window.as_weak(), desk.clone());
        move || {
            if let Some(window) = window.upgrade() {
                let desk = &mut *desk.borrow_mut();
                // A key can still reach a disabled button.
                if !desk.session.can_undo_sort() {
                    return;
                }
                select_shown(&window, desk);
                desk.session.undo_sort();
                if show(&window, desk) {
                    say(&window, &sorted(&desk.session));
                }
            }
        }
    });
    app.on_type_to_find({
        let (window, desk) = (window.as_weak(), desk.clone());
        move |text| {
            window
                .upgrade()
                .is_some_and(|window| type_to_find(&window, &mut desk.borrow_mut(), &text))
        }
    });

    app.on_search(in_register(search));
    app.on_end_search(in_register(end_search));

    window.global::<Ask>().on_answer({
        let (window, desk) = (window.as_weak(), desk.clone());
        move |index| {
            if let Some(window) = window.upgrade().filter(|_| !just_asked()) {
                answer(&window, &mut desk.borrow_mut(), index);
            }
        }
    });
    window.window().on_close_requested({
        let (window, desk) = (window.as_weak(), desk.clone());
        move || match window.upgrade() {
            Some(window) => close(&window, &mut desk.borrow_mut()),
            None => CloseRequestResponse::HideWindow,
        }
    });

    let draft = window.global::<Draft>();
    draft.on_changed_value(always(form_changed));
    draft.on_submit(always(submit_form));
    draft.on_cancel(always(|window, desk| {
        let editing = window.global::<Draft>().get_editing();
        close_form(window, desk);
        say(
            window,
            if editing {
                "Nothing was changed."
            } else {
                "Nothing was added."
            },
        );
    }));
    let prefs = window.global::<Prefs>();
    prefs.on_style_picked(always(|window, desk| {
        if let Some(settings) = &desk.settings {
            view::show_schemes(&window.global::<Prefs>(), settings.appearance.scheme);
        }
    }));
    prefs.on_install_icon(always(|window, _| match integration::install() {
        Ok(()) => message(
            window,
            "Desktop icon installed",
            "Launch Purchase Priority from your application menu. Your desktop may need a moment to refresh.",
        ),
        Err(error) => message(window, "Desktop icon installation failed", &error),
    }));
    prefs.on_submit(always(submit_settings));
    prefs.on_cancel(always(close_form));
}

/// The line that reports the last action.
fn say(window: &AppWindow, text: &str) {
    let app = window.global::<App>();
    app.set_message(again(&app.get_message(), text));
    app.set_failed(false);
}

/// Like [`say`], for an action that failed.
fn say_failed(window: &AppWindow, text: &str) {
    let app = window.global::<App>();
    app.set_message(text.into());
    app.set_failed(true);
}

/// `text`, to show in place of `shown`. Screen readers only announce a text that changes, so the
/// same one again gets a space at the end. Not for centred text, which would move.
fn again(shown: &str, text: &str) -> SharedString {
    if !text.is_empty() && shown == text {
        format!("{text} ").into()
    } else {
        text.into()
    }
}

/// The order that the register now has, such as "Sorted by score, highest first."
fn sorted(session: &Session) -> String {
    let Some((column, down)) = session.main_sort() else {
        return "Back to ranking order.".into();
    };
    let (name, up_order, down_order) = match column {
        Column::Id => ("ID", "lowest first", "highest first"),
        Column::Item => ("item", "A to Z", "Z to A"),
        Column::Recommendation => ("recommendation", "A to Z", "Z to A"),
        Column::Added => ("date added", "oldest first", "newest first"),
        Column::Cost => (
            "cost",
            "unknown first, then lowest",
            "highest first, then unknown",
        ),
        Column::Needed => (
            "time needed",
            "any time first, then soonest",
            "latest first, then any time",
        ),
        Column::Necessity => ("necessity", "lowest first", "highest first"),
        Column::Urgency => ("urgency", "lowest first", "highest first"),
        Column::Want => ("want", "lowest first", "highest first"),
        Column::Score => ("score", "lowest first", "highest first"),
        Column::Budget => ("budget", "shortfalls first", "shortfalls last"),
    };
    let order = if down { down_order } else { up_order };
    format!("Sorted by {name}, {order}.")
}

fn open_ask(window: &AppWindow, title: &str, text: &str, answers: &[&str]) {
    let ask = window.global::<Ask>();
    ask.set_title(title.into());
    ask.set_text(text.into());
    let answers = answers.iter().map(|&a| SharedString::from(a));
    ask.set_answers(ModelRc::new(VecModel::from_iter(answers)));
    // One question can follow another while the dialog stays open.
    ask.set_current(0);
    ask.set_open(true);
    ASKED_AT.set(Some(Instant::now()));
}

/// The second click of a double-click, or a key pressed too early, must not answer a question that
/// nobody has read.
fn just_asked() -> bool {
    const TO_READ: Duration = Duration::from_millis(500);
    ASKED_AT.get().is_some_and(|at| at.elapsed() < TO_READ)
}

/// Show a message. It never takes the place of a question that is still open.
fn message(window: &AppWindow, title: &str, text: &str) {
    if window.global::<Ask>().get_open() {
        say_failed(window, &format!("{title}: {text}"));
    } else {
        open_ask(window, title, text, &["OK"]);
    }
}

/// Ask a question. The first answer is the safe one. [`answer`] acts on the others.
fn ask(
    window: &AppWindow,
    desk: &mut Desk,
    asked: Asked,
    title: &str,
    text: &str,
    answers: &[&str],
) {
    desk.asked = asked;
    open_ask(window, title, text, answers);
}

fn answer(window: &AppWindow, desk: &mut Desk, index: i32) {
    window.global::<Ask>().set_open(false);
    match (mem::take(&mut desk.asked), index) {
        (Asked::File(_), _) => say(window, "No file was chosen."),
        (_, 0) => {}
        (Asked::Remove(id), _) => {
            let name = name(desk, id);
            desk.session.remove(id);
            save(window, desk, &format!("Removed {name}."));
            // Nobody chose the item that is selected now.
            desk.chosen = None;
            desk.offered = selected_shown(&window.global(), desk);
        }
        (Asked::Restore(backup), _) => {
            desk.session.restore(*backup);
            let count = desk.session.state().purchases.len();
            save(window, desk, &format!("Restored {}.", items(count)));
        }
        (Asked::Reload, _) => reload(window, desk),
        (Asked::DiscardForm, _) => {
            close_form(window, desk);
            if matches!(close(window, desk), CloseRequestResponse::HideWindow) {
                let _ = window.hide();
            }
        }
        (Asked::Close, index) => {
            if index == 1 || save(window, desk, "Saved.") {
                startup::closing(&Outcome::Finished);
                let _ = window.hide();
            }
        }
        (Asked::Nothing, _) => {}
    }
}

fn items(count: usize) -> String {
    format!("{count} item{}", if count == 1 { "" } else { "s" })
}

fn name(desk: &Desk, id: u32) -> String {
    let mut purchases = desk.session.state().purchases.iter();
    purchases
        .find(|p| p.id == id)
        .map_or_else(String::new, |p| p.name.clone())
}

/// The item that is selected in the window.
fn selected_shown(app: &App, desk: &Desk) -> Option<u32> {
    let shown = desk.shown.get(app.get_selected() as usize)?;
    Some(desk.view.rows[shown.row].id)
}

/// Tell the session which item is selected in the window.
fn select_shown(window: &AppWindow, desk: &mut Desk) {
    let id = selected_shown(&window.global(), desk);
    desk.session.select(id);
}

/// Where the window lists an item.
fn position(desk: &Desk, id: Option<u32>) -> Option<usize> {
    let mut shown = desk.shown.iter();
    shown.position(|s| Some(desk.view.rows[s.row].id) == id)
}

/// Show the register as it is now. Returns false, after a message, if it cannot be calculated.
fn show(window: &AppWindow, desk: &mut Desk) -> bool {
    match desk.session.view() {
        Ok(view) => {
            desk.view = view;
            desk.entries = None;
        }
        Err(error) => {
            message(window, "Calculation error", &error);
            return false;
        }
    }
    let app = window.global::<App>();
    find(&app, desk);
    let selected = desk.view.selected.map(|row| desk.view.rows[row].id);
    // An item that was just added or changed stays in sight, even if it is found at another level
    // than the one shown, or not at all.
    for widen in [|app: &App| app.set_search_level(-1), clear_search] {
        if selected.is_some() && position(desk, selected).is_none() {
            widen(&app);
            find(&app, desk);
        }
    }
    // There is always a selected item, unless none is listed. After a removal it is the one that
    // took the same place.
    let last = desk.shown.len().saturating_sub(1);
    let index = position(desk, selected).unwrap_or(app.get_selected() as usize);
    view::show_register(
        &app,
        &desk.session,
        &desk.view,
        &desk.shown,
        index.min(last),
    );
    true
}

/// Work out what the window lists, without showing it yet.
fn find(app: &App, desk: &mut Desk) {
    let text = app.get_search_text();
    let query = Some(text).filter(|_| app.get_searching());
    let mut counts = [0; Level::ALL.len()];
    desk.shown = match query.and_then(|text| Query::new(&text)) {
        None => {
            let rows = 0..desk.view.rows.len();
            rows.map(|row| Shown { row, found: None }).collect()
        }
        Some(query) => {
            let (session, view) = (&desk.session, &desk.view);
            let entries = desk.entries.get_or_insert_with(|| entries(session, view));
            let found = entries.iter().enumerate().filter_map(|(row, entry)| {
                let found = query.find(entry)?;
                counts[found.level as usize] += 1;
                Some(Shown {
                    row,
                    found: Some(found),
                })
            });
            let mut found: Vec<Shown> = found.collect();
            // Keeps the order of the register among equals.
            found.sort_by_key(|shown| shown.found);
            found
        }
    };
    // Back to every level once the chosen one has nothing.
    let only = app.get_search_level();
    if counts.get(only as usize).is_some_and(|&count| count > 0) {
        desk.shown
            .retain(|s| s.found.is_some_and(|f| f.level as i32 == only));
    } else {
        app.set_search_level(-1);
    }
    app.set_level_counts(ModelRc::new(VecModel::from_iter(counts)));
}

fn entries(session: &Session, view: &View) -> Vec<Entry> {
    let purchases = session.state().purchases.iter();
    let links: HashMap<u32, &str> = purchases
        .filter_map(|p| Some((p.id, p.product_url.as_deref()?)))
        .collect();
    let link = |id| links.get(&id).copied().unwrap_or_default();
    let rows = view.rows.iter();
    rows.map(|row| Entry::new(&row.name, link(row.id)))
        .collect()
}

/// List what the search finds now. The item that the user selected stays selected if it is found,
/// and comes back once it is found again. Until then, the best match is selected.
fn search(window: &AppWindow, desk: &mut Desk) {
    let app = window.global::<App>();
    let text = app.get_search_text();
    // A pasted link is the longest text that makes sense.
    if let Some((end, _)) = text.char_indices().nth(URL_LIMIT) {
        app.set_search_text(text[..end].into());
    }
    let selected = selected_shown(&app, desk);
    if selected.is_some() && selected != desk.offered {
        desk.chosen = selected;
    }
    find(&app, desk);
    let chosen = position(desk, desk.chosen);
    let text = app.get_search_text();
    let text = text.trim();
    let searched = Query::new(text).is_some();
    let stays = position(desk, selected).filter(|_| !searched);
    let index = chosen.or(stays).unwrap_or(0);
    view::show_items(&app, &desk.view, &desk.shown, index);
    // With nothing found, the last one is where the user goes back to.
    desk.offered = match chosen {
        Some(_) => None,
        None => selected_shown(&app, desk).or(desk.offered),
    };

    let listed = items(desk.shown.len());
    let found = match usize::try_from(app.get_search_level()).map(|level| Level::ALL[level]) {
        _ if text.is_empty() => String::new(),
        _ if !searched => "Type a letter or a digit to search.".into(),
        _ if desk.shown.is_empty() => format!("Nothing matches “{text}”."),
        Err(_) => format!("Found {listed} for “{text}”."),
        Ok(Level::Exact) => format!("Only the exact matches for “{text}”: {listed}."),
        Ok(Level::Contains) => format!("Only what contains “{text}”: {listed}."),
        Ok(Level::Close) => format!("Only what is close to “{text}”: {listed}."),
    };
    say(window, &found);
}

fn clear_search(app: &App) {
    app.set_searching(false);
    app.set_search_focus(false);
    app.set_search_text("".into());
}

/// List every item again. What the search found stays selected.
fn end_search(window: &AppWindow, desk: &mut Desk) {
    let app = window.global::<App>();
    let selected = selected_shown(&app, desk).or(desk.chosen).or(desk.offered);
    clear_search(&app);
    find(&app, desk);
    let index = position(desk, selected).unwrap_or(0);
    view::show_items(&app, &desk.view, &desk.shown, index);
    desk.offered = None;
    say(window, "Showing every item.");
}

/// Save everything and show the result. On failure the changes stay and can be saved again.
fn save(window: &AppWindow, desk: &mut Desk, done: &str) -> bool {
    let result = desk.session.save();
    show(window, desk);
    match result {
        Ok(()) => {
            say(window, done);
            true
        }
        Err(error) => {
            let advice = desk
                .session
                .save_advice()
                .unwrap_or(if desk.session.dirty() {
                    "Your changes are kept: press Ctrl+S to try again."
                } else {
                    "There were no changes to save."
                });
            say_failed(window, &format!("Not saved. {advice}"));
            message(window, "Save failed", &error);
            false
        }
    }
}

fn reload(window: &AppWindow, desk: &mut Desk) {
    match desk.session.reload() {
        Ok(()) => {
            show(window, desk);
            say(
                window,
                &format!("Reloaded, {}.", items(desk.view.rows.len())),
            );
        }
        Err(error) => message(window, "Reload failed", &error),
    }
}

/// The selected item, or a message under `title` if there is none.
fn selected(window: &AppWindow, desk: &Desk, title: &str) -> Option<u32> {
    let selected = desk.session.selected();
    selected.map_err(|e| message(window, title, &e)).ok()
}

fn add(window: &AppWindow, desk: &mut Desk) {
    match desk.session.new_form() {
        Ok(form) => open_form(window, desk, form, false),
        Err(error) => message(window, "Date error", &error),
    }
}

fn edit(window: &AppWindow, desk: &mut Desk) {
    const TITLE: &str = "Edit purchase";
    if let Some(id) = selected(window, desk, TITLE) {
        match desk.session.edit_form(id) {
            Ok(form) => open_form(window, desk, form, true),
            Err(error) => message(window, TITLE, &error),
        }
    }
}

fn remove(window: &AppWindow, desk: &mut Desk) {
    const TITLE: &str = "Remove purchase";
    if let Some(id) = selected(window, desk, TITLE) {
        let question = format!("Remove the selected item?\n\n{}", name(desk, id));
        ask(
            window,
            desk,
            Asked::Remove(id),
            TITLE,
            &question,
            &["Cancel", "Remove"],
        );
    }
}

fn details(window: &AppWindow, desk: &mut Desk) {
    const TITLE: &str = "Score details";
    if let Some(id) = selected(window, desk, TITLE) {
        match desk.session.details(id) {
            Ok(details) => {
                let app = window.global::<App>();
                view::show_details(&app, &window.global::<Explain>(), &details);
                app.set_sheet(Sheet::Details);
            }
            Err(error) => message(window, TITLE, &error),
        }
    }
}

fn open_link(window: &AppWindow, desk: &mut Desk) {
    const TITLE: &str = "Open link";
    let Some(id) = selected(window, desk, TITLE) else {
        return;
    };
    match desk.session.link(id) {
        Ok(url) => {
            say(window, "Opening the link in your browser.");
            let window = window.as_weak();
            helpers::open_link(url, move |error| {
                let _ = window.upgrade_in_event_loop(move |window| {
                    message(&window, "Open link failed", &error);
                });
            });
        }
        Err(error) => message(window, TITLE, &error),
    }
}

fn open_form(window: &AppWindow, desk: &mut Desk, form: Form, editing: bool) {
    let draft = window.global::<Draft>();
    draft.set_editing(editing);
    view::show_form(&draft, &form);
    desk.form = Some((form.clone(), form));
    form_changed(window, desk);
    window.global::<App>().set_page(Page::Add);
}

/// Close the Add, Edit or Settings form without applying it.
fn close_form(window: &AppWindow, desk: &mut Desk) {
    desk.form = None;
    desk.settings = None;
    let app = window.global::<App>();
    app.set_page(Page::Register);
    app.set_sheet(Sheet::None);
}

fn form_changed(window: &AppWindow, desk: &mut Desk) {
    let draft = window.global::<Draft>();
    let Some((_, last)) = &mut desk.form else {
        return;
    };
    let mut form = view::read_form(&draft, last);
    draft.set_error("".into());
    // Refuse what does not fit, instead of cutting off the end of it.
    if form.name.chars().count() > NAME_LIMIT {
        form.name.clone_from(&last.name);
        draft.set_name(last.name.as_str().into());
        draft.set_error(format!("A name has at most {NAME_LIMIT} characters.").into());
    }
    if form.url.chars().count() > URL_LIMIT {
        form.url.clone_from(&last.url);
        draft.set_url(last.url.as_str().into());
        draft.set_error(format!("A link has at most {URL_LIMIT} characters.").into());
    }
    match desk.session.preview(&form) {
        Ok(row) => view::show_preview(&draft, &row),
        Err(error) => draft.set_error(error.into()),
    }
    *last = form;
}

fn submit_form(window: &AppWindow, desk: &mut Desk) {
    let draft = window.global::<Draft>();
    let Some((opened, _)) = &desk.form else {
        return;
    };
    let form = view::read_form(&draft, opened);
    match desk.session.apply(&form) {
        Ok(id) => {
            desk.session.select(Some(id));
            close_form(window, desk);
            let done = if draft.get_editing() {
                "Changed"
            } else {
                "Added"
            };
            let done = format!("{done} {}.", form.name.trim());
            save(window, desk, &done);
        }
        Err(error) => {
            draft.set_error(error.into());
            draft.set_failures(draft.get_failures() + 1);
        }
    }
}

fn settings(window: &AppWindow, desk: &mut Desk) {
    let settings = desk.session.settings();
    let path = desk.session.path().display().to_string();
    view::show_settings(&window.global::<Prefs>(), &settings, &path);
    desk.settings = Some(settings);
    window.global::<App>().set_sheet(Sheet::Settings);
}

fn submit_settings(window: &AppWindow, desk: &mut Desk) {
    let prefs = window.global::<Prefs>();
    let Some(opened) = &desk.settings else {
        return;
    };
    let settings = view::read_settings(&prefs, opened);
    match desk.session.apply_settings(&settings) {
        Ok(changed) => {
            close_form(window, desk);
            if changed {
                save(window, desk, "Settings saved.");
            } else {
                say(window, "No settings were changed.");
            }
        }
        Err(error) => prefs.set_error(again(&prefs.get_error(), &error)),
    }
}

/// Open the desktop's file window. This window stays blocked, but keeps running.
fn choose_file(window: &AppWindow, desk: &mut Desk, purpose: Purpose) {
    desk.files_asked += 1;
    let number = desk.files_asked;
    let text = "Choose a file in the window that opens.";
    ask(
        window,
        desk,
        Asked::File(number),
        purpose.title(),
        text,
        &["Stop waiting"],
    );
    let file = helpers::choose_file(window.window().window_handle(), purpose);
    let (window, desk) = (window.as_weak(), desk.this.clone());
    let result = slint::spawn_local(async move {
        let file = file.await;
        let (Some(window), Some(desk)) = (window.upgrade(), desk.upgrade()) else {
            return;
        };
        let desk = &mut *desk.borrow_mut();
        if !matches!(desk.asked, Asked::File(n) if n == number) {
            if let Ok(Some(_)) = file {
                let done = match purpose {
                    Purpose::Export => "exported",
                    Purpose::Restore => "restored",
                };
                let text = format!("You stopped waiting, so nothing was {done}.");
                message(&window, purpose.title(), &text);
            }
            return;
        }
        desk.asked = Asked::Nothing;
        window.global::<Ask>().set_open(false);
        match (file, purpose) {
            (Ok(None), _) => say(&window, "No file was chosen."),
            (Ok(Some(path)), Purpose::Export) => export(&window, desk, &path),
            (Ok(Some(path)), Purpose::Restore) => restore(&window, desk, &path),
            (Err(error), Purpose::Export) => message(&window, "Export failed", &error),
            (Err(error), Purpose::Restore) => message(&window, "Restore failed", &error),
        }
    });
    result.expect("the event loop is running");
}

fn export(window: &AppWindow, desk: &mut Desk, path: &Path) {
    let state = desk.session.state();
    // The file window has already asked about replacing a file that exists. One that appears after
    // this is not overwritten.
    let replace = path.symlink_metadata().is_ok();
    match files::export_csv(state, path, desk.session.path(), replace) {
        Ok(()) => {
            let count = items(state.purchases.len());
            let name = path.file_name().unwrap_or_default().display();
            let done = format!("Exported {count} to {name}.");
            // Without this, the advice after the failed save would make way for the good news.
            match desk.session.save_advice().filter(|_| desk.session.dirty()) {
                Some(advice) => {
                    say_failed(window, &format!("Not saved. {advice}"));
                    let register = desk.session.path();
                    // A link would block the restored register too. Anything else that is wrong
                    // with the file is explained at the next start.
                    let move_link = if register.is_symlink() {
                        format!("Move the link {} to another folder. ", register.display())
                    } else {
                        String::new()
                    };
                    let steps = format!(
                        "{done} Your changes are in that file, but not in the register.\n\n\
                         To bring them back, close Purchase Priority and discard the changes. \
                         {move_link}Start it again, press F10 and choose Restore CSV.\n\n\
                         Restoring replaces everything in the register, including changes made by \
                         another program."
                    );
                    message(window, "Not saved yet", &steps);
                }
                None => say(window, &done),
            }
        }
        Err(error) => message(window, "Export failed", &error),
    }
}

fn restore(window: &AppWindow, desk: &mut Desk, path: &Path) {
    match files::read_backup(path) {
        Ok(backup) => {
            let question = format!(
                "The backup has {}. The register now has {}.\n\nReplace the current register and \
                 settings with this backup? The restored data will be saved automatically.",
                items(backup.purchases.len()),
                items(desk.session.state().purchases.len()),
            );
            let asked = Asked::Restore(Box::new(backup));
            ask(
                window,
                desk,
                asked,
                "Restore CSV",
                &question,
                &["Cancel", "Restore"],
            );
        }
        Err(error) => message(window, "Restore failed", &error),
    }
}

/// Add to the item name typed so far, and select the first listed item that starts with it.
fn type_to_find(window: &AppWindow, desk: &mut Desk, text: &str) -> bool {
    const PAUSE: Duration = Duration::from_secs(3);
    let (typed, last) = &mut desk.find;
    if text.is_empty() {
        if !typed.is_empty() {
            typed.clear();
            say(window, "");
        }
        return true;
    }
    if last.elapsed() > PAUSE {
        typed.clear();
    }
    if text == "\u{8}" {
        typed.pop();
    } else if text.chars().any(|c| {
        // Slint sends arrows, function keys and the like as characters for private use.
        c.is_control() || ('\u{e000}'..='\u{f8ff}').contains(&c)
    }) || (typed.is_empty() && matches!(text, " " | "/"))
    {
        return false;
    } else {
        typed.push_str(text);
    }
    *last = Instant::now();
    let found: HashSet<u32> = desk.view.find(typed).map(|row| row.id).collect();
    let mut shown = desk.shown.iter();
    if let Some(index) = shown.position(|s| found.contains(&desk.view.rows[s.row].id)) {
        window.global::<App>().set_selected(index as i32);
        say(window, &format!("Find: {typed}"));
    } else if typed.is_empty() {
        say(window, "");
    } else {
        say(window, &format!("No item starts with “{typed}”."));
    }
    true
}

fn close(window: &AppWindow, desk: &mut Desk) -> CloseRequestResponse {
    let question = window.global::<Ask>();
    if question.get_open() {
        if !matches!(desk.asked, Asked::Nothing) || just_asked() {
            return CloseRequestResponse::KeepWindowShown;
        }
        question.set_open(false);
    }
    // The entries have no comparison of their own, but their debug text holds all of them.
    let typed = match (&desk.form, &desk.settings) {
        (Some((opened, _)), _) => {
            let form = view::read_form(&window.global::<Draft>(), opened);
            format!("{opened:?}") != format!("{form:?}")
        }
        (_, Some(opened)) => {
            let settings = view::read_settings(&window.global::<Prefs>(), opened);
            format!("{opened:?}") != format!("{settings:?}")
        }
        _ => false,
    };
    const TITLE: &str = "Unsaved changes";
    if typed {
        let text = "This form has entries that are not applied. Discard them and close?";
        ask(
            window,
            desk,
            Asked::DiscardForm,
            TITLE,
            text,
            &["Cancel", "Discard"],
        );
        return CloseRequestResponse::KeepWindowShown;
    }
    if desk.session.dirty() {
        let text = "Save changes before closing?";
        ask(
            window,
            desk,
            Asked::Close,
            TITLE,
            text,
            &["Cancel", "Discard", "Save"],
        );
        return CloseRequestResponse::KeepWindowShown;
    }
    startup::closing(&Outcome::Finished);
    CloseRequestResponse::HideWindow
}
