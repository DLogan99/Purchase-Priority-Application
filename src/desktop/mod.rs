mod ffi;
mod icon;
mod integration;
mod layout;
#[path = "../rating_labels.rs"]
mod rating_labels;
mod theme;
use ffi::*;
use layout::Chrome;
use purchase_priority::{
    budget::{self, BudgetCandidate, BudgetDecision},
    comparison::OwnedImpact,
    preferences::{Appearance, ColorScheme, UiStyle},
    product_url,
    ranking::{self, Evidence, Purchase, Ratings, Weights},
    storage::{self, SavedPurchase, SavedState},
    timing::{Date, Price, PurchaseTiming},
};
use std::{
    ffi::{c_void, CStr, CString},
    path::PathBuf,
    ptr::null_mut,
};

const OK: i32 = 1;
const CANCEL: i32 = 0;
const STRING_COLS: usize = 11;
const COLUMN_WIDTHS: [i32; STRING_COLS] = [90, 220, 180, 135, 120, 110, 90, 90, 90, 105, 155];
const TITLES: [&str; STRING_COLS] = [
    "ID",
    "Item",
    "Recommendation",
    "Added",
    "Cost",
    "Needed",
    "N",
    "U",
    "W",
    "Score",
    "Budget",
];

fn cs(s: &str) -> CString {
    CString::new(s.replace('\0', " ")).expect("NUL removed")
}
const CONTROL_MASK: u32 = 1 << 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Add,
    Edit,
    Remove,
    Details,
    OpenLink,
    Settings,
    Save,
    Export,
    Import,
    Reload,
}

const ACTION_GROUPS: [&[Action]; 3] = [
    &[Action::Add, Action::Edit, Action::Remove],
    &[Action::Details, Action::OpenLink, Action::Settings],
    &[Action::Save, Action::Export, Action::Import, Action::Reload],
];

impl Action {
    fn label(self) -> &'static str {
        match self {
            Self::Add => "Add",
            Self::Edit => "Edit",
            Self::Remove => "Remove",
            Self::Details => "Score details",
            Self::OpenLink => "Open link",
            Self::Settings => "Settings",
            Self::Save => "Save",
            Self::Export => "Export CSV",
            Self::Import => "Restore CSV",
            Self::Reload => "Reload",
        }
    }

    fn shortcut(self) -> Option<(u32, &'static str)> {
        match self {
            Self::Add => Some((b'n' as u32, "Ctrl+N")),
            Self::Edit => Some((b'e' as u32, "Ctrl+E")),
            Self::Save => Some((b's' as u32, "Ctrl+S")),
            _ => None,
        }
    }

    fn callback(self) -> unsafe extern "C" fn(Widget, Ptr) {
        match self {
            Self::Add => add_clicked,
            Self::Edit => edit_clicked,
            Self::Remove => remove_clicked,
            Self::Details => details_clicked,
            Self::OpenLink => open_link_clicked,
            Self::Settings => settings_clicked,
            Self::Save => save_clicked,
            Self::Export => export_clicked,
            Self::Import => import_clicked,
            Self::Reload => reload_clicked,
        }
    }
}

unsafe fn style(widget: Widget, class: &str) {
    gtk_style_context_add_class(gtk_widget_get_style_context(widget), cs(class).as_ptr());
}

unsafe fn theme_provider(appearance: Appearance) -> Result<Ptr, String> {
    let css = theme::stylesheet(appearance);
    let provider = gtk_css_provider_new();
    let mut error = null_mut();
    let loaded = gtk_css_provider_load_from_data(
        provider,
        css.as_ptr().cast(),
        css.len() as isize,
        &mut error,
    );
    if loaded == 0 {
        let message = if error.is_null() {
            "unknown CSS error".into()
        } else {
            CStr::from_ptr((*(error as *const GError)).message)
                .to_string_lossy()
                .into_owned()
        };
        if !error.is_null() {
            g_error_free(error);
        }
        g_object_unref(provider);
        return Err(format!("Cannot load the built-in desktop theme: {message}"));
    }
    Ok(provider)
}

// The screen and the caller each retain a reference until remove_theme.
unsafe fn install_theme(appearance: Appearance) -> Result<Ptr, String> {
    let screen = gdk_screen_get_default();
    if screen.is_null() {
        return Err("Cannot find the desktop screen.".into());
    }
    let provider = theme_provider(appearance)?;
    gtk_style_context_add_provider_for_screen(screen, provider, 600);
    Ok(provider)
}

unsafe fn remove_theme(provider: Ptr) {
    let screen = gdk_screen_get_default();
    if !screen.is_null() {
        gtk_style_context_remove_provider_for_screen(screen, provider);
    }
    g_object_unref(provider);
}

unsafe fn text(w: Widget) -> String {
    CStr::from_ptr(gtk_entry_get_text(w))
        .to_string_lossy()
        .into_owned()
}
unsafe fn entry(s: &str) -> Widget {
    let w = gtk_entry_new();
    gtk_entry_set_text(w, cs(s).as_ptr());
    w
}
unsafe fn label(s: &str) -> Widget {
    let w = gtk_label_new(cs(s).as_ptr());
    gtk_label_set_xalign(w, 0.0);
    w
}
unsafe fn styled_label(s: &str, class: &str) -> Widget {
    let w = label(s);
    style(w, class);
    w
}
unsafe fn section(g: Widget, row: i32, title: &str) {
    gtk_grid_attach(g, styled_label(title, "ppa-section"), 0, row, 2, 1);
}
unsafe fn button(container: Widget, action: Action, accelerators: Ptr, data: Ptr) {
    let w = gtk_button_new_with_label(cs(action.label()).as_ptr());
    if action == Action::Add {
        style(w, "primary-action");
    }
    let hint = action.shortcut().map_or_else(
        || action.label().to_string(),
        |(_, key)| format!("{} ({key})", action.label()),
    );
    gtk_widget_set_tooltip_text(w, cs(&hint).as_ptr());
    bind_shortcut(w, action, accelerators);
    gtk_box_pack_start(container, w, 0, 0, 2);
    g_signal_connect_data(
        w,
        cs("clicked").as_ptr(),
        action.callback() as *const c_void,
        data,
        None,
        0,
    );
}
unsafe fn bind_shortcut(widget: Widget, action: Action, accelerators: Ptr) {
    if let Some((key, _)) = action.shortcut() {
        gtk_widget_add_accelerator(
            widget,
            cs("clicked").as_ptr(),
            accelerators,
            key,
            CONTROL_MASK,
            1,
        );
    }
}
unsafe fn dialog(parent: Widget, title: &str, accept: &str) -> (Widget, Widget) {
    let d = gtk_dialog_new();
    gtk_window_set_title(d, cs(title).as_ptr());
    gtk_window_set_transient_for(d, parent);
    gtk_window_set_modal(d, 1);
    gtk_dialog_add_button(d, cs("Cancel").as_ptr(), CANCEL);
    gtk_dialog_add_button(d, cs(accept).as_ptr(), OK);
    gtk_dialog_set_default_response(d, OK);
    let area = gtk_dialog_get_content_area(d);
    gtk_container_set_border_width(area, 12);
    (d, area)
}
// Fit the dialog to the parent monitor's usable area, leaving room for window decorations.
unsafe fn size_editor(parent: Widget, dialog: Widget) {
    let display = gtk_widget_get_display(parent);
    let window = gtk_widget_get_window(parent);
    let mut monitor = if display.is_null() || window.is_null() {
        null_mut()
    } else {
        gdk_display_get_monitor_at_window(display, window)
    };
    if monitor.is_null() && !display.is_null() {
        monitor = gdk_display_get_primary_monitor(display);
    }
    let (width, height) = if monitor.is_null() {
        (850, 760)
    } else {
        let mut area = GdkRectangle {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        };
        gdk_monitor_get_workarea(monitor, &mut area);
        (
            (area.width - 48).clamp(1, 850),
            (area.height - 80).clamp(1, 760),
        )
    };
    gtk_window_set_resizable(dialog, 1);
    gtk_window_set_position(dialog, 4); // GTK_WIN_POS_CENTER_ON_PARENT
    gtk_window_set_default_size(dialog, width, height);
}

unsafe fn message(parent: Widget, title: &str, body: &str, confirm: bool) -> bool {
    let d = gtk_dialog_new();
    gtk_window_set_title(d, cs(title).as_ptr());
    gtk_window_set_transient_for(d, parent);
    gtk_window_set_modal(d, 1);
    let area = gtk_dialog_get_content_area(d);
    gtk_container_set_border_width(area, 14);
    gtk_box_pack_start(area, label(body), 0, 0, 4);
    if confirm {
        gtk_dialog_add_button(d, cs("Cancel").as_ptr(), CANCEL);
    }
    gtk_dialog_add_button(d, cs(if confirm { "Confirm" } else { "OK" }).as_ptr(), OK);
    gtk_widget_show_all(d);
    let response = gtk_dialog_run(d);
    gtk_widget_destroy(d);
    response == OK
}
unsafe fn detail_message(parent: Widget, body: &str) {
    let d = gtk_dialog_new();
    gtk_window_set_title(d, cs("Score details").as_ptr());
    gtk_window_set_transient_for(d, parent);
    gtk_window_set_modal(d, 1);
    gtk_window_set_default_size(d, 520, 520);
    let area = gtk_dialog_get_content_area(d);
    gtk_container_set_border_width(area, 12);
    let scroll = gtk_scrolled_window_new(null_mut(), null_mut());
    gtk_scrolled_window_set_policy(scroll, 1, 1);
    gtk_scrolled_window_set_min_content_height(scroll, 350);
    gtk_scrolled_window_set_min_content_width(scroll, 440);
    gtk_box_pack_start(area, scroll, 1, 1, 2);
    gtk_container_add(scroll, label(body));
    gtk_dialog_add_button(d, cs("OK").as_ptr(), OK);
    gtk_widget_show_all(d);
    gtk_dialog_run(d);
    gtk_widget_destroy(d);
}

fn category_details(names: [&str; 6], values: [u8; 6]) -> String {
    let highest = values.iter().copied().max().unwrap_or(0);
    names
        .iter()
        .zip(values)
        .map(|(name, value)| {
            let winner = if highest > 0 && value == highest {
                " *"
            } else {
                ""
            };
            format!("  {name}: {value}/5{winner}")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

unsafe fn grid() -> Widget {
    let g = gtk_grid_new();
    gtk_grid_set_row_spacing(g, 6);
    gtk_grid_set_column_spacing(g, 12);
    g
}
unsafe fn field(g: Widget, row: i32, title: &str, w: Widget) {
    let caption = label(title);
    atk_object_set_name(gtk_widget_get_accessible(w), cs(title).as_ptr());
    gtk_grid_attach(g, caption, 0, row, 1, 1);
    gtk_grid_attach(g, w, 1, row, 1, 1);
}
unsafe fn choice(values: &[&str], selected: u8) -> Widget {
    let w = gtk_combo_box_text_new();
    for s in values {
        gtk_combo_box_text_append_text(w, cs(s).as_ptr());
    }
    gtk_combo_box_set_active(w, selected as i32);
    w
}
// The scheme picker lists only the schemes of the style shown in the other picker.
struct SchemePicker {
    combo: Widget,
    style: UiStyle,
}

impl SchemePicker {
    unsafe fn selected(&self) -> Option<ColorScheme> {
        let index = gtk_combo_box_get_active(self.combo) as usize;
        self.style.schemes().get(index).copied()
    }

    unsafe fn show(&mut self, style: UiStyle, current: ColorScheme) {
        self.style = style;
        gtk_combo_box_text_remove_all(self.combo);
        let keep = style.scheme_or_default(current);
        for (index, scheme) in style.schemes().iter().enumerate() {
            gtk_combo_box_text_append_text(self.combo, cs(scheme.label()).as_ptr());
            if *scheme == keep {
                gtk_combo_box_set_active(self.combo, index as i32);
            }
        }
    }
}

unsafe extern "C" fn style_changed(combo: Widget, data: Ptr) {
    let picker = &mut *data.cast::<SchemePicker>();
    let index = gtk_combo_box_get_active(combo) as usize;
    if let Some(&style) = UiStyle::ALL.get(index) {
        let current = picker.selected().unwrap_or(style.schemes()[0]);
        picker.show(style, current);
    }
}

fn money(cents: u64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}
fn optional_money(s: &str) -> Result<Option<u64>, String> {
    if s.trim().is_empty() {
        Ok(None)
    } else {
        s.trim().parse::<Price>().map(|p| Some(p.cents()))
    }
}
unsafe fn local_today() -> Result<String, String> {
    let dt = g_date_time_new_now_local();
    if dt.is_null() {
        return Err("Cannot read the local date".into());
    }
    let strptr = g_date_time_format(dt, cs("%Y-%m-%d").as_ptr());
    g_date_time_unref(dt);
    if strptr.is_null() {
        return Err("Cannot format the local date".into());
    }
    let s = CStr::from_ptr(strptr).to_string_lossy().into_owned();
    g_free(strptr.cast());
    Ok(s)
}
fn data_path() -> Result<PathBuf, String> {
    if let Some(p) = std::env::var_os("PPA_DATA_FILE") {
        return Ok(p.into());
    }
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")))
        .ok_or("HOME or XDG_DATA_HOME must be set")?;
    Ok(base.join("ppa/state.ppa"))
}

struct App {
    state: SavedState,
    path: PathBuf,
    window: Widget,
    store: Widget,
    view: Widget,
    summary: Widget,
    empty_hint: Widget,
    chrome: Chrome,
    theme_provider: Ptr,
    dirty: bool,
    sort: Vec<(usize, bool)>,
    visible_rows: Vec<(u32, [String; STRING_COLS])>,
}
fn initial() -> Result<SavedState, String> {
    Ok(SavedState {
        revision: 0,
        weights: [50, 30, 20],
        budget_cents: None,
        as_of: unsafe { local_today()? },
        follow_today: true,
        appearance: Appearance::default(),
        purchases: vec![],
    })
}
fn domain(p: &SavedPurchase) -> Result<Purchase, String> {
    Ok(Purchase {
        id: p.id,
        name: p.name.clone(),
        ratings: Ratings::from_categories(p.necessity, p.want)?,
        evidence: Evidence::new(p.delay_consequence, p.adequate_alternative)?,
        timing: PurchaseTiming {
            added: p.added.parse::<Date>()?,
            price: p
                .price_cents
                .map(money)
                .map(|s| s.parse::<Price>())
                .transpose()?,
            needed_in: p.needed_in,
            lead_days: p.lead_days,
        },
    })
}
fn decision_text(d: BudgetDecision) -> String {
    match d {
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
impl App {
    unsafe fn render(&mut self) -> Result<(), String> {
        if self.state.follow_today {
            self.state.as_of = local_today()?;
        }
        let date = self.state.as_of.parse::<Date>()?;
        let [n, u, w] = self.state.weights;
        let weights = Weights::new(n, u, w)?;
        let purchases = self
            .state
            .purchases
            .iter()
            .map(domain)
            .collect::<Result<Vec<_>, _>>()?;
        let ranks = ranking::rank(&purchases, weights, date)?;
        let candidates: Vec<_> = ranks
            .iter()
            .map(|r| BudgetCandidate {
                id: r.purchase.id,
                cost_cents: r.purchase.timing.price.map(Price::cents),
                recommendation: r.recommendation,
            })
            .collect();
        let plan = self
            .state
            .budget_cents
            .map(|b| budget::select(b, &candidates))
            .transpose()?;
        // Allocation always uses ranking order. Sorting changes only the displayed rows.
        let recommendation = |i: usize| {
            let r = &ranks[i];
            plan.as_ref()
                .map_or(r.recommendation, |p| {
                    budget::constrain_recommendation(r.recommendation, p.lines[i].decision)
                })
                .label()
        };
        let mut order: Vec<_> = (0..ranks.len()).collect();
        if !self.sort.is_empty() {
            order.sort_by(|&a, &b| {
                let (x, y) = (&ranks[a], &ranks[b]);
                let compare = |column| match column {
                    0 => x.purchase.id.cmp(&y.purchase.id),
                    1 => x
                        .purchase
                        .name
                        .to_lowercase()
                        .cmp(&y.purchase.name.to_lowercase()),
                    2 => recommendation(a).cmp(recommendation(b)),
                    3 => x
                        .purchase
                        .timing
                        .added
                        .to_string()
                        .cmp(&y.purchase.timing.added.to_string()),
                    4 => x
                        .purchase
                        .timing
                        .price
                        .map(Price::cents)
                        .cmp(&y.purchase.timing.price.map(Price::cents)),
                    5 => x.days_until_needed.cmp(&y.days_until_needed),
                    6 => x
                        .breakdown
                        .necessity
                        .rating
                        .cmp(&y.breakdown.necessity.rating),
                    7 => x.breakdown.urgency.rating.cmp(&y.breakdown.urgency.rating),
                    8 => x.breakdown.want.rating.cmp(&y.breakdown.want.rating),
                    9 => x.score.cmp(&y.score),
                    10 => {
                        let status = |i: usize| {
                            plan.as_ref().map_or_else(
                                || "No budget".into(),
                                |p| decision_text(p.lines[i].decision),
                            )
                        };
                        status(a).cmp(&status(b))
                    }
                    _ => std::cmp::Ordering::Equal,
                };
                self.sort
                    .iter()
                    .find_map(|&(column, descending)| {
                        let cmp = compare(column);
                        (cmp != std::cmp::Ordering::Equal).then_some(if descending {
                            cmp.reverse()
                        } else {
                            cmp
                        })
                    })
                    .unwrap_or_else(|| x.purchase.id.cmp(&y.purchase.id))
            });
        }
        let selected = self.selected();
        let selection = gtk_tree_view_get_selection(self.view);
        gtk_list_store_clear(self.store);
        self.visible_rows.clear();
        for i in order {
            let r = &ranks[i];
            let price = r
                .purchase
                .timing
                .price
                .map(|p| format!("${}", money(p.cents())))
                .unwrap_or_else(|| "—".into());
            let needed = r
                .days_until_needed
                .map(|n| format!("{n}d"))
                .unwrap_or_else(|| "None".into());
            let status = plan
                .as_ref()
                .map(|p| decision_text(p.lines[i].decision))
                .unwrap_or_else(|| "No budget".into());
            let values = [
                r.purchase.id.to_string(),
                r.purchase.name.clone(),
                plan.as_ref()
                    .map_or(r.recommendation, |p| {
                        budget::constrain_recommendation(r.recommendation, p.lines[i].decision)
                    })
                    .label()
                    .into(),
                r.purchase.timing.added.to_string(),
                price,
                needed,
                r.breakdown.necessity.rating.to_string(),
                r.breakdown.urgency.rating.to_string(),
                r.breakdown.want.rating.to_string(),
                r.score.to_string(),
                status,
            ];
            let mut iter = std::mem::MaybeUninit::<TreeIter>::uninit();
            gtk_list_store_append(self.store, iter.as_mut_ptr());
            let iter = iter.as_mut_ptr();
            for (col, value) in values.iter().enumerate() {
                gtk_list_store_set(self.store, iter, col as i32, cs(value).as_ptr(), -1_i32);
            }
            self.visible_rows.push((r.purchase.id, values));
            if selected == Some(r.purchase.id) {
                gtk_tree_selection_select_iter(selection, iter);
            }
        }
        self.chrome.update(
            ranks.len(),
            plan.as_ref().map(|p| p.remaining_cents),
            &self.state.as_of,
        );
        let budget = match (&plan, self.state.budget_cents) {
            (Some(p), Some(b)) => format!(
                "Budget ${}   |   Remaining ${}",
                money(b),
                money(p.remaining_cents)
            ),
            _ => "Budget not set".into(),
        };
        let summary = format!(
            "STATUS / {} items   |   As of {}   |   {}   |   Weights {n}/{u}/{w}{}",
            ranks.len(),
            self.state.as_of,
            budget,
            if self.dirty {
                "   |   Unsaved"
            } else {
                "   |   Auto save on"
            }
        );
        gtk_label_set_text(self.summary, cs(&summary).as_ptr());
        gtk_widget_set_visible(self.empty_hint, ranks.is_empty() as i32);
        Ok(())
    }
    // Install the new provider first so a parse failure leaves the current UI intact.
    unsafe fn apply_appearance(&mut self, appearance: Appearance) -> Result<(), String> {
        if self.state.appearance != appearance {
            let provider = install_theme(appearance)?;
            remove_theme(self.theme_provider);
            self.theme_provider = provider;
        }
        self.chrome.apply(appearance.style);
        Ok(())
    }
    unsafe fn refresh(&mut self) {
        if let Err(e) = self.render() {
            message(self.window, "Calculation error", &e, false);
        }
    }
    unsafe fn selected(&self) -> Option<u32> {
        let selection = gtk_tree_view_get_selection(self.view);
        let mut model = null_mut();
        let mut iter = std::mem::MaybeUninit::<TreeIter>::uninit();
        if gtk_tree_selection_get_selected(selection, &mut model, iter.as_mut_ptr()) == 0 {
            return None;
        }
        let mut s: *mut std::ffi::c_char = null_mut();
        gtk_tree_model_get(model, iter.as_mut_ptr(), 0_i32, &mut s, -1_i32);
        if s.is_null() {
            return None;
        }
        let id = CStr::from_ptr(s).to_string_lossy().parse().ok();
        g_free(s.cast());
        id
    }
}

fn rating_choice(labels: &[&str; 6], selected: u8) -> Widget {
    let formatted: [String; 6] = std::array::from_fn(|i| format!("{i} — {}", labels[i]));
    let refs: [&str; 6] = std::array::from_fn(|i| formatted[i].as_str());
    unsafe { choice(&refs, selected) }
}

const DELAY: [&str; 6] = [
    "0 — No consequence",
    "1 — Minor delay impact",
    "2 — Manageable delay impact",
    "3 — Significant delay impact",
    "4 — Serious delay impact",
    "5 — Critical delay impact",
];

unsafe fn edit_purchase(app: *mut App, editing: Option<u32>) {
    let mut applied = false;
    let previous =
        editing.and_then(|id| (*app).state.purchases.iter().find(|p| p.id == id).cloned());
    let now = match local_today() {
        Ok(d) => d,
        Err(e) => {
            message((*app).window, "Date error", &e, false);
            return;
        }
    };
    let p = previous.clone().unwrap_or(SavedPurchase {
        id: 0,
        name: String::new(),
        necessity: [0; 6],
        want: [0; 6],
        delay_consequence: 0,
        adequate_alternative: false,
        added: now.clone(),
        needed_in: None,
        lead_days: 0,
        price_cents: None,
        product_url: None,
        owned_item: None,
        owned_impact: None,
        reference_unit_cents: None,
        candidate_unit_cents: None,
        comparison_unit: None,
        price_comparison: None,
    });
    let (d, area) = dialog(
        (*app).window,
        if editing.is_some() {
            "Edit purchase"
        } else {
            "Add purchase"
        },
        "Apply",
    );
    size_editor((*app).window, d);
    let scroll = gtk_scrolled_window_new(null_mut(), null_mut());
    gtk_scrolled_window_set_policy(scroll, 1, 1);
    gtk_box_pack_start(area, scroll, 1, 1, 2);
    let g = grid();
    gtk_container_add(scroll, g);
    let name = entry(&p.name);
    gtk_entry_set_max_length(name, 120);
    let price = entry(&p.price_cents.map(money).unwrap_or_default());
    let url = entry(p.product_url.as_deref().unwrap_or_default());
    gtk_entry_set_max_length(url, 2048);
    let needs: [Widget; 6] =
        std::array::from_fn(|i| rating_choice(&rating_labels::NEED[i], p.necessity[i]));
    let wants: [Widget; 6] =
        std::array::from_fn(|i| rating_choice(&rating_labels::WANT[i], p.want[i]));
    // Preserve the original deadline when editing a record whose age has advanced.
    let age = p
        .added
        .parse::<Date>()
        .and_then(|a| now.parse::<Date>().map(|b| a.days_until(b)))
        .unwrap_or(0);
    let days = entry(
        &p.needed_in
            .map(|n| n.saturating_sub(age).to_string())
            .unwrap_or_default(),
    );
    let lead = entry(&p.lead_days.to_string());
    let delay = choice(&DELAY, p.delay_consequence);
    let alternative = gtk_check_button_new_with_label(cs("Adequate alternative exists").as_ptr());
    gtk_toggle_button_set_active(alternative, p.adequate_alternative as i32);
    section(g, 0, "ITEM");
    field(g, 1, "Item", name);
    field(g, 2, "Cost USD (blank if unknown)", price);
    field(g, 3, "Product URL (optional)", url);
    section(g, 4, "TIMING");
    field(g, 5, "Days until needed (blank = none)", days);
    field(g, 6, "Lead days", lead);
    section(g, 7, "EVIDENCE");
    field(g, 8, "Delay consequence", delay);
    field(g, 9, "Alternative", alternative);
    section(
        g,
        10,
        "NECESSITY — residual disruption; highest rating counts",
    );
    for (i, &widget) in needs.iter().enumerate() {
        field(g, 11 + i as i32, ranking::NECESSITY_CATEGORIES[i], widget);
    }
    section(
        g,
        17,
        "WANT — discretionary satisfaction; highest rating counts",
    );
    for (i, &widget) in wants.iter().enumerate() {
        field(g, 18 + i as i32, ranking::WANT_CATEGORIES[i], widget);
    }
    section(
        g,
        24,
        "OPTIONAL COMPARISON EVIDENCE — does not change score",
    );
    let impact = gtk_combo_box_text_new();
    for label in ["Not recorded", "Helps", "Neutral", "Hinders"] {
        gtk_combo_box_text_append_text(impact, cs(label).as_ptr());
    }
    let impact_index = p
        .owned_impact
        .and_then(|v| OwnedImpact::ALL.iter().position(|&i| i == v))
        .map_or(0, |i| i + 1);
    gtk_combo_box_set_active(impact, impact_index as i32);
    let price_rating = gtk_combo_box_text_new();
    gtk_combo_box_text_append_text(price_rating, cs("Not rated").as_ptr());
    for label in rating_labels::PRICE {
        gtk_combo_box_text_append_text(price_rating, cs(label).as_ptr());
    }
    gtk_combo_box_set_active(price_rating, p.price_comparison.unwrap_or(0) as i32);
    field(g, 25, "Impact on owned items", impact);
    field(g, 26, "Price vs similar products", price_rating);
    gtk_widget_show_all(d);
    gtk_widget_grab_focus(name);
    loop {
        if gtk_dialog_run(d) != OK {
            break;
        }
        let result = (|| -> Result<SavedPurchase, String> {
            let name = text(name).trim().to_string();
            if name.is_empty() || name.chars().count() > 120 || name.chars().any(char::is_control) {
                return Err("Enter an item name of 1–120 characters.".into());
            }
            let price_cents = optional_money(&text(price))?;
            let owned_impact = match gtk_combo_box_get_active(impact) {
                0 => None,
                n @ 1..=3 => Some(OwnedImpact::ALL[(n - 1) as usize]),
                _ => return Err("Choose an owned-item effect.".into()),
            };
            let price_comparison = match gtk_combo_box_get_active(price_rating) {
                0 => None,
                n @ 1..=5 => Some(n as u8),
                _ => return Err("Choose a price comparison rating.".into()),
            };
            let url_text = text(url);
            let product_url = if url_text.is_empty() {
                None
            } else {
                product_url::validate(&url_text)?;
                Some(url_text)
            };
            let day_text = text(days);
            let original_days = p
                .needed_in
                .map(|n| n.saturating_sub(age).to_string())
                .unwrap_or_default();
            let needed_in = if editing.is_some() && day_text.trim() == original_days {
                p.needed_in
            } else if day_text.trim().is_empty() {
                None
            } else {
                let remaining: u32 = day_text
                    .trim()
                    .parse()
                    .map_err(|_| "Days must be a nonnegative whole number.")?;
                Some(
                    remaining
                        .checked_add(age)
                        .ok_or("Deadline is too distant.")?,
                )
            };
            let lead_days = text(lead)
                .trim()
                .parse::<u32>()
                .map_err(|_| "Lead days must be a nonnegative whole number.")?;
            let read_choices = |widgets: [Widget; 6]| -> Result<[u8; 6], String> {
                let mut values = [0; 6];
                for (slot, widget) in values.iter_mut().zip(widgets) {
                    let value = gtk_combo_box_get_active(widget);
                    if !(0..=5).contains(&value) {
                        return Err("Choose all category ratings.".into());
                    }
                    *slot = value as u8;
                }
                Ok(values)
            };
            let necessity = read_choices(needs)?;
            let want = read_choices(wants)?;
            let delay_consequence = gtk_combo_box_get_active(delay);
            if !(0..=5).contains(&delay_consequence) {
                return Err("Choose a delay consequence.".into());
            }
            let adequate_alternative = gtk_toggle_button_get_active(alternative) != 0;
            let id = match editing {
                Some(id) => id,
                None => (*app)
                    .state
                    .purchases
                    .iter()
                    .map(|p| p.id)
                    .max()
                    .unwrap_or(0)
                    .checked_add(1)
                    .ok_or("No more item IDs available.")?,
            };
            if editing.is_none() && (*app).state.purchases.len() >= 10_000 {
                return Err("Register limit reached.".into());
            }
            Ok(SavedPurchase {
                id,
                name,
                necessity,
                want,
                delay_consequence: delay_consequence as u8,
                adequate_alternative,
                added: if editing.is_some() {
                    p.added.clone()
                } else {
                    now.clone()
                },
                needed_in,
                lead_days,
                price_cents,
                product_url,
                owned_item: if owned_impact.is_some() {
                    p.owned_item.clone()
                } else {
                    None
                },
                owned_impact,
                reference_unit_cents: p.reference_unit_cents,
                candidate_unit_cents: p.candidate_unit_cents,
                comparison_unit: p.comparison_unit.clone(),
                price_comparison,
            })
        })();
        match result {
            Ok(purchase) => {
                if let Some(id) = editing {
                    if let Some(slot) = (*app).state.purchases.iter_mut().find(|p| p.id == id) {
                        *slot = purchase;
                    }
                } else {
                    (*app).state.purchases.push(purchase);
                }
                (*app).dirty = true;
                applied = true;
                (*app).refresh();
                break;
            }
            Err(e) => {
                message(d, "Check entries", &e, false);
            }
        }
    }
    gtk_widget_destroy(d);
    if applied {
        save(app);
    }
}

unsafe fn settings(app: *mut App) {
    let mut applied = false;
    let state = (*app).state.clone();
    let (d, area) = dialog((*app).window, "Settings", "Apply");
    gtk_window_set_default_size(d, 580, 340);
    let notebook = gtk_notebook_new();
    gtk_box_pack_start(area, notebook, 1, 1, 2);

    let appearance_page = grid();
    gtk_container_set_border_width(appearance_page, 12);
    let style_names: Vec<_> = UiStyle::ALL.iter().map(|v| v.label()).collect();
    let style_index = UiStyle::ALL
        .iter()
        .position(|v| *v == state.appearance.style)
        .unwrap_or(0);
    let ui_style = choice(&style_names, style_index as u8);
    let mut scheme_picker = SchemePicker {
        combo: gtk_combo_box_text_new(),
        style: state.appearance.style,
    };
    scheme_picker.show(state.appearance.style, state.appearance.scheme);
    // The dialog is destroyed before the picker goes out of scope.
    let scheme_picker = std::ptr::addr_of_mut!(scheme_picker);
    field(appearance_page, 0, "Interface style", ui_style);
    field(appearance_page, 1, "Color scheme", (*scheme_picker).combo);
    g_signal_connect_data(
        ui_style,
        cs("changed").as_ptr(),
        style_changed as *const c_void,
        scheme_picker.cast(),
        None,
        0,
    );
    gtk_grid_attach(
        appearance_page,
        styled_label(
            "Styles change the layout. Art Deco styles have their own color schemes.",
            "ppa-hint",
        ),
        0,
        2,
        2,
        1,
    );
    let desktop_button = gtk_button_new_with_label(cs("Install desktop icon").as_ptr());
    gtk_grid_attach(appearance_page, desktop_button, 0, 3, 2, 1);
    gtk_grid_attach(
        appearance_page,
        styled_label(
            "Adds this application to your user menu so Linux taskbars can find its icon.",
            "ppa-hint",
        ),
        0,
        4,
        2,
        1,
    );
    g_signal_connect_data(
        desktop_button,
        cs("clicked").as_ptr(),
        install_desktop_clicked as *const c_void,
        d,
        None,
        0,
    );
    gtk_notebook_append_page(notebook, appearance_page, label("Appearance"));

    let scoring_page = grid();
    gtk_container_set_border_width(scoring_page, 12);
    let n = entry(&state.weights[0].to_string());
    let u = entry(&state.weights[1].to_string());
    let w = entry(&state.weights[2].to_string());
    field(scoring_page, 0, "Necessity weight", n);
    field(scoring_page, 1, "Urgency weight", u);
    field(scoring_page, 2, "Want weight", w);
    gtk_grid_attach(
        scoring_page,
        styled_label(
            "Weights are nonnegative whole numbers. At least one must be positive.",
            "ppa-hint",
        ),
        0,
        3,
        2,
        1,
    );
    gtk_notebook_append_page(notebook, scoring_page, label("Scoring"));

    let general_page = grid();
    gtk_container_set_border_width(general_page, 12);
    let budget = entry(&state.budget_cents.map(money).unwrap_or_default());
    let follow = gtk_check_button_new_with_label(cs("Use today's local date").as_ptr());
    gtk_toggle_button_set_active(follow, state.follow_today as i32);
    let date = entry(&state.as_of);
    let path = entry(&(*app).path.to_string_lossy());
    gtk_editable_set_editable(path, 0);
    field(general_page, 0, "Budget USD (blank = no budget)", budget);
    field(general_page, 1, "Date mode", follow);
    field(general_page, 2, "Reference date YYYY-MM-DD", date);
    field(general_page, 3, "Local data file", path);
    gtk_notebook_append_page(notebook, general_page, label("Budget & date"));

    gtk_box_pack_start(
        area,
        styled_label("Applied settings are saved automatically.", "ppa-hint"),
        0,
        0,
        5,
    );
    gtk_widget_show_all(d);
    loop {
        if gtk_dialog_run(d) != OK {
            break;
        }
        let result = (|| -> Result<_, String> {
            let budget = optional_money(&text(budget))?;
            let parse = |v| {
                text(v)
                    .trim()
                    .parse::<u32>()
                    .map_err(|_| "Weights must be nonnegative whole numbers.".to_string())
            };
            let weights = [parse(n)?, parse(u)?, parse(w)?];
            Weights::new(weights[0], weights[1], weights[2])?;
            let follow = gtk_toggle_button_get_active(follow) != 0;
            let date = if follow {
                local_today()?
            } else {
                text(date).trim().to_string()
            };
            date.parse::<Date>()?;
            let style = UiStyle::ALL
                .get(gtk_combo_box_get_active(ui_style) as usize)
                .copied()
                .ok_or("Choose an interface style.")?;
            let scheme = (*scheme_picker)
                .selected()
                .ok_or("Choose a color scheme.")?;
            Ok((budget, weights, follow, date, Appearance { style, scheme }))
        })();
        match result {
            Ok((budget, weights, follow, date, appearance)) => {
                if let Err(e) = (*app).apply_appearance(appearance) {
                    message(d, "Appearance failed", &e, false);
                    continue;
                }
                let state = &mut (*app).state;
                let changed = state.budget_cents != budget
                    || state.weights != weights
                    || state.follow_today != follow
                    || state.as_of != date
                    || state.appearance != appearance;
                state.budget_cents = budget;
                state.weights = weights;
                state.follow_today = follow;
                state.as_of = date;
                state.appearance = appearance;
                (*app).dirty |= changed;
                applied = changed;
                (*app).refresh();
                break;
            }
            Err(e) => {
                message(d, "Check settings", &e, false);
            }
        }
    }
    gtk_widget_destroy(d);
    if applied {
        save(app);
    }
}

unsafe fn save(app: *mut App) -> bool {
    let path = &(*app).path;
    let result = (|| -> Result<u64, String> {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Cannot create {}: {e}", parent.display()))?;
        }
        storage::save(path, &(*app).state)
    })();
    match result {
        Ok(revision) => {
            (*app).state.revision = revision;
            (*app).dirty = false;
            (*app).refresh();
            true
        }
        Err(e) => {
            message((*app).window, "Save failed", &e, false);
            false
        }
    }
}

unsafe extern "C" fn sort_clicked(column: Widget, data: Ptr) {
    let app = data.cast::<App>();
    let index = (g_object_get_data(column, cs("ppa-column").as_ptr()) as usize).wrapping_sub(1);
    if index >= STRING_COLS {
        return;
    }
    let previous = (*app).sort.iter().position(|&(i, _)| i == index);
    let descending = match previous {
        Some(0) => !(*app).sort[0].1,
        Some(pos) => (*app).sort[pos].1,
        None => false,
    };
    if let Some(pos) = previous {
        (*app).sort.remove(pos);
    }
    (*app).sort.insert(0, (index, descending));
    // Fixed widths reserve room for the direction and priority of each sort key.
    for (i, title) in TITLES.iter().enumerate() {
        let col = gtk_tree_view_get_column((*app).view, i as i32);
        let title = (*app).sort.iter().position(|&(c, _)| c == i).map_or_else(
            || (*title).to_string(),
            |pos| {
                format!(
                    "{title} {}{}",
                    if (*app).sort[pos].1 { "↓" } else { "↑" },
                    pos + 1
                )
            },
        );
        gtk_tree_view_column_set_title(col, cs(&title).as_ptr());
    }
    (*app).refresh();
}

// Resolve existing symlinks even when the final file does not exist yet.
fn resolve_export_path(path: &std::path::Path, depth: usize) -> std::io::Result<PathBuf> {
    use std::path::Component;
    if depth > 40 {
        return Err(std::io::Error::other("Too many symbolic links"));
    }
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut resolved = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::RootDir | Component::Prefix(_) => resolved.push(component.as_os_str()),
            Component::CurDir => (),
            Component::ParentDir => {
                resolved.pop();
            }
            Component::Normal(name) => {
                let next = resolved.join(name);
                match std::fs::symlink_metadata(&next) {
                    Ok(meta) if meta.file_type().is_symlink() => {
                        let link = std::fs::read_link(&next)?;
                        let target = if link.is_absolute() {
                            link
                        } else {
                            resolved.join(link)
                        };
                        resolved = resolve_export_path(&target, depth + 1)?;
                    }
                    Ok(_) => resolved = next,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => resolved = next,
                    Err(e) => return Err(e),
                }
            }
        }
    }
    Ok(resolved)
}

// Write beside the destination and rename only after a complete write. This avoids
// truncating an existing file through a link or leaving a partial CSV on failure.
fn write_export(
    path: &std::path::Path,
    snapshot: &std::path::Path,
    bytes: &[u8],
) -> std::io::Result<()> {
    use std::io::{Error, ErrorKind, Write};
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    if resolve_export_path(path, 0)? == resolve_export_path(snapshot, 0)? {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "Choose a file other than the application data file.",
        ));
    }
    if let (Ok(target), Ok(data)) = (std::fs::metadata(path), std::fs::metadata(snapshot)) {
        if target.dev() == data.dev() && target.ino() == data.ino() {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "The selected file is linked to the application data file.",
            ));
        }
    }
    if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "Choose a regular file instead of a symbolic link.",
        ));
    }
    let parent = path
        .parent()
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "Missing destination directory."))?;
    for _ in 0..100 {
        let temp = parent.join(format!(
            ".ppa-export-{}-{}.tmp",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let mut file = match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temp)
        {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let result = (|| {
            file.write_all(bytes)?;
            file.sync_all()?;
            std::fs::rename(&temp, path)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&temp);
        }
        return result;
    }
    Err(Error::new(
        ErrorKind::AlreadyExists,
        "Cannot create a temporary export file.",
    ))
}

unsafe extern "C" fn export_clicked(_: Widget, data: Ptr) {
    let app = data.cast::<App>();
    let chooser = gtk_file_chooser_native_new(
        cs("Export register as CSV").as_ptr(),
        (*app).window,
        1,
        cs("Save").as_ptr(),
        cs("Cancel").as_ptr(),
    );
    if chooser.is_null() {
        message(
            (*app).window,
            "Export failed",
            "Cannot open the file chooser.",
            false,
        );
        return;
    }
    gtk_file_chooser_set_local_only(chooser, 1);
    gtk_file_chooser_set_do_overwrite_confirmation(chooser, 1);
    gtk_file_chooser_set_current_name(chooser, cs("purchase-register.csv").as_ptr());
    let response = gtk_native_dialog_run(chooser);
    let path = if response == -3 {
        let raw = gtk_file_chooser_get_filename(chooser);
        if raw.is_null() {
            None
        } else {
            use std::os::unix::ffi::OsStrExt;
            let path = PathBuf::from(std::ffi::OsStr::from_bytes(CStr::from_ptr(raw).to_bytes()));
            g_free(raw.cast());
            Some(path)
        }
    } else {
        None
    };
    gtk_native_dialog_destroy(chooser);
    g_object_unref(chooser);
    if response != -3 {
        return;
    }
    let Some(path) = path else {
        message(
            (*app).window,
            "Export failed",
            "No local file was selected.",
            false,
        );
        return;
    };
    let csv = match storage::export_csv(&(*app).state) {
        Ok(csv) => csv,
        Err(error) => {
            message((*app).window, "Export failed", &error, false);
            return;
        }
    };
    if let Err(error) = write_export(&path, &(*app).path, csv.as_bytes()) {
        message(
            (*app).window,
            "Export failed",
            &format!("Cannot write {}: {error}", path.display()),
            false,
        );
    }
}

unsafe extern "C" fn import_clicked(_: Widget, data: Ptr) {
    use std::io::Read;
    let app = data.cast::<App>();
    let chooser = gtk_file_chooser_native_new(
        cs("Restore CSV backup").as_ptr(),
        (*app).window,
        0,
        cs("Open").as_ptr(),
        cs("Cancel").as_ptr(),
    );
    if chooser.is_null() {
        message(
            (*app).window,
            "Restore failed",
            "Cannot open the file chooser.",
            false,
        );
        return;
    }
    gtk_file_chooser_set_local_only(chooser, 1);
    let response = gtk_native_dialog_run(chooser);
    let path = if response == -3 {
        let raw = gtk_file_chooser_get_filename(chooser);
        if raw.is_null() {
            None
        } else {
            use std::os::unix::ffi::OsStrExt;
            let path = PathBuf::from(std::ffi::OsStr::from_bytes(CStr::from_ptr(raw).to_bytes()));
            g_free(raw.cast());
            Some(path)
        }
    } else {
        None
    };
    gtk_native_dialog_destroy(chooser);
    g_object_unref(chooser);
    let Some(path) = path else {
        return;
    };
    let result = (|| -> Result<SavedState, String> {
        let file = std::fs::File::open(&path)
            .map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
        let mut csv = String::new();
        file.take(48 * 1024 * 1024 + 1)
            .read_to_string(&mut csv)
            .map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
        storage::import_csv(&csv)
    })();
    let mut state = match result {
        Ok(state) => state,
        Err(error) => {
            message((*app).window, "Restore failed", &error, false);
            return;
        }
    };
    if !message((*app).window, "Restore CSV",
        "Replace the current register and settings with this backup? The restored data will be saved automatically.", true) {
        return;
    }
    if let Err(error) = (*app).apply_appearance(state.appearance) {
        message((*app).window, "Restore failed", &error, false);
        return;
    }
    // The destination revision belongs to the local register, not the backup.
    state.revision = (*app).state.revision;
    (*app).state = state;
    (*app).dirty = true;
    (*app).refresh();
    save(app);
}

unsafe extern "C" fn add_clicked(_: Widget, data: Ptr) {
    edit_purchase(data.cast(), None);
}
unsafe extern "C" fn edit_clicked(_: Widget, data: Ptr) {
    let app = data.cast::<App>();
    match (*app).selected() {
        Some(id) => edit_purchase(app, Some(id)),
        None => {
            message((*app).window, "Edit purchase", "Select a row first.", false);
        }
    }
}
unsafe extern "C" fn remove_clicked(_: Widget, data: Ptr) {
    let app = data.cast::<App>();
    if let Some(id) = (*app).selected() {
        if message(
            (*app).window,
            "Remove purchase",
            "Remove the selected item?",
            true,
        ) {
            (*app).state.purchases.retain(|p| p.id != id);
            (*app).dirty = true;
            (*app).refresh();
            save(app);
        }
    } else {
        message(
            (*app).window,
            "Remove purchase",
            "Select a row first.",
            false,
        );
    }
}
unsafe extern "C" fn open_link_clicked(_: Widget, data: Ptr) {
    let app = data.cast::<App>();
    let Some(id) = (*app).selected() else {
        message((*app).window, "Open link", "Select a row first.", false);
        return;
    };
    let Some(url) = (*app)
        .state
        .purchases
        .iter()
        .find(|p| p.id == id)
        .and_then(|p| p.product_url.as_deref())
    else {
        message(
            (*app).window,
            "Open link",
            "No product URL is set for this item.",
            false,
        );
        return;
    };
    if let Err(error) = product_url::validate(url) {
        message((*app).window, "Open link", &error, false);
        return;
    }
    let mut error = null_mut();
    if g_app_info_launch_default_for_uri(cs(url).as_ptr(), null_mut(), &mut error) == 0 {
        let detail = if error.is_null() {
            "No desktop browser could open the link.".into()
        } else {
            let detail = CStr::from_ptr((*(error as *const GError)).message)
                .to_string_lossy()
                .into_owned();
            g_error_free(error);
            detail
        };
        message((*app).window, "Open link failed", &detail, false);
    }
}
unsafe extern "C" fn settings_clicked(_: Widget, data: Ptr) {
    settings(data.cast());
}
unsafe extern "C" fn install_desktop_clicked(_: Widget, dialog: Ptr) {
    match integration::install() {
        Ok(()) => {
            message(
                dialog,
                "Desktop icon installed",
                "Launch Purchase Priority from your application menu. Your desktop may need a moment to refresh.",
                false,
            );
        }
        Err(error) => {
            message(dialog, "Desktop icon installation failed", &error, false);
        }
    }
}
unsafe extern "C" fn save_clicked(_: Widget, data: Ptr) {
    save(data.cast());
}
unsafe extern "C" fn reload_clicked(_: Widget, data: Ptr) {
    let app = data.cast::<App>();
    if (*app).dirty
        && !message(
            (*app).window,
            "Reload register",
            "Discard unsaved changes and reload?",
            true,
        )
    {
        return;
    }
    match storage::load(&(*app).path) {
        Ok(state) => {
            if let Err(e) = (*app).apply_appearance(state.appearance) {
                message((*app).window, "Appearance failed", &e, false);
                return;
            }
            (*app).state = state;
            (*app).dirty = false;
            (*app).refresh();
        }
        Err(e) => {
            message((*app).window, "Reload failed", &e, false);
        }
    }
}
unsafe extern "C" fn on_delete(_: Widget, _: Ptr, data: Ptr) -> i32 {
    let app = data.cast::<App>();
    if !(*app).dirty {
        return 0;
    }
    let d = gtk_dialog_new();
    gtk_window_set_title(d, cs("Unsaved changes").as_ptr());
    gtk_window_set_transient_for(d, (*app).window);
    gtk_window_set_modal(d, 1);
    let area = gtk_dialog_get_content_area(d);
    gtk_container_set_border_width(area, 14);
    gtk_box_pack_start(area, label("Save changes before closing?"), 0, 0, 4);
    gtk_dialog_add_button(d, cs("Cancel").as_ptr(), 0);
    gtk_dialog_add_button(d, cs("Discard").as_ptr(), 2);
    gtk_dialog_add_button(d, cs("Save").as_ptr(), 1);
    gtk_widget_show_all(d);
    let response = gtk_dialog_run(d);
    gtk_widget_destroy(d);
    match response {
        1 if save(app) => 0,
        2 => 0,
        _ => 1,
    }
}
unsafe extern "C" fn on_destroy(_: Widget, _: Ptr) {
    gtk_main_quit();
}

unsafe extern "C" fn details_clicked(_: Widget, data: Ptr) {
    let app = data.cast::<App>();
    let Some(id) = (*app).selected() else {
        message((*app).window, "Score details", "Select a row first.", false);
        return;
    };
    let result = (|| -> Result<String, String> {
        let state = &(*app).state;
        let date = state.as_of.parse::<Date>()?;
        let [n, u, w] = state.weights;
        let purchases = state
            .purchases
            .iter()
            .map(domain)
            .collect::<Result<Vec<_>, _>>()?;
        let ranked = ranking::rank(&purchases, Weights::new(n, u, w)?, date)?;
        let r = ranked
            .iter()
            .find(|r| r.purchase.id == id)
            .ok_or("Item not found")?;
        let b = r.breakdown;
        let action = r
            .days_until_action
            .map(|d| format!("{d} days"))
            .unwrap_or_else(|| "No deadline".into());
        let budget_decision = if let Some(budget) = state.budget_cents {
            let candidates: Vec<_> = ranked
                .iter()
                .map(|r| BudgetCandidate {
                    id: r.purchase.id,
                    cost_cents: r.purchase.timing.price.map(Price::cents),
                    recommendation: r.recommendation,
                })
                .collect();
            let plan = budget::select(budget, &candidates)?;
            Some(
                plan.lines
                    .iter()
                    .find(|l| l.id == id)
                    .ok_or("Item not found")?
                    .decision,
            )
        } else {
            None
        };
        let recommendation = budget_decision.map_or(r.recommendation, |decision| {
            budget::constrain_recommendation(r.recommendation, decision)
        });
        let status = budget_decision.map_or_else(|| "No budget set".into(), decision_text);
        let explanation = if recommendation != r.recommendation {
            "Budget allocation overrides the initial recommendation."
        } else {
            r.recommendation.reason()
        };
        let evidence = state
            .purchases
            .iter()
            .find(|p| p.id == id)
            .ok_or("Item not found")?;
        let necessity = category_details(ranking::NECESSITY_CATEGORIES, evidence.necessity);
        let want = category_details(ranking::WANT_CATEGORIES, evidence.want);
        let owned = evidence
            .owned_impact
            .map_or("Not recorded", OwnedImpact::label);
        let unit_comparison = evidence
            .price_comparison
            .and_then(|r| rating_labels::PRICE.get((r - 1) as usize))
            .copied()
            .unwrap_or("Not rated");
        let needed = evidence
            .needed_in
            .map(|d| format!("{d} days from entry"))
            .unwrap_or_else(|| "No deadline".into());
        Ok(format!(
            "{}\n\nNECESSITY (highest category = {})\n{}\n\nWANT (highest category = {})\n{}\n* Highest nonzero category; ties share the maximum.\n\nSCORE\nNecessity  {} × {} = {}\nUrgency     {} × {} = {}\nWant         {} × {} = {}\nTotal score  {}\n\nTIMING\nNeeded: {}\nAge: {} days\nLead: {} days\nTime until action: {}\n\nDelay consequence  {}/5\nAdequate alternative  {}\nRecommendation  {}
{}
Budget allocation  {}

COMPARISON EVIDENCE (no score effect)
Impact on owned items: {}
Price vs similar products: {}",
            r.purchase.name, b.necessity.rating, necessity, b.want.rating, want,
            b.necessity.rating, b.necessity.weight, b.necessity.value,
            b.urgency.rating, b.urgency.weight, b.urgency.value,
            b.want.rating, b.want.weight, b.want.value, r.score, needed,
            r.age_days, evidence.lead_days, action, evidence.delay_consequence,
            if evidence.adequate_alternative { "Yes" } else { "No" },
            recommendation.label(), explanation, status, owned, unit_comparison
        ))
    })();
    match result {
        Ok(body) => {
            detail_message((*app).window, &body);
        }
        Err(e) => {
            message((*app).window, "Score details", &e, false);
        }
    }
}

pub fn run() -> Result<(), String> {
    unsafe {
        g_set_prgname(integration::APP_ID_C.as_ptr().cast());
        if gtk_init_check(null_mut(), null_mut()) == 0 {
            return Err(
                "Cannot open a graphical display. Run from a Linux desktop session.".into(),
            );
        }
        let path = data_path()?;
        if path.as_os_str().is_empty() {
            return Err("Data file path is empty.".into());
        }
        let state = match std::fs::symlink_metadata(&path) {
            Ok(_) => storage::load(&path)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => initial()?,
            Err(e) => return Err(format!("Cannot inspect {}: {e}", path.display())),
        };
        let theme_provider = install_theme(state.appearance)?;
        let (window, application) = integration::create_window();
        icon::set_window_icon(window);
        gtk_window_set_title(window, cs("Purchase Priority Register").as_ptr());
        gtk_window_set_default_size(window, 1060, 540);
        gtk_window_set_position(window, 1);
        let layout = gtk_box_new(1, 6);
        gtk_container_set_border_width(layout, 10);
        gtk_container_add(window, layout);
        let toolbar = gtk_box_new(0, 6);
        let accelerators = gtk_accel_group_new();
        gtk_window_add_accel_group(window, accelerators);
        let empty_hint = styled_label(
            "No purchases yet. Press Ctrl+N or choose Add to enter your first item.",
            "ppa-section",
        );
        gtk_widget_set_no_show_all(empty_hint, 1);

        let scroll = gtk_scrolled_window_new(null_mut(), null_mut());
        gtk_scrolled_window_set_policy(scroll, 1, 1);

        let string_type = g_type_from_name(cs("gchararray").as_ptr());
        if string_type == 0 {
            return Err("GTK string type unavailable".into());
        }
        let mut types = [string_type; STRING_COLS];
        let store = gtk_list_store_newv(STRING_COLS as i32, types.as_mut_ptr());
        let view = gtk_tree_view_new_with_model(store);
        gtk_tree_view_set_grid_lines(view, 3);
        gtk_tree_view_set_search_column(view, 1);
        for (i, title) in TITLES.iter().enumerate() {
            let col = gtk_tree_view_column_new();
            let cell = gtk_cell_renderer_text_new();
            gtk_tree_view_column_set_title(col, cs(title).as_ptr());
            gtk_tree_view_column_set_clickable(col, 1);
            gtk_tree_view_column_set_sizing(col, 2); // GTK_TREE_VIEW_COLUMN_FIXED
            gtk_tree_view_column_set_min_width(col, COLUMN_WIDTHS[i]);
            gtk_tree_view_column_set_fixed_width(col, COLUMN_WIDTHS[i]);
            gtk_tree_view_column_set_resizable(col, 1);
            g_object_set_data(col, cs("ppa-column").as_ptr(), (i + 1) as Ptr);
            gtk_tree_view_column_pack_start(col, cell, 1);
            if matches!(i, 0 | 6 | 7 | 8 | 9) {
                gtk_tree_view_column_set_alignment(col, 1.0);
                g_object_set(
                    cell,
                    cs("xalign").as_ptr(),
                    1.0_f64,
                    null_mut::<std::ffi::c_char>(),
                );
            }
            gtk_tree_view_column_add_attribute(col, cell, cs("text").as_ptr(), i as i32);
            gtk_tree_view_append_column(view, col);
        }
        gtk_container_add(scroll, view);
        // The tree view owns a reference to the model.
        g_object_unref(store);
        let summary = styled_label("", "ppa-hint");
        let chrome = Chrome::new(
            layout,
            toolbar,
            scroll,
            empty_hint,
            summary,
            state.appearance.style,
        );
        let app = Box::into_raw(Box::new(App {
            state,
            path,
            window,
            store,
            view,
            summary,
            empty_hint,
            chrome,
            theme_provider,
            dirty: false,
            sort: Vec::new(),
            visible_rows: Vec::new(),
        }));
        for i in 0..STRING_COLS {
            let column = gtk_tree_view_get_column(view, i as i32);
            g_signal_connect_data(
                column,
                cs("clicked").as_ptr(),
                sort_clicked as *const c_void,
                app.cast(),
                None,
                0,
            );
        }
        for (index, group) in ACTION_GROUPS.iter().enumerate() {
            if index > 0 {
                gtk_box_pack_start(toolbar, gtk_separator_new(1), 0, 0, 3);
            }
            let buttons = gtk_box_new(0, 2);
            gtk_box_pack_start(toolbar, buttons, 0, 0, 0);
            for &action in *group {
                button(buttons, action, accelerators, app.cast());
            }
        }
        g_object_unref(accelerators);
        g_signal_connect_data(
            window,
            cs("delete-event").as_ptr(),
            on_delete as *const c_void,
            app.cast(),
            None,
            0,
        );
        g_signal_connect_data(
            window,
            cs("destroy").as_ptr(),
            on_destroy as *const c_void,
            app.cast(),
            None,
            0,
        );
        (*app).refresh();
        gtk_widget_show_all(window);
        (*app).chrome.apply((*app).state.appearance.style);
        gtk_widget_grab_focus(view);
        gtk_main();
        if !application.is_null() {
            g_object_unref(application);
        }
        remove_theme((*app).theme_provider);
        drop(Box::from_raw(app));
        Ok(())
    }
}

#[cfg(test)]
#[allow(dead_code)]
pub(crate) fn verify_gtk_ui() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    unsafe extern "C" fn count_click(_: Widget, data: Ptr) {
        (*(data as *const AtomicUsize)).fetch_add(1, Ordering::SeqCst);
    }

    unsafe {
        assert_ne!(
            gtk_init_check(null_mut(), null_mut()),
            0,
            "X11 display required"
        );
        let original = Appearance::default();
        let mut provider = install_theme(original).unwrap();
        let window = gtk_window_new(0);
        let container = gtk_box_new(1, 2);
        gtk_container_add(window, container);
        let toolbar = gtk_box_new(0, 6);
        let chrome_register = gtk_box_new(1, 0);
        let chrome_empty = label("");
        let chrome_summary = label("");
        let mut chrome = Chrome::new(
            container,
            toolbar,
            chrome_register,
            chrome_empty,
            chrome_summary,
            original.style,
        );
        let group = gtk_accel_group_new();
        gtk_window_add_accel_group(window, group);
        let counts = [
            AtomicUsize::new(0),
            AtomicUsize::new(0),
            AtomicUsize::new(0),
        ];
        let actions = [Action::Add, Action::Edit, Action::Save];
        for (action, count) in actions.into_iter().zip(&counts) {
            let widget = gtk_button_new_with_label(cs(action.label()).as_ptr());
            gtk_box_pack_start(toolbar, widget, 0, 0, 0);
            bind_shortcut(widget, action, group);
            g_signal_connect_data(
                widget,
                cs("clicked").as_ptr(),
                count_click as *const c_void,
                (count as *const AtomicUsize).cast_mut().cast(),
                None,
                0,
            );
        }
        gtk_widget_show_all(window);
        // Exercise every embedded stylesheet and layout, then restore the
        // original choice. GTK is initialized and used on this main thread.
        for style in UiStyle::ALL {
            for scheme in ColorScheme::ALL {
                let next = install_theme(Appearance { style, scheme }).unwrap();
                remove_theme(provider);
                provider = next;
                chrome.apply(style);
                chrome.update(3, Some(1234), "2026-12-19");
                assert_eq!(
                    chrome.metrics.is_some(),
                    matches!(style, UiStyle::Modern | UiStyle::ArtDecoMedallions)
                );
                assert_eq!(chrome.style, style);
                assert_ne!(gtk_widget_get_visible(chrome.shell), 0);
            }
        }
        let restored = install_theme(original).unwrap();
        remove_theme(provider);
        provider = restored;
        chrome.apply(original.style);
        assert_eq!(chrome.style, original.style);
        assert!(chrome.metrics.is_none());
        for (index, action) in actions.into_iter().enumerate() {
            let (key, _) = action.shortcut().unwrap();
            assert_ne!(gtk_accel_groups_activate(window, key, CONTROL_MASK), 0);
            assert_eq!(counts[index].load(Ordering::SeqCst), 1);
        }
        assert_eq!(gtk_accel_groups_activate(window, b'n' as u32, 0), 0);
        // Destroy the widgets while the callback data is still alive.
        gtk_widget_destroy(window);
        g_object_unref(group);
        remove_theme(provider);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn shortcut_hints_match_unique_actions() {
        let shortcuts: Vec<_> = super::ACTION_GROUPS
            .iter()
            .flat_map(|group| group.iter())
            .filter_map(|action| action.shortcut().map(|(key, hint)| (*action, key, hint)))
            .collect();
        assert_eq!(
            shortcuts,
            vec![
                (super::Action::Add, b'n' as u32, "Ctrl+N"),
                (super::Action::Edit, b'e' as u32, "Ctrl+E"),
                (super::Action::Save, b's' as u32, "Ctrl+S"),
            ]
        );
    }
}
