use purchase_priority::ranking::{rank, Purchase, RankedPurchase, Ratings, Weights};
use purchase_priority::timing::{Date, Price, PurchaseTiming};
use std::collections::HashMap;
use std::process::ExitCode;

fn print_ranked(item: &RankedPurchase<'_>) {
    let breakdown = item.breakdown;
    println!("  {} (score {})", item.purchase.name, item.score);
    for (label, contribution) in [
        ("necessity", breakdown.necessity),
        ("urgency", breakdown.urgency),
        ("want", breakdown.want),
    ] {
        println!(
            "    {label}: {} × {} = {}",
            contribution.rating, contribution.weight, contribution.value
        );
    }
    let adjustment = item.date_adjustment;
    println!(
        "    age: {} days / {} day horizon, penalty {} (base {}, minimum 0)",
        adjustment.age_days,
        adjustment.horizon_days,
        adjustment.penalty,
        breakdown.total()
    );
}

fn attach_timings(
    purchases: &mut [Purchase],
    mut added: HashMap<u32, Date>,
    mut prices: HashMap<u32, Price>,
) -> Result<(), String> {
    for purchase in purchases {
        if let Some(date) = added.remove(&purchase.id) {
            purchase.timing.added = date;
        }
        purchase.timing.price = prices.remove(&purchase.id);
    }
    if let Some(id) = added.keys().chain(prices.keys()).min() {
        return Err(format!("timing refers to unknown purchase ID {id}"));
    }
    Ok(())
}

fn parse_purchase(
    args: &mut impl Iterator<Item = String>,
    today: Date,
) -> Result<Purchase, String> {
    let mut next = |field: &str| {
        args.next()
            .ok_or_else(|| format!("--purchase requires {field}"))
    };
    let id = next("ID")?
        .parse::<u32>()
        .map_err(|_| "purchase ID must be a nonnegative integer")?;
    let name = next("NAME")?;
    if name.trim().is_empty() {
        return Err("purchase name must not be empty".into());
    }
    let mut rating = |field: &str| {
        next(field)?
            .parse::<u8>()
            .map_err(|_| format!("{field} must be an integer from 0 to 5"))
    };
    let ratings = Ratings::new(rating("NECESSITY")?, rating("URGENCY")?, rating("WANT")?)?;
    Ok(Purchase {
        id,
        name,
        ratings,
        timing: PurchaseTiming {
            added: today,
            price: None,
        },
    })
}

fn run() -> Result<(), String> {
    let mut purchases = Vec::new();
    let mut weights = Weights::default();
    let mut as_of: Option<Date> = None;
    let today = Date::today_utc()?;
    let mut added = HashMap::new();
    let mut prices = HashMap::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" => {
                println!("Usage: purchase-priority [--weights NECESSITY,URGENCY,WANT] [--as-of YYYY-MM-DD] [--purchase ID NAME NECESSITY URGENCY WANT]... [--added ID YYYY-MM-DD]... [--price ID USD]...");
                return Ok(());
            }
            "--as-of" => {
                as_of = Some(args.next().ok_or("--as-of requires YYYY-MM-DD")?.parse()?);
            }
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
                    return Err(format!("duplicate added date for purchase ID {id}"));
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
                    return Err(format!("duplicate price for purchase ID {id}"));
                }
            }
            "--weights" => {
                let value = args.next().ok_or("--weights requires three integers")?;
                let parts: Vec<&str> = value.split(',').collect();
                if parts.len() != 3 {
                    return Err("--weights requires three comma-separated integers".into());
                }
                let parse_weight = |part: &str| {
                    part.parse::<u32>()
                        .map_err(|_| "invalid weight".to_string())
                };
                weights = Weights::new(
                    parse_weight(parts[0])?,
                    parse_weight(parts[1])?,
                    parse_weight(parts[2])?,
                )?;
            }
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }

    let mut purchases = if purchases.is_empty() {
        let examples = [
            (1, "A", 5, 5, 3),
            (2, "B", 5, 4, 1),
            (3, "C", 4, 3, 2),
            (4, "D", 2, 2, 1),
        ];
        examples
            .iter()
            .map(|&(id, name, necessity, urgency, want)| {
                Ok(Purchase {
                    id,
                    name: name.into(),
                    ratings: Ratings::new(necessity, urgency, want)?,
                    timing: PurchaseTiming {
                        added: today,
                        price: None,
                    },
                })
            })
            .collect::<Result<Vec<_>, String>>()?
    } else {
        purchases
    };
    let as_of = match as_of {
        Some(date) => date,
        None => Date::today_utc()?,
    };
    for purchase in &mut purchases {
        purchase.timing.added = as_of;
    }
    attach_timings(&mut purchases, added, prices)?;
    println!("Ranked purchases:");
    for item in rank(&purchases, weights, as_of)? {
        print_ranked(&item);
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
