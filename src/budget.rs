use std::collections::HashSet;

/// A purchase in ranking order. Missing prices cannot be allocated a budget.
#[derive(Clone, Copy, Debug)]
pub struct BudgetCandidate {
    pub id: u32,
    pub cost_cents: Option<u64>,
    pub skipped: bool,
    pub review: bool,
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

/// Allocate in the supplied ranking order, continuing past items that do not fit.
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
        let decision = if candidate.review {
            BudgetDecision::DeferredReview
        } else if candidate.skipped {
            BudgetDecision::Skipped
        } else {
            match candidate.cost_cents {
                None => BudgetDecision::DeferredMissingPrice,
                Some(cost) if cost <= remaining => {
                    remaining -= cost;
                    BudgetDecision::Selected { cost_cents: cost }
                }
                Some(cost) => BudgetDecision::DeferredInsufficientFunds {
                    cost_cents: cost,
                    shortfall_cents: cost - remaining,
                },
            }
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
