//! Rules CSV backups must keep.
#![cfg(target_os = "linux")] // Like `session`.

use purchase_priority::{
    comparison::OwnedImpact,
    files,
    preferences::{Appearance, ColorScheme, UiStyle},
    session::Session,
    storage::{self, SavedPurchase, SavedState},
};
use std::{fs, path::PathBuf};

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

/// Every setting and input, with text that a spreadsheet or CSV could easily change.
fn full_register() -> SavedState {
    let boots = SavedPurchase {
        id: 7,
        name: "=Boots, \"winter\" 100% été".into(),
        necessity: [1, 2, 3, 4, 5, 0],
        want: [5, 4, 3, 2, 1, 0],
        delay_consequence: 4,
        adequate_alternative: true,
        added: "2020-01-31".into(),
        needed_in: Some(45),
        lead_days: 6,
        price_cents: Some(12_345),
        product_url: Some("https://example.com/boots?size=9&colour=tan".into()),
        owned_item: Some("-".into()),
        owned_impact: Some(OwnedImpact::Hinders),
        reference_unit_cents: Some(900),
        candidate_unit_cents: Some(700),
        comparison_unit: Some("'pair'".into()),
        price_comparison: Some(2),
    };
    let blank = SavedPurchase {
        id: 2,
        name: "'+Kettle".into(),
        needed_in: None,
        price_cents: None,
        product_url: None,
        owned_item: None,
        owned_impact: None,
        reference_unit_cents: None,
        candidate_unit_cents: None,
        comparison_unit: None,
        price_comparison: None,
        ..boots.clone()
    };
    SavedState {
        revision: 0,
        weights: [10, 0, 90],
        budget_cents: Some(65_432),
        as_of: "2026-06-01".into(),
        follow_today: true,
        appearance: Appearance {
            style: UiStyle::Minimal,
            scheme: ColorScheme::Ice,
        },
        purchases: vec![boots, blank],
    }
}

#[test]
fn csv_backup_restores_exactly_and_never_damages_the_register() {
    let folder = Folder::new("csv");
    let register = folder.0.join("register.ppa");
    let backup = folder.0.join("backup.csv");
    let original = full_register();

    files::export_csv(&original, &backup, &register, false).unwrap();
    assert_eq!(files::read_backup(&backup).unwrap(), original);

    // Restore over a register with other contents. Only its revision stays.
    let other = SavedState {
        weights: [50, 30, 20],
        budget_cents: None,
        as_of: "2025-01-01".into(),
        follow_today: false,
        appearance: Appearance::default(),
        purchases: vec![],
        ..original.clone()
    };
    storage::save(&register, &other).unwrap();
    let mut session = Session::open(register.clone()).unwrap();
    session.restore(files::read_backup(&backup).unwrap());
    session.save().unwrap();
    let restored = SavedState {
        revision: 2,
        ..original.clone()
    };
    assert_eq!(storage::load(&register).unwrap(), restored);
    let saved = fs::read(&register).unwrap();

    // A backup cut short, and one whose last row repeats an item.
    let good = fs::read_to_string(&backup).unwrap();
    let last_row = good.lines().last().unwrap();
    let cut_short = good[..good.len() - 20].to_string();
    let repeated = format!("{good}{last_row}\r\n");
    for bad in [cut_short, repeated] {
        let path = folder.0.join("bad.csv");
        fs::write(&path, bad).unwrap();
        assert!(files::read_backup(&path).is_err());
        assert_eq!(fs::read(&register).unwrap(), saved);
    }

    // Not even when the user has agreed to replace the chosen file.
    assert!(files::export_csv(&original, &register, &register, true).is_err());
    assert_eq!(fs::read(&register).unwrap(), saved);

    // The same file, reached through a linked folder.
    let linked = folder.0.join("linked");
    std::os::unix::fs::symlink(&folder.0, &linked).unwrap();
    assert!(files::export_csv(&original, &linked.join("register.ppa"), &register, true).is_err());
    assert_eq!(fs::read(&register).unwrap(), saved);
}
