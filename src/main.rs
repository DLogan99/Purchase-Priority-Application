use purchase_priority::money::Money;
use purchase_priority::ranking::{select, Purchase, Ratings, Weights};
use std::process::ExitCode;

fn run() -> Result<(), String> {
    let mut budget: Money = "1000".parse()?;
    let mut weights = Weights::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" => {
                println!("Usage: purchase-priority [--budget DOLLARS] [--weights NECESSITY,URGENCY,WANT]");
                return Ok(());
            }
            "--budget" => {
                budget = args
                    .next()
                    .ok_or("--budget requires a dollar amount")?
                    .parse()?;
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

    // Example data only. Ratings are illustrative and can be supplied by a future interface.
    let examples = [
        (1, "Repair", "600", 5, 5, 1),
        (2, "Groceries", "180", 5, 4, 1),
        (3, "Utilities", "150", 5, 5, 0),
        (4, "Optional equipment", "2570", 1, 1, 5),
    ];
    let purchases = examples
        .iter()
        .map(|&(id, name, cost, necessity, urgency, want)| {
            Ok(Purchase {
                id,
                name: name.into(),
                cost: cost.parse()?,
                ratings: Ratings::new(necessity, urgency, want)?,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let selection = select(&purchases, weights, budget)?;
    println!("Budget: {budget}");
    for (label, items) in [
        ("Selected", selection.selected),
        ("Deferred", selection.deferred),
    ] {
        println!("{label}:");
        for item in items {
            let (necessity, urgency, want) = item.purchase.ratings.values();
            println!(
                "  {} — {} (score {}, necessity {}, urgency {}, want {})",
                item.purchase.name, item.purchase.cost, item.score, necessity, urgency, want
            );
        }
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
