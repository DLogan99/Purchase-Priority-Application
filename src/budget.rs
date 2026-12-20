use crate::ranking::Recommendation;
use std::collections::HashSet;

/// A purchase in ranking order. Missing prices cannot be allocated a budget.
#[derive(Clone, Copy, Debug)]
pub struct BudgetCandidate {
    pub id: u32,
    pub cost_cents: Option<u64>,
    pub recommendation: Recommendation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BudgetDecision {
    Selected {
        cost_cents: u64,
    },
    DeferredInsufficientFunds {
        cost_cents: u64,
        shortfall_cents: u64,
    },
    DeferredMissingPrice,
    DeferredPriority,
    DeferredReview,
    Skipped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BudgetLine {
    pub id: u32,
    pub balance_before_cents: u64,
    pub decision: BudgetDecision,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BudgetPlan {
    pub lines: Vec<BudgetLine>,
    pub remaining_cents: u64,
}

/// Apply affordability to a recommendation without changing its underlying score.
pub fn constrain_recommendation(base: Recommendation, decision: BudgetDecision) -> Recommendation {
    match (base, decision) {
        (Recommendation::Avoid, _) => Recommendation::Avoid,
        (Recommendation::Review, _) | (_, BudgetDecision::DeferredReview) => Recommendation::Review,
        (_, BudgetDecision::Skipped) => Recommendation::Avoid,
        (
            _,
            BudgetDecision::DeferredMissingPrice
            | BudgetDecision::DeferredPriority
            | BudgetDecision::DeferredInsufficientFunds { .. },
        ) => Recommendation::Wait,
        (_, BudgetDecision::Selected { .. }) => base,
    }
}

/// Allocate only to Buy now candidates in ranking order, continuing past items that do not fit.
/// This greedy selection does not guarantee the highest-value combination.
pub fn select(budget_cents: u64, ranked: &[BudgetCandidate]) -> Result<BudgetPlan, String> {
    let mut seen = HashSet::new();
    let mut remaining = budget_cents;
    let mut lines = Vec::with_capacity(ranked.len());
    for candidate in ranked {
        if !seen.insert(candidate.id) {
            return Err(format!("duplicate purchase ID {}", candidate.id));
        }
        let balance_before_cents = remaining;
        let decision = match candidate.recommendation {
            Recommendation::Review => BudgetDecision::DeferredReview,
            Recommendation::Avoid => BudgetDecision::Skipped,
            Recommendation::Wait => BudgetDecision::DeferredPriority,
            Recommendation::BuyNow => match candidate.cost_cents {
                None => BudgetDecision::DeferredMissingPrice,
                Some(cost) if cost <= remaining => {
                    remaining -= cost;
                    BudgetDecision::Selected { cost_cents: cost }
                }
                Some(cost) => BudgetDecision::DeferredInsufficientFunds {
                    cost_cents: cost,
                    shortfall_cents: cost - remaining,
                },
            },
        };
        lines.push(BudgetLine {
            id: candidate.id,
            balance_before_cents,
            decision,
        });
    }
    Ok(BudgetPlan {
        lines,
        remaining_cents: remaining,
    })
}
