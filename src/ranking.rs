use crate::timing::{Date, DateAdjustment, PurchaseTiming};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug)]
pub struct Ratings {
    necessity: u8,
    urgency: u8,
    want: u8,
}

impl Ratings {
    pub fn new(necessity: u8, urgency: u8, want: u8) -> Result<Self, String> {
        if [necessity, urgency, want].iter().any(|&value| value > 5) {
            return Err("ratings must be between 0 and 5".into());
        }
        Ok(Self {
            necessity,
            urgency,
            want,
        })
    }

    pub fn values(self) -> (u8, u8, u8) {
        (self.necessity, self.urgency, self.want)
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

    fn explain(self, ratings: Ratings) -> ScoreBreakdown {
        ScoreBreakdown {
            necessity: Contribution::new(ratings.necessity, self.necessity),
            urgency: Contribution::new(ratings.urgency, self.urgency),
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
    pub timing: Option<PurchaseTiming>,
}

/// One rating's contribution to the weighted score.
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
    pub date_adjustment: Option<DateAdjustment>,
}

/// Higher scores rank first. Equal scores are ordered by ascending unique ID.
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
        let breakdown = weights.explain(purchase.ratings);
        let date_adjustment = purchase
            .timing
            .map(|timing| timing.adjustment(as_of, weights.max_score()));
        let penalty = date_adjustment.map_or(0, |adjustment| adjustment.penalty);
        ranked.push(RankedPurchase {
            purchase,
            score: breakdown.total().saturating_sub(penalty),
            breakdown,
            date_adjustment,
        });
    }
    ranked.sort_by(|left, right| {
        right
            .score
            .cmp(&left.score)
            .then_with(|| left.purchase.id.cmp(&right.purchase.id))
    });
    Ok(ranked)
}
