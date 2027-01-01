//! The open register and its changes, shared by every screen.
//!
//! A change stays in memory until [`Session::save`] succeeds, so a failed save can be retried.
//! Every error is ready to show. What the app calls for each action, with its dialog titles:
//!
//! | Action | Calls |
//! |---|---|
//! | Start | [`Session::open`], then [`Session::view`] |
//! | Show the register, after every change and every save | [`Session::view`]. Errors: "Calculation error" |
//! | Click a row | [`Session::select`] |
//! | Click a column heading | [`Session::sort_by`], then `view`, [`Session::heading`] and [`Session::main_sort`] |
//! | Undo sort | [`Session::undo_sort`] if [`Session::can_undo_sort`], then the same |
//! | Find while typing | [`View::find`], then `select` the first match |
//! | Add | [`Session::new_form`]. Errors: "Date error" |
//! | Edit | [`Session::selected`], [`Session::edit_form`]. Errors: "Edit purchase" |
//! | Apply in either form | [`Session::apply`], then close the form and `save`. Errors: "Check entries", and the form stays open |
//! | Remove | `selected`, ask "Remove the selected item?", [`Session::remove`], `save`. Errors: "Remove purchase" |
//! | Score details | `selected`, [`Session::details`]. Errors: "Score details" |
//! | Open link | `selected`, [`Session::link`]. Errors: "Open link" |
//! | Settings | [`Session::settings`] and [`Session::path`] |
//! | Apply in Settings | [`Session::apply_settings`], then `save` only if it returns true. Errors: "Check settings", and the form stays open |
//! | Save, also with nothing to save | `save`. Errors: "Save failed" |
//! | Export CSV | [`crate::storage::export_csv`] with [`Session::state`] |
//! | Restore CSV | read the backup, ask "Replace the current register and settings with this backup? The restored data will be saved automatically.", [`Session::restore`], `save` |
//! | Reload | if [`Session::dirty`], ask "Discard unsaved changes and reload?", then [`Session::reload`]. Errors: "Reload failed" |
//! | Close | if `dirty`, ask "Save changes before closing?" with Cancel, Discard and Save. Save closes only if `save` succeeds |
#![cfg(target_os = "linux")] // Like `local_date`.

use crate::{
    budget::{self, BudgetCandidate, BudgetDecision, BudgetPlan},
    comparison::OwnedImpact,
    local_date,
    preferences::Appearance,
    product_url,
    ranking::{
        self, Evidence, Purchase, RankedPurchase, Ratings, Recommendation, ScoreBreakdown, Weights,
    },
    rating_labels,
    storage::{self, SavedPurchase, SavedState},
    timing::{Date, Price, PurchaseTiming},
};
use std::{
    cmp::Ordering,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

/// Longest item name, in characters.
pub const NAME_LIMIT: usize = 120;
/// Longest product URL, in characters.
pub const URL_LIMIT: usize = 2048;
const MAX_PURCHASES: usize = 10_000;
const NOT_FOUND: &str = "Item not found";

pub fn money(cents: u64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

/// A number of something, such as "1 day" or "2 days".
pub fn plural(number: impl Into<u64>, name: &str) -> String {
    let number = number.into();
    format!("{number} {name}{}", if number == 1 { "" } else { "s" })
}

fn optional_money(text: &str) -> Result<Option<u64>, String> {
    match text.trim() {
        "" => Ok(None),
        text => text.parse::<Price>().map(|p| Some(p.cents())),
    }
}

fn budget_text(decision: BudgetDecision) -> String {
    match decision {
        BudgetDecision::Selected { .. } => "SELECT".into(),
        BudgetDecision::DeferredInsufficientFunds {
            shortfall_cents, ..
        } => format!("DEFER ${} short", money(shortfall_cents)),
        BudgetDecision::DeferredMissingPrice => "PRICE NEEDED".into(),
        BudgetDecision::DeferredPriority => "WAIT · PRIORITY".into(),
        BudgetDecision::DeferredReview => "REVIEW".into(),
        BudgetDecision::Skipped => "SKIP".into(),
    }
}

/// The values of a purchase that can be shown and sorted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    Item,
    Recommendation,
    Added,
    Cost,
    Needed,
    Necessity,
    Urgency,
    Want,
    Score,
    Budget,
}

impl Column {
    pub const ALL: [Self; 11] = [
        Self::Id,
        Self::Item,
        Self::Recommendation,
        Self::Added,
        Self::Cost,
        Self::Needed,
        Self::Necessity,
        Self::Urgency,
        Self::Want,
        Self::Score,
        Self::Budget,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Id => "ID",
            Self::Item => "Item",
            Self::Recommendation => "Recommendation",
            Self::Added => "Added",
            Self::Cost => "Cost",
            Self::Needed => "Needed",
            Self::Necessity => "N",
            Self::Urgency => "U",
            Self::Want => "W",
            Self::Score => "Score",
            Self::Budget => "Budget",
        }
    }

    fn compare(self, a: &Row, b: &Row) -> Ordering {
        match self {
            Self::Id => a.id.cmp(&b.id),
            Self::Item => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            Self::Recommendation => a.recommendation.label().cmp(b.recommendation.label()),
            Self::Added => a.added.cmp(&b.added),
            Self::Cost => a.price_cents.cmp(&b.price_cents),
            Self::Needed => a.days_until_needed.cmp(&b.days_until_needed),
            Self::Necessity => a.ratings[0].cmp(&b.ratings[0]),
            Self::Urgency => a.ratings[1].cmp(&b.ratings[1]),
            Self::Want => a.ratings[2].cmp(&b.ratings[2]),
            Self::Score => a.score.cmp(&b.score),
            // Shortfalls by amount, before everything else.
            Self::Budget => {
                let key = |row: &Row| (row.shortfall().unwrap_or(u64::MAX), row.budget_text());
                key(a).cmp(&key(b))
            }
        }
    }
}

/// One purchase, scored and with the budget applied.
#[derive(Clone, Debug)]
pub struct Row {
    pub id: u32,
    pub name: String,
    pub recommendation: Recommendation,
    pub reason: &'static str,
    /// None without a budget.
    pub decision: Option<BudgetDecision>,
    pub added: String,
    pub price_cents: Option<u64>,
    pub days_until_needed: Option<u32>,
    pub days_until_action: Option<u32>,
    /// Necessity, urgency and want.
    pub ratings: [u8; 3],
    pub score: u64,
    /// Score as a share of the highest possible score.
    pub level: f32,
}

impl Row {
    fn new(ranked: &RankedPurchase, decision: Option<BudgetDecision>) -> Self {
        let recommendation = decision.map_or(ranked.recommendation, |d| {
            budget::constrain_recommendation(ranked.recommendation, d)
        });
        let parts = ranked.breakdown;
        let parts = [parts.necessity, parts.urgency, parts.want];
        let highest: u64 = parts.iter().map(|p| 5 * u64::from(p.weight)).sum();
        Self {
            id: ranked.purchase.id,
            name: ranked.purchase.name.clone(),
            recommendation,
            reason: if recommendation == ranked.recommendation {
                recommendation.reason()
            } else {
                "Budget allocation overrides the initial recommendation."
            },
            decision,
            added: ranked.purchase.timing.added.to_string(),
            price_cents: ranked.purchase.timing.price.map(Price::cents),
            days_until_needed: ranked.days_until_needed,
            days_until_action: ranked.days_until_action,
            ratings: parts.map(|p| p.rating),
            score: ranked.score,
            level: (ranked.score as f64 / highest as f64) as f32,
        }
    }

    pub fn price_text(&self) -> String {
        self.price_cents
            .map_or_else(|| "—".into(), |cents| format!("${}", money(cents)))
    }

    pub fn needed_text(&self) -> String {
        self.days_until_needed
            .map_or_else(|| "None".into(), |days| format!("{days}d"))
    }

    fn shortfall(&self) -> Option<u64> {
        match self.decision {
            Some(BudgetDecision::DeferredInsufficientFunds {
                shortfall_cents, ..
            }) => Some(shortfall_cents),
            _ => None,
        }
    }

    pub fn budget_text(&self) -> String {
        self.decision
            .map_or_else(|| "No budget".into(), budget_text)
    }
}

/// The register as shown.
#[derive(Clone, Debug)]
pub struct View {
    /// In ranking order until a sort is chosen.
    pub rows: Vec<Row>,
    /// Position of the selected purchase in `rows`.
    pub selected: Option<usize>,
    pub budget_cents: Option<u64>,
    /// None without a budget.
    pub remaining_cents: Option<u64>,
    pub as_of: String,
    /// Item count, date, budget, weights and whether everything is saved, in one line.
    pub status: String,
}

impl View {
    /// Rows whose item name starts with `text`, in the order shown. Ignores case.
    pub fn find(&self, text: &str) -> impl Iterator<Item = &Row> {
        let text = text.to_lowercase();
        self.rows
            .iter()
            .filter(move |row| !text.is_empty() && row.name.to_lowercase().starts_with(&text))
    }
}

/// One rated category in the score details.
#[derive(Clone, Copy, Debug)]
pub struct Category {
    pub name: &'static str,
    pub rating: u8,
    /// "Highest nonzero category; ties share the maximum."
    pub highest: bool,
}

fn categories(names: [&'static str; 6], ratings: [u8; 6]) -> [Category; 6] {
    let highest = ratings.into_iter().max().unwrap_or(0);
    std::array::from_fn(|i| Category {
        name: names[i],
        rating: ratings[i],
        highest: highest > 0 && ratings[i] == highest,
    })
}

/// How one purchase got its score.
#[derive(Clone, Debug)]
pub struct Details {
    /// Name, total score, recommendation and reason.
    pub row: Row,
    pub necessity: [Category; 6],
    pub want: [Category; 6],
    /// Rating, weight and weighted value of each part of the score.
    pub breakdown: ScoreBreakdown,
    pub needed: String,
    pub age_days: u32,
    pub lead_days: u32,
    pub until_action: String,
    pub delay_consequence: u8,
    pub adequate_alternative: bool,
    pub budget: String,
    /// The last two do not change the score.
    pub owned_impact: &'static str,
    pub price_comparison: &'static str,
}

/// The Add or Edit form. Text fields hold what was typed and are checked by [`Session::apply`].
#[derive(Clone, Debug)]
pub struct Form {
    pub name: String,
    /// Cost in USD. Blank if unknown.
    pub price: String,
    /// Optional.
    pub url: String,
    /// Days until needed, counted from today. Blank for no deadline.
    pub days: String,
    pub lead: String,
    pub necessity: [u8; 6],
    pub want: [u8; 6],
    pub delay_consequence: u8,
    pub adequate_alternative: bool,
    pub owned_impact: Option<OwnedImpact>,
    /// 1 to 5, as in [`rating_labels::PRICE`].
    pub price_comparison: Option<u8>,
    /// The day the form was opened.
    today: String,
    /// The purchase being edited.
    original: Option<SavedPurchase>,
}

impl Form {
    fn added(&self) -> &str {
        self.original.as_ref().map_or(&self.today, |p| &p.added)
    }

    /// Days since the purchase was added. Deadlines are stored from that day.
    fn age(&self) -> u32 {
        match (self.added().parse::<Date>(), self.today.parse::<Date>()) {
            (Ok(added), Ok(today)) => added.days_until(today),
            _ => 0,
        }
    }

    /// The days until needed that an edited purchase started with.
    fn original_days(&self) -> String {
        self.original
            .as_ref()
            .and_then(|p| p.needed_in)
            .map(|days| days.saturating_sub(self.age()).to_string())
            .unwrap_or_default()
    }

    /// The deadline to store. An unchanged entry keeps the original, even when it has passed.
    fn needed_in(&self) -> Result<Option<u32>, String> {
        let days = self.days.trim();
        match &self.original {
            Some(original) if days == self.original_days() => Ok(original.needed_in),
            _ if days.is_empty() => Ok(None),
            _ => days
                .parse::<u32>()
                .map_err(|_| "Days must be a nonnegative whole number.")?
                .checked_add(self.age())
                .map(Some)
                .ok_or_else(|| "Deadline is too distant.".into()),
        }
    }

    /// Check every entry. The caller sets the ID of a new purchase.
    fn read(&self) -> Result<SavedPurchase, String> {
        let name = self.name.trim();
        if name.is_empty()
            || name.chars().count() > NAME_LIMIT
            || name.chars().any(char::is_control)
        {
            return Err("Enter an item name of 1–120 characters.".into());
        }
        let price_cents = optional_money(&self.price)?;
        if self.price_comparison.is_some_and(|r| !(1..=5).contains(&r)) {
            return Err("Choose a price comparison rating.".into());
        }
        if !self.url.is_empty() {
            product_url::validate(&self.url)?;
        }
        let needed_in = self.needed_in()?;
        let lead_days = self
            .lead
            .trim()
            .parse()
            .map_err(|_| "Lead days must be a nonnegative whole number.")?;
        if self.necessity.iter().chain(&self.want).any(|&r| r > 5) {
            return Err("Choose all category ratings.".into());
        }
        if self.delay_consequence > 5 {
            return Err("Choose a delay consequence.".into());
        }
        // Evidence from older versions is not in the form, so carry it over.
        let original = self.original.as_ref();
        Ok(SavedPurchase {
            id: original.map_or(0, |p| p.id),
            name: name.into(),
            necessity: self.necessity,
            want: self.want,
            delay_consequence: self.delay_consequence,
            adequate_alternative: self.adequate_alternative,
            added: self.added().into(),
            needed_in,
            lead_days,
            price_cents,
            product_url: (!self.url.is_empty()).then(|| self.url.clone()),
            // Storage only accepts an owned item that has an impact.
            owned_item: original
                .filter(|_| self.owned_impact.is_some())
                .and_then(|p| p.owned_item.clone()),
            owned_impact: self.owned_impact,
            reference_unit_cents: original.and_then(|p| p.reference_unit_cents),
            candidate_unit_cents: original.and_then(|p| p.candidate_unit_cents),
            comparison_unit: original.and_then(|p| p.comparison_unit.clone()),
            price_comparison: self.price_comparison,
        })
    }
}

/// The Settings form. Text fields hold what was typed and are checked by
/// [`Session::apply_settings`].
#[derive(Clone, Debug)]
pub struct Settings {
    /// Budget in USD. Blank for no budget.
    pub budget: String,
    /// Necessity, urgency and want.
    pub weights: [String; 3],
    pub follow_today: bool,
    /// Used only when `follow_today` is off.
    pub date: String,
    /// On a new style, pick the scheme with [`crate::preferences::UiStyle::scheme_or_default`].
    pub appearance: Appearance,
}

pub struct Session {
    state: SavedState,
    path: PathBuf,
    dirty: bool,
    /// The newest sort key comes first. True is descending.
    sort: Vec<(Column, bool)>,
    /// What `sort` was before each choice, oldest first. Not capped, because a step is a few bytes
    /// and every one of them must be able to lead back to ranking order. Like `sort`, never saved.
    earlier_sorts: Vec<Vec<(Column, bool)>>,
    selected: Option<u32>,
}

impl Session {
    /// Open the register, or start an empty one if the file does not exist. Never writes.
    pub fn open(path: PathBuf) -> Result<Self, String> {
        if path.as_os_str().is_empty() {
            return Err("Data file path is empty.".into());
        }
        let state = match fs::symlink_metadata(&path) {
            Ok(_) => storage::load(&path)?,
            Err(e) if e.kind() == ErrorKind::NotFound => SavedState {
                revision: 0,
                weights: [50, 30, 20],
                budget_cents: None,
                as_of: local_date::today()?,
                follow_today: true,
                appearance: Appearance::default(),
                purchases: vec![],
            },
            Err(e) => return Err(format!("Cannot inspect {}: {e}", path.display())),
        };
        Ok(Self {
            state,
            path,
            dirty: false,
            sort: vec![],
            earlier_sorts: vec![],
            selected: None,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn state(&self) -> &SavedState {
        &self.state
    }

    /// Whether there are changes that are not in the file.
    pub fn dirty(&self) -> bool {
        self.dirty
    }

    /// Write the register. On failure the changes stay, and saving can be tried again.
    pub fn save(&mut self) -> Result<(), String> {
        if let Some(folder) = self.path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(folder)
                .map_err(|e| format!("Cannot create {}: {e}", folder.display()))?;
        }
        self.state.revision = storage::save(&self.path, &self.state)?;
        self.dirty = false;
        Ok(())
    }

    /// What to do after a failed save if another program changed, damaged or deleted the file,
    /// because then saving again cannot work.
    pub fn save_advice(&self) -> Option<&'static str> {
        const UNREADABLE: &str =
            "The register can no longer be read: use Export CSV to keep your items.";
        match fs::symlink_metadata(&self.path) {
            Ok(file) if file.is_symlink() => return Some("The register is a link, and the app does not save to links: use Export CSV, close the app, move the link away, start again and use Restore CSV."),
            // Opening a pipe would wait forever.
            Ok(file) if !file.is_file() => return Some(UNREADABLE),
            Err(e) if e.kind() == ErrorKind::NotFound => {
                // At revision 0 it was never saved.
                return (self.state.revision != 0).then_some("The register was deleted: use Export CSV, then reopen the app and use Restore CSV.");
            }
            _ => {}
        }
        match storage::load(&self.path) {
            Err(_) => Some(UNREADABLE),
            Ok(saved) if saved.revision != self.state.revision => Some("Another program changed the register: use Reload, or Export CSV first to keep your changes."),
            Ok(_) => None,
        }
    }

    /// Go back to the file, dropping unsaved changes. On failure nothing changes.
    pub fn reload(&mut self) -> Result<(), String> {
        self.state = storage::load(&self.path)?;
        self.dirty = false;
        Ok(())
    }

    /// Replace everything with a backup that the user has confirmed.
    pub fn restore(&mut self, backup: SavedState) {
        self.state = SavedState {
            // The revision belongs to the local file, not the backup.
            revision: self.state.revision,
            ..backup
        };
        self.dirty = true;
    }

    pub fn select(&mut self, id: Option<u32>) {
        self.selected = id;
    }

    /// The ID of the selected purchase, or the message to show without one.
    pub fn selected(&self) -> Result<u32, String> {
        self.selected.ok_or_else(|| "Select a row first.".into())
    }

    /// Sort by this column first, with earlier choices breaking ties. Repeating the first column
    /// reverses it.
    pub fn sort_by(&mut self, column: Column) {
        self.earlier_sorts.push(self.sort.clone());
        let descending = match self.sort.iter().position(|&(c, _)| c == column) {
            Some(0) => !self.sort.remove(0).1,
            Some(i) => self.sort.remove(i).1,
            None => false,
        };
        self.sort.insert(0, (column, descending));
    }

    pub fn can_undo_sort(&self) -> bool {
        !self.earlier_sorts.is_empty()
    }

    /// Go back to the order before the last choice. Does nothing without one.
    pub fn undo_sort(&mut self) {
        if let Some(sort) = self.earlier_sorts.pop() {
            self.sort = sort;
        }
    }

    /// The column chosen last and whether it is descending. None in ranking order.
    pub fn main_sort(&self) -> Option<(Column, bool)> {
        self.sort.first().copied()
    }

    /// The column label, with an arrow for the direction on the main sort only: "Score ↓".
    pub fn heading(&self, column: Column) -> String {
        let label = column.label();
        match self.main_sort() {
            Some((main, descending)) if main == column => {
                format!("{label} {}", if descending { "↓" } else { "↑" })
            }
            _ => label.into(),
        }
    }

    /// Move the date to today if it follows today, then score, budget and sort every purchase.
    pub fn view(&mut self) -> Result<View, String> {
        if self.state.follow_today {
            self.state.as_of = local_date::today()?;
        }
        let purchases = self.purchases()?;
        let (ranked, plan) = self.rank(&purchases)?;
        // The budget is spent in ranking order. Sorting only changes what is shown.
        let mut rows: Vec<_> = ranked
            .iter()
            .enumerate()
            .map(|(i, r)| Row::new(r, plan.as_ref().map(|p| p.lines[i].decision)))
            .collect();
        if !self.sort.is_empty() {
            rows.sort_by(|a, b| {
                self.sort
                    .iter()
                    .map(|&(column, descending)| {
                        let order = column.compare(a, b);
                        if descending {
                            order.reverse()
                        } else {
                            order
                        }
                    })
                    .find(|order| order.is_ne())
                    .unwrap_or_else(|| a.id.cmp(&b.id))
            });
        }
        let selected = rows.iter().position(|row| Some(row.id) == self.selected);
        if selected.is_none() {
            self.selected = None;
        }
        let budget_cents = self.state.budget_cents;
        let remaining_cents = plan.map(|p| p.remaining_cents);
        Ok(View {
            status: self.status(budget_cents.zip(remaining_cents)),
            rows,
            selected,
            budget_cents,
            remaining_cents,
            as_of: self.state.as_of.clone(),
        })
    }

    /// `budget` is the whole budget and what remains of it.
    fn status(&self, budget: Option<(u64, u64)>) -> String {
        let budget = budget.map_or_else(
            || "Budget not set".into(),
            |(budget, remaining)| {
                format!(
                    "Budget ${}   |   Remaining ${}",
                    money(budget),
                    money(remaining)
                )
            },
        );
        let [n, u, w] = self.state.weights;
        format!(
            "STATUS / {}   |   As of {}   |   {budget}   |   Weights {n}/{u}/{w}   |   {}",
            plural(self.state.purchases.len() as u64, "item"),
            self.state.as_of,
            if self.dirty {
                "Unsaved"
            } else {
                "Auto save on"
            }
        )
    }

    pub fn details(&self, id: u32) -> Result<Details, String> {
        let saved = self.purchase(id)?;
        let purchases = self.purchases()?;
        let (ranked, plan) = self.rank(&purchases)?;
        let rank = ranked
            .iter()
            .position(|r| r.purchase.id == id)
            .ok_or(NOT_FOUND)?;
        let ranked = &ranked[rank];
        let decision = plan.map(|p| p.lines[rank].decision);
        Ok(Details {
            row: Row::new(ranked, decision),
            necessity: categories(ranking::NECESSITY_CATEGORIES, saved.necessity),
            want: categories(ranking::WANT_CATEGORIES, saved.want),
            breakdown: ranked.breakdown,
            needed: saved.needed_in.map_or_else(
                || "No deadline".into(),
                |days| format!("{} from entry", plural(days, "day")),
            ),
            age_days: ranked.age_days,
            lead_days: saved.lead_days,
            until_action: ranked
                .days_until_action
                .map_or_else(|| "No deadline".into(), |days| plural(days, "day")),
            delay_consequence: saved.delay_consequence,
            adequate_alternative: saved.adequate_alternative,
            budget: decision.map_or_else(|| "No budget set".into(), budget_text),
            owned_impact: saved
                .owned_impact
                .map_or("Not recorded", OwnedImpact::label),
            price_comparison: saved
                .price_comparison
                .and_then(|r| rating_labels::PRICE.get(usize::from(r).checked_sub(1)?))
                .copied()
                .unwrap_or("Not rated"),
        })
    }

    /// The checked product URL, ready to open.
    pub fn link(&self, id: u32) -> Result<&str, String> {
        let url = self
            .purchase(id)?
            .product_url
            .as_deref()
            .ok_or("No product URL is set for this item.")?;
        product_url::validate(url)?;
        Ok(url)
    }

    /// A blank form for a new purchase, added today.
    pub fn new_form(&self) -> Result<Form, String> {
        Ok(Form {
            name: String::new(),
            price: String::new(),
            url: String::new(),
            days: String::new(),
            lead: "0".into(),
            necessity: [0; 6],
            want: [0; 6],
            delay_consequence: 0,
            adequate_alternative: false,
            owned_impact: None,
            price_comparison: None,
            today: local_date::today()?,
            original: None,
        })
    }

    /// A form filled in with a saved purchase.
    pub fn edit_form(&self, id: u32) -> Result<Form, String> {
        let p = self.purchase(id)?;
        let mut form = Form {
            name: p.name.clone(),
            price: p.price_cents.map(money).unwrap_or_default(),
            url: p.product_url.clone().unwrap_or_default(),
            lead: p.lead_days.to_string(),
            necessity: p.necessity,
            want: p.want,
            delay_consequence: p.delay_consequence,
            adequate_alternative: p.adequate_alternative,
            owned_impact: p.owned_impact,
            price_comparison: p.price_comparison,
            original: Some(p.clone()),
            ..self.new_form()?
        };
        form.days = form.original_days();
        Ok(form)
    }

    /// Score an unfinished form, before any budget. Days that cannot be read yet count as blank.
    pub fn preview(&self, form: &Form) -> Result<Row, String> {
        let purchase = [Purchase {
            id: 0,
            name: String::new(),
            ratings: Ratings::from_categories(form.necessity, form.want)?,
            evidence: Evidence::new(form.delay_consequence, form.adequate_alternative)?,
            timing: PurchaseTiming {
                added: form.added().parse()?,
                price: None,
                needed_in: form.needed_in().unwrap_or(None),
                lead_days: form.lead.trim().parse().unwrap_or(0),
            },
        }];
        // The register may still show yesterday if it was left open.
        let as_of = if self.state.follow_today {
            &form.today
        } else {
            &self.state.as_of
        };
        let ranked = ranking::rank(&purchase, self.weights()?, as_of.parse()?)?;
        Ok(Row::new(&ranked[0], None))
    }

    /// Check the form, then add or replace its purchase. Returns the purchase ID.
    pub fn apply(&mut self, form: &Form) -> Result<u32, String> {
        let mut purchase = form.read()?;
        let purchases = &mut self.state.purchases;
        if form.original.is_some() {
            let id = purchase.id;
            *purchases.iter_mut().find(|p| p.id == id).ok_or(NOT_FOUND)? = purchase;
            self.dirty = true;
            return Ok(id);
        }
        let highest = purchases.iter().map(|p| p.id).max().unwrap_or(0);
        purchase.id = highest
            .checked_add(1)
            .ok_or("No more item IDs available.")?;
        if purchases.len() >= MAX_PURCHASES {
            return Err("Register limit reached.".into());
        }
        let id = purchase.id;
        purchases.push(purchase);
        self.dirty = true;
        Ok(id)
    }

    pub fn remove(&mut self, id: u32) {
        self.state.purchases.retain(|p| p.id != id);
        self.dirty = true;
    }

    /// The Settings form, filled in with the current settings.
    pub fn settings(&self) -> Settings {
        Settings {
            budget: self.state.budget_cents.map(money).unwrap_or_default(),
            weights: self.state.weights.map(|w| w.to_string()),
            follow_today: self.state.follow_today,
            date: self.state.as_of.clone(),
            appearance: self.state.appearance,
        }
    }

    /// Check and apply the Settings form. Returns whether anything changed.
    pub fn apply_settings(&mut self, settings: &Settings) -> Result<bool, String> {
        let budget_cents = optional_money(&settings.budget)?;
        let mut weights = [0; 3];
        for (weight, text) in weights.iter_mut().zip(&settings.weights) {
            *weight = text
                .trim()
                .parse()
                .map_err(|_| "Weights must be nonnegative whole numbers.")?;
        }
        Weights::new(weights[0], weights[1], weights[2])?;
        let as_of = if settings.follow_today {
            local_date::today()?
        } else {
            settings.date.trim().to_string()
        };
        as_of.parse::<Date>()?;
        let appearance = settings.appearance;
        if !appearance.style.schemes().contains(&appearance.scheme) {
            return Err("Choose a color scheme.".into());
        }
        let state = &mut self.state;
        let changed = state.budget_cents != budget_cents
            || state.weights != weights
            || state.follow_today != settings.follow_today
            || state.as_of != as_of
            || state.appearance != appearance;
        state.budget_cents = budget_cents;
        state.weights = weights;
        state.follow_today = settings.follow_today;
        state.as_of = as_of;
        state.appearance = appearance;
        self.dirty |= changed;
        Ok(changed)
    }

    fn purchase(&self, id: u32) -> Result<&SavedPurchase, String> {
        let mut purchases = self.state.purchases.iter();
        purchases
            .find(|p| p.id == id)
            .ok_or_else(|| NOT_FOUND.into())
    }

    fn weights(&self) -> Result<Weights, String> {
        let [necessity, urgency, want] = self.state.weights;
        Weights::new(necessity, urgency, want)
    }

    fn purchases(&self) -> Result<Vec<Purchase>, String> {
        let purchase = |p: &SavedPurchase| {
            Ok(Purchase {
                id: p.id,
                name: p.name.clone(),
                ratings: Ratings::from_categories(p.necessity, p.want)?,
                evidence: Evidence::new(p.delay_consequence, p.adequate_alternative)?,
                timing: PurchaseTiming {
                    added: p.added.parse()?,
                    // The library only builds a price from text.
                    price: p
                        .price_cents
                        .map(|cents| money(cents).parse())
                        .transpose()?,
                    needed_in: p.needed_in,
                    lead_days: p.lead_days,
                },
            })
        };
        self.state.purchases.iter().map(purchase).collect()
    }

    /// Rank by score, then spend the budget in that order.
    fn rank<'a>(
        &self,
        purchases: &'a [Purchase],
    ) -> Result<(Vec<RankedPurchase<'a>>, Option<BudgetPlan>), String> {
        let ranked = ranking::rank(purchases, self.weights()?, self.state.as_of.parse()?)?;
        let candidates: Vec<_> = ranked
            .iter()
            .map(|r| BudgetCandidate {
                id: r.purchase.id,
                cost_cents: r.purchase.timing.price.map(Price::cents),
                recommendation: r.recommendation,
            })
            .collect();
        let budget = self.state.budget_cents;
        let plan = budget.map(|b| budget::select(b, &candidates)).transpose()?;
        Ok((ranked, plan))
    }
}
