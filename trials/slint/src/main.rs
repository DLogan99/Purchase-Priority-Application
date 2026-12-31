//! Slint trial for issue #78. Scoring, budget, dates and storage come from the existing library.

mod local_date;
#[path = "../../../src/desktop/rating_labels.rs"]
mod rating_labels;
mod register;

slint::include_modules!();

use purchase_priority::{
    budget, preferences::UiStyle, product_url, storage::SavedPurchase, timing::Price,
};
use register::{money, Register};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::{cell::RefCell, path::PathBuf, process::ExitCode, rc::Rc, time::Instant};

const USAGE: &str = "Usage: PPA_DATA_FILE=/path/to/trial.ppa ppa-slint-trial [--style reactor|deco]
The style can also be set with PPA_SLINT_STYLE. Without either, the register's saved style is used.";

const DELAY: [&str; 6] = [
    "No consequence",
    "Minor delay impact",
    "Manageable delay impact",
    "Significant delay impact",
    "Serious delay impact",
    "Critical delay impact",
];
const IMPACT: [&str; 4] = ["Not recorded", "Helps", "Neutral", "Hinders"];

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ppa-slint-trial: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let started = Instant::now();
    let trace = std::env::var_os("PPA_SLINT_TRACE").is_some();
    let requested = requested_style()?;
    let register = Register::open(data_file()?)?;
    let style = requested.unwrap_or(match register.style() {
        UiStyle::ArtDecoLobby | UiStyle::ArtDecoMedallions => Style::Deco,
        _ => Style::Reactor,
    });

    let window = AppWindow::new().map_err(|e| format!("cannot open a window: {e}"))?;
    slint::set_xdg_app_id("io.github.dlogan99.PurchasePriority.SlintTrial")
        .map_err(|e| e.to_string())?;
    window.global::<App>().set_style(style);
    set_choices(&window.global::<Draft>());
    let message = format!("{} items loaded.", register.len());
    let register = Rc::new(RefCell::new(register));
    show(&window, &register.borrow(), None)?;
    notice(&window, &message, false);
    connect(&window, &register);
    if trace {
        eprintln!("trace: register ready after {:?}", started.elapsed());
        trace_frames(&window, started);
    }
    window.run().map_err(|e| e.to_string())
}

fn requested_style() -> Result<Option<Style>, String> {
    let mut args = std::env::args().skip(1);
    let name = match args.next().as_deref() {
        None => std::env::var("PPA_SLINT_STYLE").ok(),
        Some("--style") => Some(args.next().ok_or(USAGE)?),
        Some(_) => return Err(USAGE.into()),
    };
    if args.next().is_some() {
        return Err(USAGE.into());
    }
    match name.as_deref() {
        None => Ok(None),
        Some("reactor") => Ok(Some(Style::Reactor)),
        Some("deco") => Ok(Some(Style::Deco)),
        Some(other) => Err(format!("unknown style \"{other}\"\n{USAGE}")),
    }
}

/// The trial never falls back to the real register, and refuses to open it by name.
fn data_file() -> Result<PathBuf, String> {
    let path = std::env::var_os("PPA_DATA_FILE")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| format!("PPA_DATA_FILE must name a trial register\n{USAGE}"))?;
    let bases = [
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from),
        std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")),
    ];
    // Compare the folders, since the file itself may not exist yet.
    let resolve = |path: &std::path::Path| {
        path.canonicalize().ok().or_else(|| {
            let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
            let parent = parent.unwrap_or(std::path::Path::new(".")).canonicalize();
            Some(parent.ok()?.join(path.file_name()?))
        })
    };
    for real in bases.into_iter().flatten().map(|b| b.join("ppa/state.ppa")) {
        if path == real || resolve(&path).is_some_and(|p| Some(p) == resolve(&real)) {
            return Err("PPA_DATA_FILE names the real register; use a copy".into());
        }
    }
    Ok(path)
}

fn strings(values: impl IntoIterator<Item = impl Into<SharedString>>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from_iter(values.into_iter().map(Into::into)))
}

fn set_choices(draft: &Draft) {
    use purchase_priority::ranking::{NECESSITY_CATEGORIES, WANT_CATEGORIES};
    let table =
        |rows: [[&str; 6]; 6]| ModelRc::new(VecModel::from_iter(rows.into_iter().map(strings)));
    draft.set_necessity_names(strings(NECESSITY_CATEGORIES));
    draft.set_want_names(strings(WANT_CATEGORIES));
    draft.set_necessity_texts(table(rating_labels::NEED));
    draft.set_want_texts(table(rating_labels::WANT));
    draft.set_delay_names(strings(DELAY));
    draft.set_impact_names(strings(IMPACT));
    // The shared labels start with the number, which both styles already show.
    let prices = rating_labels::PRICE.map(|p| p.split_once(" — ").map_or(p, |(_, text)| text));
    draft.set_price_names(strings(["Not rated"].into_iter().chain(prices)));
}

fn verdict(recommendation: purchase_priority::ranking::Recommendation) -> Verdict {
    use purchase_priority::ranking::Recommendation as R;
    match recommendation {
        R::BuyNow => Verdict::Buy,
        R::Wait => Verdict::Wait,
        R::Avoid => Verdict::Avoid,
        R::Review => Verdict::Review,
    }
}

fn numeral(mut rank: usize) -> String {
    if rank > 39 {
        return rank.to_string();
    }
    let mut text = String::new();
    for (value, letters) in [(10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while rank >= value {
            text.push_str(letters);
            rank -= value;
        }
    }
    text
}

/// Rank the register and hand the result to the window. `select` is a purchase ID.
fn show(window: &AppWindow, register: &Register, select: Option<u32>) -> Result<(), String> {
    use budget::BudgetDecision as D;
    let view = register.ranked()?;
    let total = view.lines.len();
    let app = window.global::<App>();
    let count = |test: &dyn Fn(&register::Line) -> bool| {
        view.lines.iter().filter(|l| test(l)).count() as i32
    };
    app.set_buy_count(count(&|l| verdict(l.recommendation) == Verdict::Buy));
    app.set_wait_count(count(&|l| verdict(l.recommendation) == Verdict::Wait));
    app.set_review_count(count(&|l| verdict(l.recommendation) == Verdict::Review));
    app.set_unaffordable_count(count(&|l| {
        matches!(l.decision, Some(D::DeferredInsufficientFunds { .. }))
    }));
    app.set_unpriced_count(count(&|l| l.price_cents.is_none()));
    app.set_due_count(count(&|l| l.days_until_action == Some(0)));

    app.set_has_budget(view.budget_cents.is_some());
    let budget = view.budget_cents.unwrap_or(0);
    app.set_budget(money(budget).into());
    app.set_remaining(money(view.remaining_cents).into());
    app.set_committed(money(budget - view.remaining_cents).into());
    app.set_remaining_level(if budget == 0 {
        0.0
    } else {
        (view.remaining_cents as f64 / budget as f64) as f32
    });
    app.set_as_of(view.as_of.as_str().into());

    let items = view.lines.iter().enumerate().map(|(i, line)| {
        let price = line
            .price_cents
            .map_or("Unknown".into(), |c| format!("${}", money(c)));
        let status = match line.decision {
            None => "No budget set".into(),
            Some(D::Selected { .. }) => "Funded".into(),
            Some(D::DeferredInsufficientFunds {
                shortfall_cents, ..
            }) => format!("${} short", money(shortfall_cents)),
            Some(D::DeferredMissingPrice) => "Price needed".into(),
            Some(D::DeferredPriority) => "Lower priority".into(),
            Some(D::DeferredReview) => "Needs review".into(),
            Some(D::Skipped) => "Skipped".into(),
        };
        let recommendation = line.recommendation.label();
        Item {
            rank: i as i32 + 1,
            numeral: numeral(i + 1).into(),
            spoken: format!(
                "Rank {} of {total}, {}, {recommendation}, {status}, score {}, price {price}",
                i + 1,
                line.name,
                line.score
            )
            .into(),
            name: line.name.as_str().into(),
            verdict: verdict(line.recommendation),
            recommendation: recommendation.into(),
            budget: status.into(),
            reason: line.reason.into(),
            price: price.into(),
            added: line.added.as_str().into(),
            needed: match line.days_until_needed {
                None => "Any time".into(),
                Some(0) => "Now".into(),
                Some(1) => "1 day".into(),
                Some(n) => format!("{n} days").into(),
            },
            necessity: line.ratings[0].into(),
            urgency: line.ratings[1].into(),
            want: line.ratings[2].into(),
            score: line.score.try_into().unwrap_or(i32::MAX),
            level: line.level,
        }
    });
    app.set_items(ModelRc::new(VecModel::from_iter(items)));
    let selected = select
        .and_then(|id| view.lines.iter().position(|l| l.id == id))
        .unwrap_or(0);
    app.set_selected(selected as i32);
    Ok(())
}

fn notice(window: &AppWindow, message: &str, failed: bool) {
    let app = window.global::<App>();
    app.set_message(message.into());
    app.set_failed(failed);
}

fn clear(draft: &Draft) {
    draft.set_name("".into());
    draft.set_price("".into());
    draft.set_url("".into());
    draft.set_days("".into());
    draft.set_lead("0".into());
    draft.set_delay(0);
    draft.set_alternative(false);
    draft.set_necessity(ModelRc::new(VecModel::from(vec![0; 6])));
    draft.set_want(ModelRc::new(VecModel::from(vec![0; 6])));
    draft.set_impact(0);
    draft.set_price_rating(0);
    draft.set_error("".into());
}

fn ratings(model: ModelRc<i32>) -> [u8; 6] {
    std::array::from_fn(|i| model.row_data(i).unwrap_or(0).clamp(0, 5) as u8)
}

/// Read the form with the same rules as the GTK dialog. The register assigns the ID.
fn read(draft: &Draft) -> Result<SavedPurchase, String> {
    use purchase_priority::comparison::OwnedImpact;
    let name = draft.get_name().trim().to_string();
    if name.is_empty() || name.chars().count() > 120 || name.chars().any(char::is_control) {
        return Err("Enter an item name of 1-120 characters.".into());
    }
    let price = draft.get_price();
    let price_cents = match price.trim() {
        "" => None,
        text => Some(
            text.parse::<Price>()
                .map_err(|e| format!("Cost: {e}."))?
                .cents(),
        ),
    };
    let needed_in = match draft.get_days().trim() {
        "" => None,
        text => Some(
            text.parse()
                .map_err(|_| "Days until needed must be a nonnegative whole number.")?,
        ),
    };
    let lead_days = draft
        .get_lead()
        .trim()
        .parse()
        .map_err(|_| "Lead days must be a nonnegative whole number.")?;
    let url = draft.get_url().to_string();
    if !url.is_empty() {
        product_url::validate(&url)?;
    }
    Ok(SavedPurchase {
        id: 0,
        name,
        necessity: ratings(draft.get_necessity()),
        want: ratings(draft.get_want()),
        delay_consequence: draft.get_delay().clamp(0, 5) as u8,
        adequate_alternative: draft.get_alternative(),
        added: local_date::today()?,
        needed_in,
        lead_days,
        price_cents,
        product_url: (!url.is_empty()).then_some(url),
        owned_item: None,
        owned_impact: match draft.get_impact() {
            n @ 1..=3 => Some(OwnedImpact::ALL[n as usize - 1]),
            _ => None,
        },
        reference_unit_cents: None,
        candidate_unit_cents: None,
        comparison_unit: None,
        price_comparison: match draft.get_price_rating() {
            n @ 1..=5 => Some(n as u8),
            _ => None,
        },
    })
}

/// Score the unfinished form. Entries that cannot be read yet count as blank.
fn preview(draft: &Draft, register: &Register) -> Result<(), String> {
    let line = register.score(
        ratings(draft.get_necessity()),
        ratings(draft.get_want()),
        draft.get_delay().clamp(0, 5) as u8,
        draft.get_days().trim().parse().ok(),
        draft.get_lead().trim().parse().unwrap_or(0),
    )?;
    draft.set_score(line.score.try_into().unwrap_or(i32::MAX));
    draft.set_level(line.level);
    draft.set_urgency(line.ratings[1].into());
    draft.set_verdict(verdict(line.recommendation));
    draft.set_recommendation(line.recommendation.label().into());
    Ok(())
}

fn connect(window: &AppWindow, register: &Rc<RefCell<Register>>) {
    // Callbacks hold a weak handle so that the window can close.
    let handler = |action: fn(&AppWindow, &mut Register) -> Result<(), String>| {
        let (window, register) = (window.as_weak(), register.clone());
        move || {
            let Some(window) = window.upgrade() else {
                return;
            };
            if let Err(error) = action(&window, &mut register.borrow_mut()) {
                let draft = window.global::<Draft>();
                draft.set_error(error.as_str().into());
                draft.set_failures(draft.get_failures() + 1);
                notice(&window, &error, true);
            }
        }
    };
    let app = window.global::<App>();
    app.on_open_add(handler(|window, register| {
        let draft = window.global::<Draft>();
        clear(&draft);
        preview(&draft, register)?;
        window.global::<App>().set_page(Page::Add);
        Ok(())
    }));
    app.on_reload(handler(|window, register| {
        let selected = register.id_at(window.global::<App>().get_selected() as usize);
        register.reload()?;
        show(window, register, selected)?;
        window.global::<Draft>().set_error("".into());
        notice(
            window,
            &format!("Reloaded, {} items.", register.len()),
            false,
        );
        Ok(())
    }));
    let draft = window.global::<Draft>();
    draft.on_changed_value(handler(|window, register| {
        let draft = window.global::<Draft>();
        draft.set_error("".into());
        preview(&draft, register)
    }));
    draft.on_submit(handler(|window, register| {
        let purchase = read(&window.global::<Draft>())?;
        let name = purchase.name.clone();
        let id = register.add(purchase)?;
        show(window, register, Some(id))?;
        window.global::<App>().set_page(Page::Register);
        notice(window, &format!("Added {name}."), false);
        Ok(())
    }));
    draft.on_cancel(handler(|window, _| {
        window.global::<App>().set_page(Page::Register);
        notice(window, "Nothing was added.", false);
        Ok(())
    }));
}

/// Print how long each frame takes to draw. Only the OpenGL renderer reports this.
fn trace_frames(window: &AppWindow, started: Instant) {
    use slint::RenderingState as State;
    let mut frame = Instant::now();
    let mut first = true;
    let result = window
        .window()
        .set_rendering_notifier(move |state, _| match state {
            State::BeforeRendering => frame = Instant::now(),
            State::AfterRendering => {
                if std::mem::take(&mut first) {
                    eprintln!("trace: first frame after {:?}", started.elapsed());
                }
                eprintln!("trace: frame drawn in {:?}", frame.elapsed());
            }
            _ => {}
        });
    if let Err(error) = result {
        eprintln!("trace: no frame times: {error}");
    }
}
