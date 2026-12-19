use purchase_priority::ranking::{rank, Evidence, Purchase, RankedPurchase, Ratings, Weights};
use purchase_priority::timing::{Date, Price, PurchaseTiming};
use std::collections::HashMap;
use std::process::ExitCode;

fn print_ranked(item: &RankedPurchase<'_>) {
    let label = if item.skipped {
        "Skip: no need, want or delay consequence"
    } else if item.review {
        "Review: consequence conflicts with zero need and want"
    } else {
        "Recommended"
    };
    if item.skipped {
        println!("  {} ({label})", item.purchase.name);
    } else {
        println!("  {} ({label}, score {})", item.purchase.name, item.score);
    }
    for (name, contribution) in [
        ("necessity", item.breakdown.necessity),
        ("urgency", item.breakdown.urgency),
        ("want", item.breakdown.want),
    ] {
        println!(
            "    {name}: {} × {} = {}",
            contribution.rating, contribution.weight, contribution.value
        );
    }
    println!(
        "    needed in: {} | delay consequence: {} | adequate alternative: {}",
        item.days_until_needed
            .map_or("no deadline".into(), |d| format!("{d} days")),
        item.purchase.evidence.delay_consequence,
        if item.purchase.evidence.adequate_alternative {
            "yes"
        } else {
            "no"
        }
    );
    println!(
        "    age: {} days / {} day horizon, penalty {} (base {}, minimum 0)",
        item.date_adjustment.age_days,
        item.date_adjustment.horizon_days,
        item.date_adjustment.penalty,
        item.breakdown.total()
    );
}

fn parse_purchase(
    args: &mut impl Iterator<Item = String>,
    added: Date,
) -> Result<Purchase, String> {
    let mut next = |field: &str| {
        args.next()
            .ok_or_else(|| format!("--purchase requires {field}"))
    };
    let id = next("ID")?
        .parse::<u32>()
        .map_err(|_| "invalid purchase ID")?;
    let name = next("NAME")?;
    if name.trim().is_empty() {
        return Err("purchase name must not be empty".into());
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
            added,
            price: None,
            needed_in,
        },
    })
}

fn run() -> Result<(), String> {
    let mut purchases = Vec::new();
    let mut weights = Weights::default();
    let mut as_of: Option<Date> = None;
    let mut added = HashMap::<u32, Date>::new();
    let mut prices = HashMap::<u32, Price>::new();
    let today = Date::today_utc()?;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" => {
                println!("Usage: purchase-priority [--weights NECESSITY,URGENCY,WANT] [--as-of YYYY-MM-DD] [--purchase ID NAME NECESSITY WANT DAYS|- CONSEQUENCE yes|no]... [--added ID YYYY-MM-DD]... [--price ID USD]...");
                return Ok(());
            }
            "--as-of" => as_of = Some(args.next().ok_or("--as-of requires YYYY-MM-DD")?.parse()?),
            "--purchase" => purchases.push(parse_purchase(&mut args, today)?),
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
    let as_of = as_of.unwrap_or(today);
    for purchase in &mut purchases {
        purchase.timing.added = added.remove(&purchase.id).unwrap_or(as_of);
        purchase.timing.price = prices.remove(&purchase.id);
    }
    if !added.is_empty() || !prices.is_empty() {
        return Err("added date or price refers to unknown purchase ID".into());
    }
    let ranked = rank(&purchases, weights, as_of)?;
    println!("Ranked purchases:");
    for item in &ranked {
        if !item.skipped {
            print_ranked(item);
        }
    }
    if ranked.iter().any(|item| item.skipped) {
        println!("Skipped purchases:");
        for item in &ranked {
            if item.skipped {
                print_ranked(item);
            }
        }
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
