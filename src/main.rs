use purchase_priority::budget::{
    constrain_recommendation, select, BudgetCandidate, BudgetDecision,
};
use purchase_priority::ranking::{rank, Evidence, Purchase, RankedPurchase, Ratings, Weights};
use purchase_priority::timing::{Date, Price, PurchaseTiming};
use std::collections::HashMap;
use std::process::ExitCode;

fn print_ranked(item: &RankedPurchase<'_>, label: &str) {
    println!("  {} ({label}, score {})", item.purchase.name, item.score);
    for (name, c) in [
        ("necessity", item.breakdown.necessity),
        ("urgency", item.breakdown.urgency),
        ("want", item.breakdown.want),
    ] {
        println!("    {name}: {} × {} = {}", c.rating, c.weight, c.value);
    }
    println!(
        "    needed: {} | action: {} | age: {} days | consequence: {} | alternative: {}",
        days_label(item.days_until_needed),
        days_label(item.days_until_action),
        item.age_days,
        item.purchase.evidence.delay_consequence,
        if item.purchase.evidence.adequate_alternative {
            "yes"
        } else {
            "no"
        }
    );
}

fn days_label(days: Option<u32>) -> String {
    days.map_or("no deadline".into(), |d| format!("{d} days"))
}

fn parse_purchase(args: &mut impl Iterator<Item = String>) -> Result<Purchase, String> {
    let mut next = |field: &str| {
        args.next()
            .ok_or_else(|| format!("--purchase requires {field}"))
    };
    let id = next("ID")?
        .parse::<u32>()
        .map_err(|_| "invalid purchase ID")?;
    let name = next("NAME")?;
    if name.trim().is_empty() || name.chars().count() > 120 || name.chars().any(char::is_control) {
        return Err("purchase name must contain 1–120 printable characters".into());
    }
    let necessity = next("NECESSITY")?
        .parse::<u8>()
        .map_err(|_| "invalid necessity")?;
    let want = next("WANT")?.parse::<u8>().map_err(|_| "invalid want")?;
    let days = next("DAYS|-")?;
    let needed_in = if days == "-" {
        None
    } else {
        Some(
            days.parse::<u32>()
                .map_err(|_| "invalid days until needed")?,
        )
    };
    let consequence = next("CONSEQUENCE")?
        .parse::<u8>()
        .map_err(|_| "invalid consequence")?;
    let alternative = match next("ALTERNATIVE yes|no")?.as_str() {
        "yes" => true,
        "no" => false,
        _ => return Err("alternative must be yes or no".into()),
    };
    Ok(Purchase {
        id,
        name,
        ratings: Ratings::new(necessity, want)?,
        evidence: Evidence::new(consequence, alternative)?,
        timing: PurchaseTiming {
            added: Date::today_utc()?,
            price: None,
            needed_in,
            lead_days: 0,
        },
    })
}

fn run() -> Result<(), String> {
    let mut purchases = Vec::new();
    let mut weights = Weights::default();
    let mut as_of: Option<Date> = None;
    let mut budget: Option<Price> = None;
    let mut added = HashMap::<u32, Date>::new();
    let mut prices = HashMap::<u32, Price>::new();
    let mut leads = HashMap::<u32, u32>::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" => {
                println!("Usage: purchase-priority [--weights N,U,W] [--as-of YYYY-MM-DD] [--budget USD] [--purchase ID NAME NECESSITY WANT DAYS|- CONSEQUENCE yes|no]... [--added ID YYYY-MM-DD]... [--price ID USD]... [--lead ID DAYS]...");
                return Ok(());
            }
            "--as-of" => as_of = Some(args.next().ok_or("--as-of requires YYYY-MM-DD")?.parse()?),
            "--budget" => budget = Some(args.next().ok_or("--budget requires USD")?.parse()?),
            "--purchase" => purchases.push(parse_purchase(&mut args)?),
            "--added" => {
                let id = args
                    .next()
                    .ok_or("--added requires ID")?
                    .parse::<u32>()
                    .map_err(|_| "invalid purchase ID")?;
                let date = args
                    .next()
                    .ok_or("--added requires YYYY-MM-DD")?
                    .parse::<Date>()?;
                if added.insert(id, date).is_some() {
                    return Err("duplicate added date".into());
                }
            }
            "--price" => {
                let id = args
                    .next()
                    .ok_or("--price requires ID")?
                    .parse::<u32>()
                    .map_err(|_| "invalid purchase ID")?;
                let price = args
                    .next()
                    .ok_or("--price requires USD")?
                    .parse::<Price>()?;
                if prices.insert(id, price).is_some() {
                    return Err("duplicate price".into());
                }
            }
            "--lead" => {
                let id = args
                    .next()
                    .ok_or("--lead requires ID")?
                    .parse::<u32>()
                    .map_err(|_| "invalid purchase ID")?;
                let days = args
                    .next()
                    .ok_or("--lead requires days")?
                    .parse::<u32>()
                    .map_err(|_| "invalid lead days")?;
                if leads.insert(id, days).is_some() {
                    return Err("duplicate lead days".into());
                }
            }
            "--weights" => {
                let value = args.next().ok_or("--weights requires three integers")?;
                let parts: Vec<&str> = value.split(',').collect();
                if parts.len() != 3 {
                    return Err("--weights requires three comma-separated integers".into());
                }
                let parse = |s: &str| s.parse::<u32>().map_err(|_| "invalid weight".to_string());
                weights = Weights::new(parse(parts[0])?, parse(parts[1])?, parse(parts[2])?)?;
            }
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    let as_of = match as_of {
        Some(date) => date,
        None => Date::today_utc()?,
    };
    for purchase in &mut purchases {
        purchase.timing.added = added.remove(&purchase.id).unwrap_or(as_of);
        purchase.timing.price = prices.remove(&purchase.id);
        purchase.timing.lead_days = leads.remove(&purchase.id).unwrap_or(0);
    }
    if !added.is_empty() || !prices.is_empty() || !leads.is_empty() {
        return Err("added date, price or lead refers to unknown purchase ID".into());
    }
    let ranked = rank(&purchases, weights, as_of)?;
    let plan = if let Some(budget) = budget {
        let candidates: Vec<_> = ranked
            .iter()
            .map(|item| BudgetCandidate {
                id: item.purchase.id,
                cost_cents: item.purchase.timing.price.map(Price::cents),
                recommendation: item.recommendation,
            })
            .collect();
        Some(select(budget.cents(), &candidates)?)
    } else {
        None
    };
    println!("Ranked purchases:");
    for (index, item) in ranked.iter().enumerate() {
        let recommendation = plan.as_ref().map_or(item.recommendation, |plan| {
            constrain_recommendation(item.recommendation, plan.lines[index].decision)
        });
        print_ranked(item, recommendation.label());
    }
    if let Some(plan) = plan {
        println!("Budget allocation:");
        for (item, line) in ranked.iter().zip(&plan.lines) {
            let reason = match line.decision {
                BudgetDecision::Selected { .. } => "Selected".to_string(),
                BudgetDecision::DeferredInsufficientFunds {
                    shortfall_cents, ..
                } => format!(
                    "Deferred: ${}.{:02} short",
                    shortfall_cents / 100,
                    shortfall_cents % 100
                ),
                BudgetDecision::DeferredMissingPrice => "Deferred: missing price".into(),
                BudgetDecision::DeferredPriority => "Deferred: priority is Wait".into(),
                BudgetDecision::DeferredReview => "Deferred: review required".into(),
                BudgetDecision::Skipped => "Skipped".into(),
            };
            println!("  {} — {reason}", item.purchase.name);
        }
        println!(
            "Remaining: ${}.{:02}",
            plan.remaining_cents / 100,
            plan.remaining_cents % 100
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
