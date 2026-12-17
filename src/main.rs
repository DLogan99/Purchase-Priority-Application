use purchase_priority::money::Money;
use purchase_priority::ranking::{select, Purchase, RankedPurchase, Ratings, Weights};
use std::process::ExitCode;

fn print_ranked(item: &RankedPurchase<'_>) {
    let breakdown = item.breakdown;
    println!(
        "  {} — {} (score {})",
        item.purchase.name, item.purchase.cost, item.score
    );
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
}

fn parse_purchase(args: &mut impl Iterator<Item = String>) -> Result<Purchase, String> {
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
    let cost = next("COST")?.parse()?;
    let mut rating = |field: &str| {
        next(field)?
            .parse::<u8>()
            .map_err(|_| format!("{field} must be an integer from 0 to 5"))
    };
    let ratings = Ratings::new(rating("NECESSITY")?, rating("URGENCY")?, rating("WANT")?)?;
    Ok(Purchase {
        id,
        name,
        cost,
        ratings,
    })
}

fn run() -> Result<(), String> {
    let mut budget: Money = "1000".parse()?;
    let mut weights = Weights::default();
    let mut purchases = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" => {
                println!("Usage: purchase-priority [--budget DOLLARS] [--weights NECESSITY,URGENCY,WANT] [--purchase ID NAME COST NECESSITY URGENCY WANT]...");
                return Ok(());
            }
            "--budget" => {
                budget = args
                    .next()
                    .ok_or("--budget requires a dollar amount")?
                    .parse()?;
            }
            "--purchase" => purchases.push(parse_purchase(&mut args)?),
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

    let purchases = if purchases.is_empty() {
        let examples = [
            (1, "Repair", "600", 5, 5, 1),
            (2, "Groceries", "180", 5, 4, 1),
            (3, "Utilities", "150", 5, 5, 0),
            (4, "Optional equipment", "2570", 1, 1, 5),
        ];
        examples
            .iter()
            .map(|&(id, name, cost, necessity, urgency, want)| {
                Ok(Purchase {
                    id,
                    name: name.into(),
                    cost: cost.parse()?,
                    ratings: Ratings::new(necessity, urgency, want)?,
                })
            })
            .collect::<Result<Vec<_>, String>>()?
    } else {
        purchases
    };
    let selection = select(&purchases, weights, budget)?;
    println!("Budget: {budget}");
    println!("Selected:");
    for item in selection.selected {
        print_ranked(&item);
    }
    println!("Deferred:");
    for item in selection.deferred {
        print_ranked(&item.ranked);
        println!(
            "    Deferred: cost exceeds the available {} at its turn",
            item.available
        );
    }
    println!("Remaining: {}", selection.remaining);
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
