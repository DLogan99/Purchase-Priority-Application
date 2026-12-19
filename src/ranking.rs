use crate::timing::{Date, DateAdjustment, PurchaseTiming};
use std::collections::HashSet;

/// Necessity and want are entered by the user. Urgency is derived from time until needed.
#[derive(Clone, Copy, Debug)]
pub struct Ratings {
    necessity: u8,
    want: u8,
}

impl Ratings {
    pub fn new(necessity: u8, want: u8) -> Result<Self, String> {
        if [necessity, want].iter().any(|&value| value > 5) {
            return Err("ratings must be between 0 and 5".into());
        }
        Ok(Self { necessity, want })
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

    fn max_score(self) -> u64 {
        5 * (u64::from(self.necessity) + u64::from(self.urgency) + u64::from(self.want))
    }

    fn explain(self, ratings: Ratings, urgency: u8) -> ScoreBreakdown {
        ScoreBreakdown {
            necessity: Contribution::new(ratings.necessity, self.necessity),
            urgency: Contribution::new(urgency, self.urgency),
            want: Contribution::new(ratings.want, self.want),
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

#[derive(Debug)]
pub struct RankedPurchase<'a> {
    pub purchase: &'a Purchase,
    pub score: u64,
    pub breakdown: ScoreBreakdown,
    pub date_adjustment: DateAdjustment,
    pub days_until_needed: Option<u32>,
    pub skipped: bool,
    pub review: bool,
}

/// Recommend non-skipped purchases first, then sort by score and ascending ID.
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
        let date_adjustment = purchase.timing.adjustment(as_of, weights.max_score());
        let no_need_or_want = purchase.ratings.necessity == 0 && purchase.ratings.want == 0;
        let skipped = no_need_or_want && purchase.evidence.delay_consequence == 0;
        let review = no_need_or_want && purchase.evidence.delay_consequence > 0;
        ranked.push(RankedPurchase {
            purchase,
            score: breakdown.total().saturating_sub(date_adjustment.penalty),
            breakdown,
            date_adjustment,
            days_until_needed: purchase.timing.days_until_needed(as_of),
            skipped,
            review,
        });
    }
    ranked.sort_by(|left, right| {
        left.skipped
            .cmp(&right.skipped)
            .then_with(|| right.score.cmp(&left.score))
            .then_with(|| left.purchase.id.cmp(&right.purchase.id))
    });
    Ok(ranked)
}
