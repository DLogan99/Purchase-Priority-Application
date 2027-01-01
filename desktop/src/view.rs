//! Turns the library's values into what the window shows, and its forms back into entries.

use crate::{App, Category, Draft, Explain, Fact, Item, Part, Prefs, Scheme, Spot, Style, Verdict};
use purchase_priority::{
    budget::BudgetDecision,
    comparison::OwnedImpact,
    preferences::{Appearance, ColorScheme, UiStyle},
    ranking::{Recommendation, NECESSITY_CATEGORIES, WANT_CATEGORIES},
    rating_labels,
    search::{Level, Match},
    session::{self, money, plural, Column, Details, Form, Row, Session, Settings, View},
};
use slint::{Model, ModelRc, SharedString, VecModel};
use std::{cmp::Reverse, mem};

const DELAY: [&str; 6] = [
    "No consequence",
    "Minor delay impact",
    "Manageable delay impact",
    "Significant delay impact",
    "Serious delay impact",
    "Critical delay impact",
];
/// The styles that Settings offers. Each one also stands for the saved styles that it replaces.
const STYLES: [(&str, UiStyle); 2] = [
    ("Reactor", UiStyle::Reactor),
    ("Art Deco", UiStyle::ArtDecoLobby),
];

fn model<T: Clone + 'static>(values: impl IntoIterator<Item = T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from_iter(values))
}

fn strings(values: impl IntoIterator<Item = impl Into<SharedString>>) -> ModelRc<SharedString> {
    model(values.into_iter().map(Into::into))
}

/// The names that never change.
pub fn set_names(draft: &Draft, prefs: &Prefs) {
    let table = |rows: [[&str; 6]; 6]| model(rows.into_iter().map(strings));
    draft.set_necessity_names(strings(NECESSITY_CATEGORIES));
    draft.set_want_names(strings(WANT_CATEGORIES));
    draft.set_necessity_texts(table(rating_labels::NEED));
    draft.set_want_texts(table(rating_labels::WANT));
    draft.set_delay_names(strings(DELAY));
    let impacts = OwnedImpact::ALL.map(OwnedImpact::label);
    draft.set_impact_names(strings(["Not recorded"].into_iter().chain(impacts)));
    // The shared labels start with the number, which both styles already show.
    let prices = rating_labels::PRICE.map(|p| p.split_once(" — ").map_or(p, |(_, text)| text));
    draft.set_price_names(strings(["Not rated"].into_iter().chain(prices)));
    prefs.set_style_names(strings(STYLES.map(|(name, _)| name)));
}

fn verdict(recommendation: Recommendation) -> Verdict {
    match recommendation {
        Recommendation::BuyNow => Verdict::Buy,
        Recommendation::Wait => Verdict::Wait,
        Recommendation::Avoid => Verdict::Avoid,
        Recommendation::Review => Verdict::Review,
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

/// The place of each row in the library's order of priority, which the view no longer has once it
/// is sorted another way.
fn ranks(rows: &[Row]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by_key(|&i| {
        let row = &rows[i];
        let skipped = row.ratings[0] == 0
            && row.ratings[2] == 0
            && row.recommendation == Recommendation::Avoid;
        (skipped, Reverse(row.score), &row.added, row.id)
    });
    let mut ranks = vec![0; rows.len()];
    for (place, i) in order.into_iter().enumerate() {
        ranks[i] = place + 1;
    }
    ranks
}

/// A row that the window lists.
#[derive(Clone, Copy)]
pub struct Shown {
    /// Its position in the view.
    pub row: usize,
    /// How the search found it. None while nothing is searched.
    pub found: Option<Match>,
}

/// `group` is the name of the level, for the first item of each one.
fn spoken(text: &str, found: Option<Match>, group: Option<&str>) -> SharedString {
    let group = group.map_or(String::new(), |name| format!("{name}: "));
    let link = found.filter(|f| f.by_link);
    let link = link.map_or("", |_| ", found in its product link");
    format!("{group}{text}{link}").into()
}

fn item(row: &Row, rank: usize, total: usize) -> Item {
    let price = row
        .price_cents
        .map_or("Unknown".into(), |c| format!("${}", money(c)));
    let budget = match row.decision {
        None => "No budget set".into(),
        Some(BudgetDecision::Selected { .. }) => "Funded".into(),
        Some(BudgetDecision::DeferredInsufficientFunds {
            shortfall_cents, ..
        }) => format!("${} short", money(shortfall_cents)),
        Some(BudgetDecision::DeferredMissingPrice) => "Price needed".into(),
        Some(BudgetDecision::DeferredPriority) => "Lower priority".into(),
        Some(BudgetDecision::DeferredReview) => "Needs review".into(),
        Some(BudgetDecision::Skipped) => "Skipped".into(),
    };
    let recommendation = row.recommendation.label();
    Item {
        id: row.id.try_into().unwrap_or(i32::MAX),
        rank: rank as i32,
        numeral: numeral(rank).into(),
        spoken: format!(
            "Rank {rank} of {total}, {}, {recommendation}, {budget}, score {}, price {price}",
            row.name, row.score
        )
        .into(),
        name: row.name.as_str().into(),
        verdict: verdict(row.recommendation),
        recommendation: recommendation.into(),
        budget: budget.into(),
        reason: row.reason.into(),
        price: price.into(),
        added: row.added.as_str().into(),
        needed: match row.days_until_needed {
            None => "Any time".into(),
            Some(0) => "Now".into(),
            Some(1) => "1 day".into(),
            Some(n) => format!("{n} days").into(),
        },
        necessity: row.ratings[0].into(),
        urgency: row.ratings[1].into(),
        want: row.ratings[2].into(),
        score: row.score.try_into().unwrap_or(i32::MAX),
        level: row.level,
        place: 0,
        found: -1,
        by_link: false,
    }
}

/// List some of the rows. `selected` is a position in `shown`.
pub fn show_items(app: &App, view: &View, shown: &[Shown], selected: usize) {
    let total = view.rows.len();
    let ranks = ranks(&view.rows);
    let mut spots: Vec<Spot> = view
        .rows
        .iter()
        .map(|row| Spot {
            verdict: verdict(row.recommendation),
            item: -1,
        })
        .collect();
    let mut level = None;
    let items = shown
        .iter()
        .enumerate()
        .map(|(index, &Shown { row, found })| {
            spots[row].item = index as i32;
            let before = mem::replace(&mut level, found.map(|f| f.level));
            let group = level.filter(|_| level != before).map(|level| match level {
                Level::Exact => "Exact",
                Level::Contains => "Contains",
                Level::Close => "Close",
            });
            let item = item(&view.rows[row], ranks[row], total);
            Item {
                place: row as i32,
                found: found.map_or(-1, |f| f.level as i32),
                by_link: found.is_some_and(|f| f.by_link),
                spoken: spoken(&item.spoken, found, group),
                ..item
            }
        });
    app.set_items(model(items));
    app.set_spots(model(spots));
    app.set_selected(selected as i32);
}

/// Show the state of the whole register, and list the rows in `shown`.
pub fn show_register(app: &App, session: &Session, view: &View, shown: &[Shown], selected: usize) {
    let count = |test: &dyn Fn(&Row) -> bool| view.rows.iter().filter(|r| test(r)).count() as i32;
    app.set_buy_count(count(&|r| r.recommendation == Recommendation::BuyNow));
    app.set_wait_count(count(&|r| r.recommendation == Recommendation::Wait));
    app.set_review_count(count(&|r| r.recommendation == Recommendation::Review));
    app.set_unaffordable_count(count(&|r| {
        matches!(
            r.decision,
            Some(BudgetDecision::DeferredInsufficientFunds { .. })
        )
    }));
    app.set_unpriced_count(count(&|r| r.price_cents.is_none()));
    app.set_due_count(count(&|r| r.days_until_action == Some(0)));

    let budget = view.budget_cents.unwrap_or(0);
    let remaining = view.remaining_cents.unwrap_or(0);
    app.set_has_budget(view.budget_cents.is_some());
    app.set_budget(money(budget).into());
    app.set_remaining(money(remaining).into());
    app.set_committed(money(budget - remaining).into());
    app.set_remaining_level(if budget == 0 {
        0.0
    } else {
        (remaining as f64 / budget as f64) as f32
    });
    app.set_as_of(view.as_of.as_str().into());
    app.set_status(view.status.trim_start_matches("STATUS / ").into());
    app.set_unsaved(session.dirty());
    app.set_can_undo_sort(session.can_undo_sort());
    app.set_headings(strings(Column::ALL.map(|column| {
        let heading = session.heading(column);
        // Only a narrow table needs these as single letters.
        let name = match column {
            Column::Necessity => "Necessity",
            Column::Urgency => "Urgency",
            Column::Want => "Want",
            _ => return heading,
        };
        heading.replacen(column.label(), name, 1)
    })));

    show_items(app, view, shown, selected);

    let (style, scheme) = appearance(session.state().appearance);
    if app.get_style() != style {
        app.set_first(0);
        app.set_style(style);
    }
    app.set_scheme(scheme);
}

fn family(style: UiStyle) -> usize {
    match style {
        UiStyle::ArtDecoLobby | UiStyle::ArtDecoMedallions => 1,
        UiStyle::Reactor | UiStyle::Modern | UiStyle::Minimal => 0,
    }
}

fn appearance(saved: Appearance) -> (Style, Scheme) {
    let style = [Style::Reactor, Style::Deco][family(saved.style)];
    let scheme = match saved.style.scheme_or_default(saved.scheme) {
        ColorScheme::Phosphor => Scheme::Phosphor,
        ColorScheme::Amber => Scheme::Amber,
        ColorScheme::Ice => Scheme::Ice,
        ColorScheme::DecoNoir => Scheme::DecoNoir,
        ColorScheme::DecoEmerald => Scheme::DecoEmerald,
        ColorScheme::DecoSapphire => Scheme::DecoSapphire,
        ColorScheme::DecoBurgundy => Scheme::DecoBurgundy,
        ColorScheme::DecoIvory => Scheme::DecoIvory,
    };
    (style, scheme)
}

fn ratings(model: ModelRc<i32>) -> [u8; 6] {
    std::array::from_fn(|i| model.row_data(i).unwrap_or(0).clamp(0, 5) as u8)
}

/// Fill in the Add and Edit form.
pub fn show_form(draft: &Draft, form: &Form) {
    draft.set_name(form.name.as_str().into());
    draft.set_price(form.price.as_str().into());
    draft.set_url(form.url.as_str().into());
    draft.set_days(form.days.as_str().into());
    draft.set_lead(form.lead.as_str().into());
    draft.set_delay(form.delay_consequence.into());
    draft.set_alternative(form.adequate_alternative);
    draft.set_necessity(model(form.necessity.map(i32::from)));
    draft.set_want(model(form.want.map(i32::from)));
    let impact = |impact| OwnedImpact::ALL.iter().position(|&i| i == impact);
    draft.set_impact(
        form.owned_impact
            .and_then(impact)
            .map_or(0, |i| i as i32 + 1),
    );
    draft.set_price_rating(form.price_comparison.unwrap_or(0).into());
    draft.set_error("".into());
}

/// What the form holds now. `form` is the one it was filled in with.
pub fn read_form(draft: &Draft, form: &Form) -> Form {
    let mut form = form.clone();
    form.name = draft.get_name().into();
    form.price = draft.get_price().into();
    form.url = draft.get_url().into();
    form.days = draft.get_days().into();
    form.lead = draft.get_lead().into();
    form.delay_consequence = draft.get_delay().clamp(0, 5) as u8;
    form.adequate_alternative = draft.get_alternative();
    form.necessity = ratings(draft.get_necessity());
    form.want = ratings(draft.get_want());
    form.owned_impact = match draft.get_impact() {
        n @ 1..=3 => Some(OwnedImpact::ALL[n as usize - 1]),
        _ => None,
    };
    form.price_comparison = match draft.get_price_rating() {
        n @ 1..=5 => Some(n as u8),
        _ => None,
    };
    form
}

/// Show the score that the form would get.
pub fn show_preview(draft: &Draft, row: &Row) {
    draft.set_score(row.score.try_into().unwrap_or(i32::MAX));
    draft.set_level(row.level);
    draft.set_urgency(row.ratings[1].into());
    draft.set_verdict(verdict(row.recommendation));
    draft.set_recommendation(row.recommendation.label().into());
}

/// Fill in the Settings form.
pub fn show_settings(prefs: &Prefs, settings: &Settings, path: &str) {
    let style = family(settings.appearance.style);
    prefs.set_style(style as i32);
    show_schemes(prefs, settings.appearance.scheme);
    let [necessity, urgency, want] = &settings.weights;
    prefs.set_necessity(necessity.as_str().into());
    prefs.set_urgency(urgency.as_str().into());
    prefs.set_want(want.as_str().into());
    prefs.set_budget(settings.budget.as_str().into());
    prefs.set_follow_today(settings.follow_today);
    prefs.set_date(settings.date.as_str().into());
    prefs.set_path(path.into());
    prefs.set_error("".into());
}

fn chosen_style(prefs: &Prefs) -> UiStyle {
    STYLES[usize::from(prefs.get_style() == 1)].1
}

/// Offer the schemes of the chosen style, and choose `scheme` if it is one of them.
pub fn show_schemes(prefs: &Prefs, scheme: ColorScheme) {
    let style = chosen_style(prefs);
    let keep = style.scheme_or_default(scheme);
    let schemes = style.schemes();
    prefs.set_scheme_names(strings(schemes.iter().map(|s| s.label())));
    let index = schemes.iter().position(|&s| s == keep).unwrap_or(0);
    prefs.set_scheme(index as i32);
}

/// What the Settings form holds now. `settings` is what it was filled in with.
pub fn read_settings(prefs: &Prefs, settings: &Settings) -> Settings {
    let style = chosen_style(prefs);
    let schemes = style.schemes();
    Settings {
        budget: prefs.get_budget().into(),
        weights: [
            prefs.get_necessity().into(),
            prefs.get_urgency().into(),
            prefs.get_want().into(),
        ],
        follow_today: prefs.get_follow_today(),
        date: prefs.get_date().into(),
        appearance: Appearance {
            // A register with a style that this app lacks, such as Modern, keeps it until the user
            // picks another one here.
            style: if family(settings.appearance.style) == family(style) {
                settings.appearance.style
            } else {
                style
            },
            scheme: schemes[(prefs.get_scheme() as usize).min(schemes.len() - 1)],
        },
    }
}

/// Explain the score of the selected item.
pub fn show_details(app: &App, explain: &Explain, details: &Details) {
    if let Some(item) = app.get_items().row_data(app.get_selected() as usize) {
        explain.set_item(item);
    }
    let categories = |categories: [session::Category; 6]| {
        model(categories.map(|c| Category {
            name: c.name.into(),
            rating: c.rating.into(),
            highest: c.highest,
        }))
    };
    explain.set_necessity(categories(details.necessity));
    explain.set_want(categories(details.want));
    let breakdown = &details.breakdown;
    let parts = [
        ("Necessity", breakdown.necessity),
        ("Urgency", breakdown.urgency),
        ("Want", breakdown.want),
    ];
    explain.set_parts(model(parts.map(|(name, part)| Part {
        name: name.into(),
        rating: part.rating.into(),
        weight: part.weight.to_string().into(),
        value: part.value.to_string().into(),
    })));
    let fact = |name: &str, value: String| Fact {
        name: name.into(),
        value: value.into(),
    };
    explain.set_timing(model([
        fact("Added", details.row.added.clone()),
        fact("Needed", details.needed.clone()),
        fact("Age", plural(details.age_days, "day")),
        fact("Lead", plural(details.lead_days, "day")),
        fact("Time until action", details.until_action.clone()),
    ]));
    let alternative = if details.adequate_alternative {
        "Yes"
    } else {
        "No"
    };
    explain.set_evidence(model([
        fact("ID", details.row.id.to_string()),
        fact("Cost", details.row.price_text()),
        fact(
            "Delay consequence",
            format!("{} / 5", details.delay_consequence),
        ),
        fact("Adequate alternative", alternative.into()),
    ]));
    explain.set_comparison(model([
        fact("Impact on owned items", details.owned_impact.into()),
        fact("Price vs similar", details.price_comparison.into()),
    ]));
}
