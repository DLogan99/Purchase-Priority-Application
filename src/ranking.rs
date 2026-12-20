use crate::timing::{Date, PurchaseTiming};
use std::collections::HashSet;

/// Necessity measures residual disruption after adequate alternatives are used.
/// Categories share a scale and the maximum prevents overlapping impacts from adding twice.
pub const NECESSITY_CATEGORIES: [&str; 6] = [
    "Basic needs",
    "Health / safety",
    "Essential transport",
    "Work / education",
    "Household / care",
    "Other",
];
pub const WANT_CATEGORIES: [&str; 6] = [
    "Hobby / enjoyment",
    "Convenience",
    "Comfort",
    "Learning",
    "Social",
    "Other",
];

#[derive(Clone, Copy, Debug)]
pub struct Ratings {
    necessity: [u8; 6],
    want: [u8; 6],
}

impl Ratings {
    /// Scalar inputs remain supported for the CLI and older snapshots.
    pub fn new(necessity: u8, want: u8) -> Result<Self, String> {
        Self::from_categories([0, 0, 0, 0, 0, necessity], [0, 0, 0, 0, 0, want])
    }

    pub fn from_categories(necessity: [u8; 6], want: [u8; 6]) -> Result<Self, String> {
        if necessity.iter().chain(want.iter()).any(|&value| value > 5) {
            return Err("ratings must be between 0 and 5".into());
        }
        Ok(Self { necessity, want })
    }

    pub fn necessity_categories(self) -> [u8; 6] {
        self.necessity
    }
    pub fn want_categories(self) -> [u8; 6] {
        self.want
    }
    pub fn necessity(self) -> u8 {
        self.necessity.into_iter().max().unwrap_or(0)
    }
    pub fn want(self) -> u8 {
        self.want.into_iter().max().unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Evidence {
    pub delay_consequence: u8,
    pub adequate_alternative: bool,
}

impl Evidence {
    pub fn new(delay_consequence: u8, adequate_alternative: bool) -> Result<Self, String> {
        if delay_consequence > 5 {
            return Err("delay consequence must be between 0 and 5".into());
        }
        Ok(Self {
            delay_consequence,
            adequate_alternative,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Weights {
    necessity: u32,
    urgency: u32,
    want: u32,
}

impl Weights {
    pub fn new(necessity: u32, urgency: u32, want: u32) -> Result<Self, String> {
        if necessity == 0 && urgency == 0 && want == 0 {
            return Err("at least one weight must be positive".into());
        }
        Ok(Self {
            necessity,
            urgency,
            want,
        })
    }

    fn explain(self, ratings: Ratings, urgency: u8) -> ScoreBreakdown {
        ScoreBreakdown {
            necessity: Contribution::new(ratings.necessity(), self.necessity),
            urgency: Contribution::new(urgency, self.urgency),
            want: Contribution::new(ratings.want(), self.want),
        }
    }
}

impl Default for Weights {
    fn default() -> Self {
        Self {
            necessity: 50,
            urgency: 30,
            want: 20,
        }
    }
}

#[derive(Debug)]
pub struct Purchase {
    pub id: u32,
    pub name: String,
    pub ratings: Ratings,
    pub evidence: Evidence,
    pub timing: PurchaseTiming,
}

#[derive(Clone, Copy, Debug)]
pub struct Contribution {
    pub rating: u8,
    pub weight: u32,
    pub value: u64,
}

impl Contribution {
    fn new(rating: u8, weight: u32) -> Self {
        Self {
            rating,
            weight,
            value: u64::from(rating) * u64::from(weight),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ScoreBreakdown {
    pub necessity: Contribution,
    pub urgency: Contribution,
    pub want: Contribution,
}

impl ScoreBreakdown {
    pub fn total(self) -> u64 {
        self.necessity.value + self.urgency.value + self.want.value
    }
}

/// A provisional recommendation independent of available budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recommendation {
    BuyNow,
    Wait,
    Avoid,
    Review,
}

impl Recommendation {
    pub fn label(self) -> &'static str {
        match self {
            Self::BuyNow => "Buy now",
            Self::Wait => "Wait",
            Self::Avoid => "Avoid",
            Self::Review => "Review",
        }
    }

    pub fn reason(self) -> &'static str {
        match self {
            Self::BuyNow => "Necessity is 4–5, or necessity is at least 2 and urgency is 4–5.",
            Self::Wait => "Some benefit exists, but the buy-now threshold is not met.",
            Self::Avoid => "Necessity, want and delay consequence are all zero.",
            Self::Review => "Delay consequence is positive while necessity and want are zero.",
        }
    }

    fn from_ratings(ratings: Ratings, urgency: u8, evidence: Evidence) -> Self {
        let necessity = ratings.necessity();
        if necessity == 0 && ratings.want() == 0 {
            if evidence.delay_consequence > 0 {
                Self::Review
            } else {
                Self::Avoid
            }
        } else if necessity >= 4 || (necessity >= 2 && urgency >= 4) {
            Self::BuyNow
        } else {
            Self::Wait
        }
    }
}

#[derive(Debug)]
pub struct RankedPurchase<'a> {
    pub purchase: &'a Purchase,
    pub score: u64,
    pub recommendation: Recommendation,
    pub breakdown: ScoreBreakdown,
    pub age_days: u32,
    pub days_until_needed: Option<u32>,
    pub days_until_action: Option<u32>,
    pub skipped: bool,
    pub review: bool,
}

/// Recommend non-skipped purchases first, then score, oldest added date and ID.
pub fn rank(
    purchases: &[Purchase],
    weights: Weights,
    as_of: Date,
) -> Result<Vec<RankedPurchase<'_>>, String> {
    let mut ids = HashSet::new();
    let mut ranked = Vec::with_capacity(purchases.len());
    for purchase in purchases {
        if !ids.insert(purchase.id) {
            return Err(format!("duplicate purchase ID {}", purchase.id));
        }
        let urgency = purchase.timing.urgency(as_of);
        let breakdown = weights.explain(purchase.ratings, urgency);
        let no_need_or_want = purchase.ratings.necessity() == 0 && purchase.ratings.want() == 0;
        let skipped = no_need_or_want && purchase.evidence.delay_consequence == 0;
        let review = no_need_or_want && purchase.evidence.delay_consequence > 0;
        ranked.push(RankedPurchase {
            purchase,
            score: breakdown.total(),
            recommendation: Recommendation::from_ratings(
                purchase.ratings,
                urgency,
                purchase.evidence,
            ),
            breakdown,
            age_days: purchase.timing.age_days(as_of),
            days_until_needed: purchase.timing.days_until_needed(as_of),
            days_until_action: purchase.timing.days_until_action(as_of),
            skipped,
            review,
        });
    }
    ranked.sort_by(|left, right| {
        left.skipped
            .cmp(&right.skipped)
            .then_with(|| right.score.cmp(&left.score))
            .then_with(|| left.purchase.timing.added.cmp(&right.purchase.timing.added))
            .then_with(|| left.purchase.id.cmp(&right.purchase.id))
    });
    Ok(ranked)
}
