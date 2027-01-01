//! Versioned local snapshots. Loading validates the entire snapshot before returning it.

use crate::{
    comparison::OwnedImpact,
    preferences::{Appearance, UiStyle},
};

mod csv;
pub use csv::{export as export_csv, import as import_csv};
use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const HEADER: &str = "PPA\t8";
const V7_HEADER: &str = "PPA\t7";
const V6_HEADER: &str = "PPA\t6";
const V5_HEADER: &str = "PPA\t5";
const V4_HEADER: &str = "PPA\t4";
const V3_HEADER: &str = "PPA\t3";
const V2_HEADER: &str = "PPA\t2";
const V1_HEADER: &str = "PPA\t1";
const MAX_BYTES: u64 = 16 * 1024 * 1024;
const MAX_PURCHASES: usize = 10_000;
/// What loading says about a register in a format newer than this version knows.
pub const NEWER_VERSION: &str =
    "This register was saved by a newer version of Purchase Priority. Update the app to open it.";
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedState {
    pub revision: u64,
    pub weights: [u32; 3],
    pub budget_cents: Option<u64>,
    pub as_of: String,
    pub follow_today: bool,
    pub appearance: Appearance,
    pub purchases: Vec<SavedPurchase>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedPurchase {
    pub id: u32,
    pub name: String,
    pub necessity: [u8; 6],
    pub want: [u8; 6],
    pub delay_consequence: u8,
    pub adequate_alternative: bool,
    pub added: String,
    pub needed_in: Option<u32>,
    pub lead_days: u32,
    pub price_cents: Option<u64>,
    pub product_url: Option<String>,
    pub owned_item: Option<String>,
    pub owned_impact: Option<OwnedImpact>,
    pub reference_unit_cents: Option<u64>,
    pub candidate_unit_cents: Option<u64>,
    pub comparison_unit: Option<String>,
    pub price_comparison: Option<u8>,
}

fn valid_date(date: &str) -> bool {
    let bytes = date.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
    {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        date[..4].parse::<u32>(),
        date[5..7].parse::<u32>(),
        date[8..].parse::<u32>(),
    ) else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    year > 0 && day > 0 && day <= days
}

// Version 1 snapshots did not store a reference date. Use today's UTC date
// when reading one, and write the date explicitly on the next save.
fn today_utc() -> Result<String, String> {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "system date precedes the Unix epoch")?;
    let mut days = elapsed.as_secs() / 86_400;
    let mut year = 1970_u32;
    loop {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let year_days = if leap { 366 } else { 365 };
        if days < year_days {
            let months = [
                31,
                if leap { 29 } else { 28 },
                31,
                30,
                31,
                30,
                31,
                31,
                30,
                31,
                30,
                31,
            ];
            for (index, month_days) in months.into_iter().enumerate() {
                if days < month_days {
                    return Ok(format!("{year:04}-{:02}-{:02}", index + 1, days + 1));
                }
                days -= month_days;
            }
            return Err("system date is out of range".into());
        }
        days -= year_days;
        year += 1;
        if year > 9999 {
            return Err("system date is out of range".into());
        }
    }
}

fn validate(state: &SavedState) -> Result<(), String> {
    if !valid_date(&state.as_of) {
        return Err("invalid reference date".into());
    }
    if state.weights == [0; 3] {
        return Err("at least one weight must be positive".into());
    }
    if state.purchases.len() > MAX_PURCHASES {
        return Err("too many purchases".into());
    }
    let mut ids = HashSet::new();
    for purchase in &state.purchases {
        if !ids.insert(purchase.id) {
            return Err(format!("duplicate purchase ID {}", purchase.id));
        }
        if purchase.name.trim().is_empty()
            || purchase.name.chars().count() > 120
            || purchase.name.chars().any(char::is_control)
        {
            return Err(format!("invalid name for purchase {}", purchase.id));
        }
        if purchase
            .necessity
            .iter()
            .chain(purchase.want.iter())
            .chain(std::iter::once(&purchase.delay_consequence))
            .any(|&rating| rating > 5)
        {
            return Err(format!("invalid rating for purchase {}", purchase.id));
        }
        if let Some(url) = &purchase.product_url {
            crate::product_url::validate(url)
                .map_err(|e| format!("Purchase {}: {e}", purchase.id))?;
        }
        for value in [&purchase.owned_item, &purchase.comparison_unit]
            .into_iter()
            .flatten()
        {
            if value.trim().is_empty()
                || value.chars().count() > 120
                || value.chars().any(char::is_control)
            {
                return Err(format!(
                    "Invalid comparison description for purchase {}",
                    purchase.id
                ));
            }
        }
        if purchase
            .price_comparison
            .is_some_and(|r| !(1..=5).contains(&r))
        {
            return Err(format!(
                "Invalid price comparison rating for purchase {}",
                purchase.id
            ));
        }
        if purchase.owned_item.is_some() && purchase.owned_impact.is_none() {
            return Err(format!(
                "Owned item and impact must be supplied together for purchase {}",
                purchase.id
            ));
        }
        if (purchase.reference_unit_cents.is_some() || purchase.candidate_unit_cents.is_some())
            && purchase.comparison_unit.is_none()
        {
            return Err(format!(
                "Comparison unit is required for purchase {}",
                purchase.id
            ));
        }
        if !valid_date(&purchase.added) {
            return Err(format!("invalid added date for purchase {}", purchase.id));
        }
    }
    Ok(())
}

fn encode_name(name: &str) -> String {
    let mut result = String::new();
    for byte in name.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b' ' | b'-' | b'_' | b'.' => {
                result.push(byte as char)
            }
            _ => result.push_str(&format!("%{byte:02X}")),
        }
    }
    result
}

fn show_optional_text(value: Option<&str>) -> String {
    match value {
        None => "-".into(),
        Some("-") => "%2D".into(),
        Some(value) => encode_name(value),
    }
}

fn decode_name(name: &str) -> Result<String, String> {
    let mut result = Vec::new();
    let mut bytes = name.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let hi = bytes.next().and_then(|b| (b as char).to_digit(16));
            let lo = bytes.next().and_then(|b| (b as char).to_digit(16));
            match (hi, lo) {
                (Some(hi), Some(lo)) => result.push((hi * 16 + lo) as u8),
                _ => return Err("invalid name encoding".into()),
            }
        } else if byte.is_ascii_alphanumeric() || b" -_.".contains(&byte) {
            result.push(byte);
        } else {
            return Err("invalid name encoding".into());
        }
    }
    String::from_utf8(result).map_err(|_| "invalid UTF-8 in name".into())
}

fn number<T: std::str::FromStr>(value: &str) -> Result<T, String> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid number".into());
    }
    value.parse().map_err(|_| "number out of range".into())
}

fn optional<T: std::str::FromStr>(value: &str) -> Result<Option<T>, String> {
    if value == "-" {
        Ok(None)
    } else {
        number(value).map(Some)
    }
}

fn show_optional<T: ToString>(value: Option<T>) -> String {
    value.map_or_else(|| "-".into(), |value| value.to_string())
}

fn show_categories(values: [u8; 6]) -> String {
    values.map(|v| v.to_string()).join(",")
}

fn read_categories(value: &str, version: u8) -> Result<[u8; 6], String> {
    if version < 4 {
        return Ok([0, 0, 0, 0, 0, number(value)?]);
    }
    let parts: Vec<_> = value.split(',').collect();
    if parts.len() != 6 {
        return Err("invalid category count".into());
    }
    let mut values = [0; 6];
    for (slot, part) in values.iter_mut().zip(parts) {
        *slot = number(part)?;
    }
    Ok(values)
}

fn serialize(state: &SavedState) -> Result<String, String> {
    validate(state)?;
    let mut text = format!(
        "{HEADER}\nweights\t{}\t{}\t{}\nbudget\t{}\nas_of\t{}\nrevision\t{}\nfollow_today\t{}\nappearance\t{}\t{}\n",
        state.weights[0],
        state.weights[1],
        state.weights[2],
        show_optional(state.budget_cents),
        state.as_of,
        state.revision,
        state.follow_today,
        state.appearance.style.as_str(),
        state.appearance.scheme.as_str()
    );
    for p in &state.purchases {
        text.push_str(&format!(
            "purchase\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            p.id,
            encode_name(&p.name),
            show_categories(p.necessity),
            show_categories(p.want),
            p.delay_consequence,
            p.adequate_alternative,
            p.added,
            show_optional(p.needed_in),
            p.lead_days,
            show_optional(p.price_cents),
            p.product_url
                .as_deref()
                .map_or_else(|| "-".into(), encode_name),
            show_optional_text(p.owned_item.as_deref()),
            match p.owned_impact {
                None => "-",
                Some(OwnedImpact::Helps) => "helps",
                Some(OwnedImpact::Neutral) => "neutral",
                Some(OwnedImpact::Hinders) => "hinders",
            },
            show_optional(p.reference_unit_cents),
            show_optional(p.candidate_unit_cents),
            show_optional_text(p.comparison_unit.as_deref()),
            show_optional(p.price_comparison)
        ));
        if text.len() as u64 > MAX_BYTES {
            return Err("snapshot exceeds the 16 MiB size limit".into());
        }
    }
    Ok(text)
}

fn deserialize(text: &str) -> Result<SavedState, String> {
    let mut lines = text.lines();
    let version = match lines.next() {
        Some(HEADER) => 8,
        Some(V7_HEADER) => 7,
        Some(V6_HEADER) => 6,
        Some(V5_HEADER) => 5,
        Some(V4_HEADER) => 4,
        Some(V3_HEADER) => 3,
        Some(V2_HEADER) => 2,
        Some(V1_HEADER) => 1,
        _ => return Err("unsupported snapshot format or version".into()),
    };
    let weights: Vec<_> = lines.next().ok_or("missing weights")?.split('\t').collect();
    if weights.len() != 4 || weights[0] != "weights" {
        return Err("invalid weights row".into());
    }
    let weights = [
        number(weights[1])?,
        number(weights[2])?,
        number(weights[3])?,
    ];
    let budget: Vec<_> = lines.next().ok_or("missing budget")?.split('\t').collect();
    if budget.len() != 2 || budget[0] != "budget" {
        return Err("invalid budget row".into());
    }
    let budget_cents = optional(budget[1])?;
    let as_of = if version == 1 {
        today_utc()?
    } else {
        let row: Vec<_> = lines
            .next()
            .ok_or("missing reference date")?
            .split('\t')
            .collect();
        if row.len() != 2 || row[0] != "as_of" {
            return Err("invalid reference date row".into());
        }
        row[1].to_string()
    };
    let (revision, follow_today) = if version < 3 {
        (0, false)
    } else {
        let revision: Vec<_> = lines
            .next()
            .ok_or("missing revision")?
            .split('\t')
            .collect();
        if revision.len() != 2 || revision[0] != "revision" {
            return Err("invalid revision row".into());
        }
        let revision = number(revision[1])?;
        let follow: Vec<_> = lines
            .next()
            .ok_or("missing date mode")?
            .split('\t')
            .collect();
        if follow.len() != 2 || follow[0] != "follow_today" {
            return Err("invalid date mode row".into());
        }
        let follow = match follow[1] {
            "true" => true,
            "false" => false,
            _ => return Err("invalid date mode".into()),
        };
        (revision, follow)
    };
    let appearance = if version >= 5 {
        let row: Vec<_> = lines
            .next()
            .ok_or("missing appearance")?
            .split('\t')
            .collect();
        if row.len() != 3 || row[0] != "appearance" {
            return Err("invalid appearance row".into());
        }
        let style: UiStyle = row[1].parse()?;
        Appearance {
            style,
            // A scheme from the other style family falls back to the default.
            scheme: style.scheme_or_default(row[2].parse()?),
        }
    } else {
        Appearance::default()
    };
    let mut purchases = Vec::new();
    for (index, line) in lines.enumerate() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len()
            != (if version >= 8 {
                18
            } else if version >= 7 {
                17
            } else if version >= 6 {
                12
            } else {
                11
            })
            || fields[0] != "purchase"
        {
            return Err(format!("invalid purchase row {}", index + 1));
        }
        let adequate_alternative = match fields[6] {
            "true" => true,
            "false" => false,
            _ => return Err("invalid alternative flag".into()),
        };
        purchases.push(SavedPurchase {
            id: number(fields[1])?,
            name: decode_name(fields[2])?,
            necessity: read_categories(fields[3], version)?,
            want: read_categories(fields[4], version)?,
            delay_consequence: number(fields[5])?,
            adequate_alternative,
            added: fields[7].into(),
            needed_in: optional(fields[8])?,
            lead_days: number(fields[9])?,
            price_cents: optional(fields[10])?,
            product_url: if version >= 6 && fields[11] != "-" {
                Some(decode_name(fields[11])?)
            } else {
                None
            },
            owned_item: if version >= 7 && fields[12] != "-" {
                Some(decode_name(fields[12])?)
            } else {
                None
            },
            owned_impact: if version < 7 {
                None
            } else {
                match fields[13] {
                    "-" => None,
                    "helps" => Some(OwnedImpact::Helps),
                    "neutral" => Some(OwnedImpact::Neutral),
                    "hinders" => Some(OwnedImpact::Hinders),
                    _ => return Err("invalid owned item impact".into()),
                }
            },
            reference_unit_cents: if version >= 7 {
                optional(fields[14])?
            } else {
                None
            },
            candidate_unit_cents: if version >= 7 {
                optional(fields[15])?
            } else {
                None
            },
            price_comparison: if version >= 8 {
                optional(fields[17])?
            } else {
                None
            },
            comparison_unit: if version >= 7 && fields[16] != "-" {
                Some(decode_name(fields[16])?)
            } else {
                None
            },
        });
        if purchases.len() > MAX_PURCHASES {
            return Err("too many purchases".into());
        }
    }
    let state = SavedState {
        revision,
        weights,
        budget_cents,
        as_of,
        follow_today,
        appearance,
        purchases,
    };
    validate(&state)?;
    Ok(state)
}

/// Whether the first line names a format after the current one. Anything else unknown is damage.
fn is_newer(header: &str) -> bool {
    let version = |line: &str| {
        line.strip_prefix("PPA\t")
            .filter(|n| n.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|n| n.parse::<u32>().ok())
    };
    version(header) > version(HEADER)
}

/// Load and validate a snapshot. Invalid files are left untouched.
pub fn load(path: &Path) -> Result<SavedState, String> {
    let file = File::open(path).map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("snapshot exceeds the 16 MiB size limit".into());
    }
    let text = String::from_utf8(bytes).map_err(|_| "snapshot is not valid UTF-8")?;
    if text.lines().next().is_some_and(is_newer) {
        return Err(NEWER_VERSION.into());
    }
    deserialize(&text).map_err(|e| format!("invalid snapshot {}: {e}", path.display()))
}

fn temporary_file(path: &Path) -> Result<(PathBuf, File), String> {
    let filename = path.file_name().ok_or("snapshot path must name a file")?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    for _ in 0..100 {
        let mut name = OsString::from(".");
        name.push(filename);
        name.push(format!(
            ".{}.{}.tmp",
            std::process::id(),
            TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let temp = parent.join(name);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&temp) {
            Ok(file) => return Ok((temp, file)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("cannot create snapshot temporary file: {e}")),
        }
    }
    Err("cannot allocate snapshot temporary file".into())
}

/// Remove temporary files that cut-off saves left beside this register. Only for the holder of the
/// save lock: every version takes it before making one. The age limit is a second guard, for a
/// lock file that was removed by hand or judged stale from another computer. Failures are ignored.
fn remove_old_temporary_files(path: &Path) {
    const OLD: Duration = Duration::from_secs(24 * 60 * 60);
    let Some(filename) = path.file_name().and_then(|name| name.to_str()) else {
        return;
    };
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let Ok(entries) = fs::read_dir(parent) else {
        return;
    };
    let prefix = format!(".{filename}.");
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    for entry in entries.flatten() {
        // The names `temporary_file` makes: process ID and sequence number.
        let ours = entry.file_name().to_str().is_some_and(|name| {
            name.strip_prefix(&prefix)
                .and_then(|rest| rest.strip_suffix(".tmp"))
                .and_then(|rest| rest.split_once('.'))
                .is_some_and(|(id, number)| digits(id) && digits(number))
        });
        // This does not follow links.
        let old = ours
            && entry.metadata().is_ok_and(|file| {
                file.is_file()
                    && file
                        .modified()
                        .is_ok_and(|time| time.elapsed().is_ok_and(|age| age > OLD))
            });
        if old {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Marks a lock file whose owner also held the system lock, which ends with its process.
const LOCK_MARKER: &str = "system-lock";

/// Dropping this removes the file, and only then releases the system lock.
struct SnapshotLock {
    path: PathBuf,
    system: Option<File>,
}

impl Drop for SnapshotLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
        // Closing the folder is not enough while a program that is just starting shares it.
        if let Some(system) = &self.system {
            let _ = system.unlock();
        }
    }
}

/// Whether the process that wrote this lock file is gone. Anything unclear counts as running.
fn is_stale(lock: &str) -> bool {
    let Some(lock) = lock.strip_suffix('\n') else {
        return false;
    };
    if lock.ends_with(LOCK_MARKER) {
        // We hold the system lock now, so the process that held it then does not.
        return true;
    }
    // Version 0.1.0-beta.3 and older write only their process ID.
    lock.parse::<u32>().is_ok_and(|id| id != 0)
        && Path::new("/proc/self").exists()
        && matches!(Path::new("/proc").join(lock).try_exists(), Ok(false))
}

fn read_lock(path: &Path) -> Option<String> {
    // Never follow a link, or wait for a pipe.
    if !fs::symlink_metadata(path).ok()?.is_file() {
        return None;
    }
    let mut text = String::new();
    let file = File::open(path).ok()?;
    file.take(64).read_to_string(&mut text).ok()?;
    Some(text)
}

/// Remove the lock file of a save that was cut short. Only for the holder of the system lock.
fn remove_stale_lock(path: &Path) {
    if let Some(lock) = read_lock(path).filter(|lock| is_stale(lock)) {
        // An older version may have finished and another started since the first look.
        if read_lock(path) == Some(lock) {
            let _ = fs::remove_file(path);
        }
    }
}

/// Keep every other process from saving. Versions up to 0.1.0-beta.3 only know the lock file, which
/// stays behind after a crash. The system lock on the folder does not, so it tells when the file is
/// stale.
fn lock_snapshot(path: &Path) -> Result<SnapshotLock, String> {
    let filename = path.file_name().ok_or("snapshot path must name a file")?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut name = OsString::from(".");
    name.push(filename);
    name.push(".lock");
    let lock_path = parent.join(name);
    let system = match File::open(parent).map(|folder| (folder.try_lock(), folder)) {
        Ok((Ok(()), folder)) => Some(folder),
        Ok((Err(TryLockError::WouldBlock), _)) => {
            return Err("another save is in progress; try again".into());
        }
        // Not every file system has these locks. The lock file still works there.
        _ => None,
    };
    let mut text = std::process::id().to_string();
    if system.is_some() {
        remove_stale_lock(&lock_path);
        text = format!("{text} {LOCK_MARKER}");
    }
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&lock_path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            format!(
                "save in progress or stale lock at {}; if no instance is running, remove the lock and retry",
                lock_path.display()
            )
        } else {
            format!("cannot create lock {}: {e}", lock_path.display())
        }
    })?;
    let guard = SnapshotLock {
        path: lock_path,
        system,
    };
    // Synced, because a power failure could otherwise leave an empty file, which blocks saving.
    file.write_all(format!("{text}\n").as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|e| format!("cannot write save lock: {e}"))?;
    Ok(guard)
}

/// Compare the supplied revision under a cross-process lock, then atomically
/// replace the snapshot. A failed save leaves the previous snapshot intact.
pub fn save(path: &Path, state: &SavedState) -> Result<u64, String> {
    validate(state)?;
    let _lock = lock_snapshot(path)?;
    let current_revision = match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => {
            return Err(format!(
                "snapshot path {} is a symbolic link",
                path.display()
            ));
        }
        Ok(meta) if !meta.is_file() => {
            return Err(format!(
                "snapshot path {} is not a regular file",
                path.display()
            ));
        }
        Ok(_) => load(path)?.revision,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && state.revision == 0 => 0,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err("the local register was deleted; export your items to keep them".into());
        }
        Err(e) => return Err(format!("cannot inspect {}: {e}", path.display())),
    };
    if state.revision != current_revision {
        return Err("the local register changed in another session; reload before saving".into());
    }
    let revision = current_revision
        .checked_add(1)
        .ok_or("snapshot revision overflow")?;
    let mut updated = state.clone();
    updated.revision = revision;
    let text = serialize(&updated)?;
    let (temp, mut file) = temporary_file(path)?;
    let result = (|| -> Result<(), String> {
        file.write_all(text.as_bytes())
            .and_then(|_| file.sync_all())
            .map_err(|e| format!("cannot write snapshot: {e}"))?;
        drop(file);
        fs::rename(&temp, path).map_err(|e| format!("cannot replace {}: {e}", path.display()))
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    } else {
        remove_old_temporary_files(path);
    }
    result.map(|_| revision)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preferences::ColorScheme;

    const PURCHASE: &str = "purchase\t1\tBoots\t5\t2\t4\tfalse\t2026-12-01\t10\t2\t12000\n";

    #[test]
    fn legacy_versions_preserve_scalar_ratings() {
        let fixtures = [
            format!("PPA\t1\nweights\t50\t30\t20\nbudget\t15000\n{PURCHASE}"),
            format!("PPA\t2\nweights\t50\t30\t20\nbudget\t15000\nas_of\t2026-12-12\n{PURCHASE}"),
            format!("PPA\t3\nweights\t50\t30\t20\nbudget\t15000\nas_of\t2026-12-12\nrevision\t7\nfollow_today\tfalse\n{PURCHASE}"),
        ];
        for fixture in fixtures {
            let state = deserialize(&fixture).unwrap();
            let purchase = &state.purchases[0];
            assert_eq!(purchase.necessity, [0, 0, 0, 0, 0, 5]);
            assert_eq!(purchase.want, [0, 0, 0, 0, 0, 2]);
            assert_eq!(purchase.price_cents, Some(12000));
            assert_eq!(deserialize(&serialize(&state).unwrap()).unwrap(), state);
        }
    }

    #[test]
    fn saving_migrates_a_snapshot_and_rejects_stale_writes() {
        let dir = std::env::temp_dir().join(format!(
            "ppa-storage-test-{}-{}",
            std::process::id(),
            TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("state.ppa");
        let fixture = format!("PPA\t3\nweights\t50\t30\t20\nbudget\t15000\nas_of\t2026-12-12\nrevision\t7\nfollow_today\tfalse\n{PURCHASE}");
        fs::write(&path, fixture).unwrap();
        let mut state = load(&path).unwrap();
        let stale = state.clone();
        state.purchases[0].necessity[0] = 3;
        state.revision = save(&path, &state).unwrap();
        assert_eq!(state.revision, 8);
        assert!(fs::read_to_string(&path).unwrap().starts_with(HEADER));
        assert_eq!(load(&path).unwrap(), state);
        assert!(save(&path, &stale).is_err());
        assert_eq!(load(&path).unwrap(), state);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn appearance_round_trips_and_older_snapshots_use_defaults() {
        let fixture = "PPA\t4\nweights\t50\t30\t20\nbudget\t15000\nas_of\t2026-12-12\nrevision\t7\nfollow_today\tfalse\npurchase\t1\tBoots\t0,0,0,0,0,5\t0,0,0,0,0,2\t4\tfalse\t2026-12-01\t10\t2\t12000\n";
        let mut state = deserialize(fixture).unwrap();
        assert_eq!(state.appearance, Appearance::default());
        state.appearance = Appearance {
            style: UiStyle::Minimal,
            scheme: ColorScheme::Ice,
        };
        let encoded = serialize(&state).unwrap();
        assert!(encoded.starts_with(HEADER));
        assert!(encoded.contains("appearance\tminimal\tice\n"));
        assert_eq!(deserialize(&encoded).unwrap(), state);
        assert!(deserialize(
            &encoded.replace("appearance\tminimal\tice", "appearance\tunknown\tice")
        )
        .is_err());
        assert!(deserialize(
            &encoded.replace("appearance\tminimal\tice", "appearance\tminimal\tunknown")
        )
        .is_err());
    }

    #[test]
    fn invalid_category_data_is_rejected() {
        assert!(read_categories("0,1,2", 4).is_err());
        let invalid = "PPA\t4\nweights\t50\t30\t20\nbudget\t-\nas_of\t2026-12-12\nrevision\t0\nfollow_today\tfalse\npurchase\t1\tBoots\t0,0,0,0,0,6\t0,0,0,0,0,0\t0\tfalse\t2026-12-01\t-\t0\t-\n";
        assert!(deserialize(invalid).is_err());
    }
}
