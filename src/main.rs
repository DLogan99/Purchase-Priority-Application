use purchase_priority::ranking::{rank, Purchase, RankedPurchase, Ratings, Weights};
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
}

fn run() -> Result<(), String> {
    let mut weights = Weights::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" => {
                println!("Usage: purchase-priority [--weights NECESSITY,URGENCY,WANT]");
                return Ok(());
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

    let examples = [
        (1, "A", 5, 5, 3),
        (2, "B", 5, 4, 1),
        (3, "C", 4, 3, 2),
        (4, "D", 2, 2, 1),
    ];
    let purchases = examples
        .iter()
        .map(|&(id, name, necessity, urgency, want)| {
            Ok(Purchase {
                id,
                name: name.into(),
                ratings: Ratings::new(necessity, urgency, want)?,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    println!("Ranked purchases:");
    for item in rank(&purchases, weights)? {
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
