//! Rules the register session must keep.
#![cfg(target_os = "linux")] // Like `session`.

use purchase_priority::{
    comparison::OwnedImpact,
    preferences::Appearance,
    ranking::Recommendation,
    session::{Column, Row, Session, View},
    storage::{self, SavedPurchase, SavedState},
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// A new folder, removed when the test ends, even if it fails.
struct Folder(PathBuf);

impl Folder {
    fn new(test: &str) -> Self {
        let path = std::env::temp_dir().join(format!("ppa-{test}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn purchase(id: u32, name: &str, necessity: u8, want: u8, price_cents: u64) -> SavedPurchase {
    SavedPurchase {
        id,
        name: name.into(),
        necessity: [necessity, 0, 0, 0, 0, 0],
        want: [want, 0, 0, 0, 0, 0],
        delay_consequence: 0,
        adequate_alternative: false,
        added: "2020-01-01".into(),
        needed_in: None,
        lead_days: 0,
        price_cents: Some(price_cents),
        product_url: None,
        owned_item: None,
        owned_impact: None,
        reference_unit_cents: None,
        candidate_unit_cents: None,
        comparison_unit: None,
        price_comparison: None,
    }
}

/// Save a register with a fixed date, so that today's date does not affect it.
fn write_register(path: &Path, budget_cents: Option<u64>, purchases: Vec<SavedPurchase>) {
    let state = SavedState {
        revision: 0,
        weights: [50, 30, 20],
        budget_cents,
        as_of: "2026-06-01".into(),
        follow_today: false,
        appearance: Appearance::default(),
        purchases,
    };
    storage::save(path, &state).unwrap();
}

#[test]
fn failed_save_keeps_changes_and_newer_data() {
    let folder = Folder::new("failed-save");
    let path = folder.0.join("register.ppa");
    write_register(&path, None, vec![purchase(1, "Boots", 5, 0, 8000)]);
    let mut older = Session::open(path.clone()).unwrap();
    let mut newer = Session::open(path.clone()).unwrap();

    let mut settings = newer.settings();
    settings.budget = "50".into();
    newer.apply_settings(&settings).unwrap();
    newer.save().unwrap();
    let newer_file = fs::read(&path).unwrap();

    older.remove(1);
    let changed = older.state().clone();
    // Trying again must not get past the newer file either.
    for _ in 0..2 {
        assert!(older.save().is_err());
        assert!(older.dirty());
        assert_eq!(older.state(), &changed);
        assert_eq!(fs::read(&path).unwrap(), newer_file);
    }
}

#[test]
fn editing_keeps_deadline_added_date_and_older_evidence() {
    let folder = Folder::new("edit");
    let path = folder.0.join("register.ppa");
    // The deadline has long passed. The last four values are no longer in the form.
    let original = SavedPurchase {
        needed_in: Some(10),
        owned_impact: Some(OwnedImpact::Helps),
        owned_item: Some("Old boots".into()),
        reference_unit_cents: Some(900),
        candidate_unit_cents: Some(700),
        comparison_unit: Some("pair".into()),
        ..purchase(1, "Boots", 5, 0, 8000)
    };
    write_register(&path, None, vec![original.clone()]);
    let mut session = Session::open(path.clone()).unwrap();

    let mut form = session.edit_form(1).unwrap();
    form.name = "Winter boots".into();
    session.apply(&form).unwrap();
    session.save().unwrap();

    let expected = SavedPurchase {
        name: "Winter boots".into(),
        ..original
    };
    assert_eq!(storage::load(&path).unwrap().purchases, [expected]);
}

#[test]
fn sorting_never_changes_budget_allocation() {
    let folder = Folder::new("sort");
    let path = folder.0.join("register.ppa");
    // Spending in any other order than the ranking would change the result.
    write_register(
        &path,
        Some(10_000),
        vec![
            purchase(1, "Mittens", 4, 0, 2000),
            purchase(2, "Boots", 5, 5, 8000),
            purchase(3, "Coat", 5, 0, 5000),
            purchase(4, "Kettle", 2, 0, 100),
        ],
    );
    let mut session = Session::open(path).unwrap();
    let before = session.view().unwrap();
    // Each item's allocation, by ID.
    let allocation = |view: &View| {
        let mut items: Vec<_> = view
            .rows
            .iter()
            .map(|row| (row.id, row.budget_text(), row.recommendation))
            .collect();
        items.sort_by_key(|item| item.0);
        items
    };
    let expected = [
        (1, "SELECT".to_string(), Recommendation::BuyNow),
        (2, "SELECT".to_string(), Recommendation::BuyNow),
        (3, "DEFER $30.00 short".to_string(), Recommendation::Wait),
        (4, "WAIT · PRIORITY".to_string(), Recommendation::Wait),
    ];
    assert_eq!(allocation(&before), expected);
    assert_eq!(before.remaining_cents, Some(0));

    let order = |view: &View| view.rows.iter().map(|row| row.id).collect::<Vec<_>>();
    let mut reordered = false;
    // Twice in a row sorts a column both ways.
    for column in Column::ALL.into_iter().flat_map(|column| [column, column]) {
        session.sort_by(column);
        let after = session.view().unwrap();
        reordered |= order(&after) != order(&before);
        assert_eq!(allocation(&after), expected, "sorted by {column:?}");
        assert_eq!(after.remaining_cents, Some(0), "sorted by {column:?}");
    }
    assert!(reordered);
}

#[test]
fn only_a_lock_left_behind_is_cleared() {
    let folder = Folder::new("lock");
    let path = folder.0.join("register.ppa");
    write_register(&path, None, vec![]);
    let lock = folder.0.join(".register.ppa.lock");
    let mut state = storage::load(&path).unwrap();
    let running = std::process::id();
    // A process that has ended and been waited for.
    let mut child = Command::new("true").spawn().unwrap();
    let dead = child.id();
    child.wait().unwrap();

    // Marked by an owner that held the system lock, or from an older version that is gone.
    for left in [format!("{running} system-lock\n"), format!("{dead}\n")] {
        fs::write(&lock, &left).unwrap();
        state.revision = storage::save(&path, &state).expect(&left);
        assert!(!lock.exists(), "{left:?} stayed");
    }
    // Nothing says that the owner is gone.
    for held in [String::new(), format!("{running}\n")] {
        fs::write(&lock, &held).unwrap();
        assert!(
            storage::save(&path, &state).is_err(),
            "{held:?} was ignored"
        );
        assert_eq!(fs::read_to_string(&lock).unwrap(), held);
    }
    // A running save holds the system lock on the folder.
    let system = fs::File::open(&folder.0).unwrap();
    system.try_lock().unwrap();
    let held = format!("{running} system-lock\n");
    fs::write(&lock, &held).unwrap();
    assert!(storage::save(&path, &state).is_err());
    assert_eq!(fs::read_to_string(&lock).unwrap(), held);
}

#[test]
fn sorting_by_budget_goes_by_amount() {
    let folder = Folder::new("sort-budget");
    let path = folder.0.join("register.ppa");
    // The first takes 80 of the 100, which leaves the others 30, 9 and 100 short.
    write_register(
        &path,
        Some(10_000),
        vec![
            purchase(1, "Boots", 5, 5, 8000),
            purchase(2, "Coat", 5, 0, 5000),
            purchase(3, "Mittens", 5, 0, 2900),
            purchase(4, "Stove", 5, 0, 12_000),
        ],
    );
    let mut session = Session::open(path).unwrap();
    let mut by_budget = || {
        session.sort_by(Column::Budget);
        let rows = session.view().unwrap().rows;
        rows.iter().map(Row::budget_text).collect::<Vec<_>>()
    };
    let mut expected = [
        "DEFER $9.00 short",
        "DEFER $30.00 short",
        "DEFER $100.00 short",
        "SELECT",
    ];
    assert_eq!(by_budget(), expected);
    expected.reverse();
    assert_eq!(by_budget(), expected);
}

#[test]
fn a_failed_save_says_what_to_do() {
    let folder = Folder::new("advice");
    let path = folder.0.join("register.ppa");
    write_register(&path, None, vec![purchase(1, "Boots", 5, 0, 8000)]);
    let mut session = Session::open(path.clone()).unwrap();
    session.remove(1);
    let mut advice = || {
        assert!(session.save().is_err());
        session.save_advice().unwrap()
    };

    let mut other = Session::open(path.clone()).unwrap();
    other.save().unwrap();
    assert!(advice().starts_with("Another program changed the register:"));
    fs::remove_file(&path).unwrap();
    assert!(advice().starts_with("The register was deleted:"));
    fs::write(&path, "not a register").unwrap();
    assert!(advice().starts_with("The register can no longer be read:"));
}
