//! The open register: the existing storage, ranking and budget code joined together.

use purchase_priority::{
    budget::{self, BudgetCandidate, BudgetDecision},
    local_date,
    preferences::{Appearance, UiStyle},
    ranking::{self, Evidence, Purchase, RankedPurchase, Ratings, Recommendation, Weights},
    storage::{self, SavedPurchase, SavedState},
    timing::{Date, Price, PurchaseTiming},
};
use std::{
    env,
    fs::{self, DirBuilder, OpenOptions},
    io::{ErrorKind, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

const MAX_PURCHASES: usize = 10_000;
const DEMO: &str = include_str!("../demo.ppa");

pub struct Register {
    state: SavedState,
    path: PathBuf,
    /// The last save failed, so the form still holds the only copy of the purchase.
    pub save_failed: bool,
}

/// One ranked purchase after the budget has been applied.
pub struct Line {
    pub id: u32,
    pub name: String,
    pub recommendation: Recommendation,
    pub decision: Option<BudgetDecision>,
    pub reason: &'static str,
    pub price_cents: Option<u64>,
    pub added: String,
    pub days_until_needed: Option<u32>,
    pub days_until_action: Option<u32>,
    /// Necessity, urgency and want.
    pub ratings: [u8; 3],
    pub score: u64,
    /// Score as a share of the highest possible score.
    pub level: f32,
}

pub struct View {
    pub lines: Vec<Line>,
    pub budget_cents: Option<u64>,
    pub remaining_cents: u64,
    pub as_of: String,
}

pub fn money(cents: u64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

/// The register to open: PPA_DATA_FILE, or a preview register that starts as a demo.
pub fn data_file() -> Result<PathBuf, String> {
    if let Some(path) = env::var_os("PPA_DATA_FILE").filter(|p| !p.is_empty()) {
        return Ok(path.into());
    }
    let path = data_folders()
        .next()
        .ok_or("HOME or XDG_DATA_HOME must be set to a full path.")?
        .join("ppa-preview/state.ppa");
    create_demo(&path).map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    Ok(path)
}

/// Possible user data folders, in order of preference.
fn data_folders() -> impl Iterator<Item = PathBuf> {
    let folder = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    [
        folder("XDG_DATA_HOME"),
        folder("HOME").map(|home| home.join(".local/share")),
    ]
    .into_iter()
    .flatten()
}

/// Write the demo register if nothing has the name yet.
fn create_demo(path: &Path) -> std::io::Result<()> {
    if fs::symlink_metadata(path).is_ok() {
        return Ok(());
    }
    refuse_released(path).map_err(std::io::Error::other)?;
    let folder = path.parent().unwrap_or(Path::new("/"));
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let temporary = folder.join(format!(".demo.{}.tmp", std::process::id()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temporary)?;
    let result = file
        .write_all(DEMO.as_bytes())
        .and_then(|()| file.sync_all())
        // Linking never replaces a file, and the name never holds half a register.
        .and_then(|()| fs::hard_link(&temporary, path));
    let _ = fs::remove_file(&temporary);
    match result {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
        other => other,
    }
}

/// Until the switch to Slint, the register of the released app is off limits, under any name.
fn refuse_released(path: &Path) -> Result<(), String> {
    // The file may not exist yet, so its folder also counts.
    let resolve = |path: &Path| {
        path.canonicalize().ok().or_else(|| {
            let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
            let parent = parent.unwrap_or(Path::new(".")).canonicalize().ok()?;
            Some(parent.join(path.file_name()?))
        })
    };
    let identity = |path: &Path| fs::metadata(path).ok().map(|m| (m.dev(), m.ino()));
    for released in data_folders().map(|folder| folder.join("ppa/state.ppa")) {
        if path == released
            || resolve(path).is_some_and(|p| Some(p) == resolve(&released))
            || identity(path).is_some_and(|i| Some(i) == identity(&released))
        {
            return Err(format!(
                "{} is the register of the released application. The preview does not open it. Use a copy.",
                path.display()
            ));
        }
    }
    Ok(())
}

fn domain(p: &SavedPurchase) -> Result<Purchase, String> {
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
}

impl Register {
    pub fn open(path: PathBuf) -> Result<Self, String> {
        refuse_released(&path)?;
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
            Err(e) => return Err(format!("cannot inspect {}: {e}", path.display())),
        };
        Ok(Self {
            state,
            path,
            save_failed: false,
        })
    }

    pub fn reload(&mut self) -> Result<(), String> {
        self.state = Self::open(self.path.clone())?.state;
        Ok(())
    }

    pub fn style(&self) -> UiStyle {
        self.state.appearance.style
    }

    pub fn len(&self) -> usize {
        self.state.purchases.len()
    }

    /// Append and save. The register in memory changes only if the save succeeds.
    pub fn add(&mut self, mut purchase: SavedPurchase) -> Result<u32, String> {
        if self.len() >= MAX_PURCHASES {
            return Err("Register limit reached.".into());
        }
        let highest = self.state.purchases.iter().map(|p| p.id).max().unwrap_or(0);
        let id = highest
            .checked_add(1)
            .ok_or("No more item IDs available.")?;
        purchase.id = id;
        let mut updated = self.state.clone();
        updated.purchases.push(purchase);
        self.save_failed = true;
        refuse_released(&self.path)?;
        updated.revision = storage::save(&self.path, &updated)?;
        self.save_failed = false;
        self.state = updated;
        Ok(id)
    }

    fn as_of(&self) -> Result<String, String> {
        if self.state.follow_today {
            local_date::today()
        } else {
            Ok(self.state.as_of.clone())
        }
    }

    pub fn id_at(&self, rank: usize) -> Option<u32> {
        self.ranked().ok()?.lines.get(rank).map(|line| line.id)
    }

    pub fn ranked(&self) -> Result<View, String> {
        let purchases = self
            .state
            .purchases
            .iter()
            .map(domain)
            .collect::<Result<Vec<_>, _>>()?;
        let as_of = self.as_of()?;
        let ranked = self.rank(&purchases, &as_of)?;
        let candidates: Vec<_> = ranked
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
        let lines = ranked
            .iter()
            .enumerate()
            .map(|(i, r)| self.line(r, plan.as_ref().map(|p| p.lines[i].decision)))
            .collect();
        Ok(View {
            lines,
            budget_cents: self.state.budget_cents,
            remaining_cents: plan.map_or(0, |p| p.remaining_cents),
            as_of,
        })
    }

    /// Score one unsaved item, before any budget.
    pub fn score(
        &self,
        necessity: [u8; 6],
        want: [u8; 6],
        delay_consequence: u8,
        needed_in: Option<u32>,
        lead_days: u32,
    ) -> Result<Line, String> {
        let purchase = [Purchase {
            id: 0,
            name: String::new(),
            ratings: Ratings::from_categories(necessity, want)?,
            evidence: Evidence::new(delay_consequence, false)?,
            timing: PurchaseTiming {
                added: local_date::today()?.parse()?,
                price: None,
                needed_in,
                lead_days,
            },
        }];
        let ranked = self.rank(&purchase, &self.as_of()?)?;
        Ok(self.line(&ranked[0], None))
    }

    fn rank<'a>(
        &self,
        purchases: &'a [Purchase],
        as_of: &str,
    ) -> Result<Vec<RankedPurchase<'a>>, String> {
        let [necessity, urgency, want] = self.state.weights;
        let weights = Weights::new(necessity, urgency, want)?;
        ranking::rank(purchases, weights, as_of.parse::<Date>()?)
    }

    fn line(&self, ranked: &RankedPurchase, decision: Option<BudgetDecision>) -> Line {
        let recommendation = decision.map_or(ranked.recommendation, |d| {
            budget::constrain_recommendation(ranked.recommendation, d)
        });
        let highest = 5 * self
            .state
            .weights
            .iter()
            .copied()
            .map(u64::from)
            .sum::<u64>();
        Line {
            id: ranked.purchase.id,
            name: ranked.purchase.name.clone(),
            recommendation,
            decision,
            reason: if recommendation == ranked.recommendation {
                recommendation.reason()
            } else {
                "The budget overrides the initial recommendation to buy now."
            },
            price_cents: ranked.purchase.timing.price.map(Price::cents),
            added: ranked.purchase.timing.added.to_string(),
            days_until_needed: ranked.days_until_needed,
            days_until_action: ranked.days_until_action,
            ratings: [
                ranked.breakdown.necessity.rating,
                ranked.breakdown.urgency.rating,
                ranked.breakdown.want.rating,
            ],
            score: ranked.score,
            level: (ranked.score as f64 / highest as f64) as f32,
        }
    }
}
