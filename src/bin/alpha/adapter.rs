use purchase_priority::ranking::{rank, Evidence, Purchase, Ratings, Weights};
use purchase_priority::timing::{Date, PurchaseTiming};
use std::collections::HashMap;

const MAX_PURCHASES: usize = 100;

fn decode(input: &str) -> Result<String, String> {
    let mut bytes = Vec::new();
    let mut chars = input.bytes();
    while let Some(b) = chars.next() {
        match b {
            b'+' => bytes.push(b' '),
            b'%' => {
                let hi = chars.next().and_then(|c| (c as char).to_digit(16));
                let lo = chars.next().and_then(|c| (c as char).to_digit(16));
                match (hi, lo) {
                    (Some(hi), Some(lo)) => bytes.push((hi * 16 + lo) as u8),
                    _ => return Err("Invalid form encoding".into()),
                }
            }
            _ => bytes.push(b),
        }
    }
    String::from_utf8(bytes).map_err(|_| "Form must contain valid UTF-8".into())
}

fn form_fields(body: &str) -> Result<HashMap<String, String>, String> {
    let mut fields = HashMap::new();
    for pair in body.split('&') {
        let (key, value) = pair.split_once('=').ok_or("Invalid form field")?;
        if fields.insert(decode(key)?, decode(value)?).is_some() {
            return Err("Duplicate form field".into());
        }
    }
    Ok(fields)
}

fn take(fields: &mut HashMap<String, String>, key: &str) -> Result<String, String> {
    fields.remove(key).ok_or_else(|| format!("Missing {key}"))
}

fn number<T: std::str::FromStr>(value: &str, label: &str) -> Result<T, String> {
    value.parse().map_err(|_| format!("Invalid {label}"))
}

fn encode(input: &str) -> String {
    let mut encoded = String::new();
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => {
                encoded.push(byte as char);
            }
            b' ' => encoded.push('+'),
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

fn field(output: &mut Vec<String>, key: &str, value: impl ToString) {
    output.push(format!("{}={}", encode(key), encode(&value.to_string())));
}

/// Convert URL-encoded form input to the domain model and return URL-encoded results.
pub(super) fn calculate(body: &str) -> Result<String, String> {
    let mut fields = form_fields(body)?;
    let as_of: Date = take(&mut fields, "as_of")?.parse()?;
    let necessity_weight: u32 =
        number(&take(&mut fields, "necessity_weight")?, "necessity weight")?;
    let urgency_weight: u32 = number(&take(&mut fields, "urgency_weight")?, "urgency weight")?;
    let want_weight: u32 = number(&take(&mut fields, "want_weight")?, "want weight")?;
    let weights = Weights::new(necessity_weight, urgency_weight, want_weight)?;
    let count: usize = number(&take(&mut fields, "count")?, "purchase count")?;
    if count == 0 || count > MAX_PURCHASES {
        return Err(format!("Enter between 1 and {MAX_PURCHASES} purchases"));
    }
    let mut purchases = Vec::with_capacity(count);
    for i in 0..count {
        let key = |name: &str| format!("p{i}_{name}");
        let id = number(&take(&mut fields, &key("id"))?, "purchase ID")?;
        let name = take(&mut fields, &key("name"))?;
        if name.trim().is_empty() || name.chars().count() > 120 {
            return Err("Purchase names must contain 1–120 characters".into());
        }
        let ratings = Ratings::new(
            number(&take(&mut fields, &key("necessity"))?, "necessity rating")?,
            number(&take(&mut fields, &key("want"))?, "want rating")?,
        )?;
        let consequence = number(
            &take(&mut fields, &key("consequence"))?,
            "delay consequence",
        )?;
        let alternative = number(
            &take(&mut fields, &key("alternative"))?,
            "adequate alternative",
        )?;
        let evidence = Evidence::new(consequence, alternative)?;
        let price = take(&mut fields, &key("price"))?;
        let needed = take(&mut fields, &key("needed_in"))?;
        let added = take(&mut fields, &key("added"))?.parse::<Date>()?;
        let timing = PurchaseTiming {
            added,
            price: if price.is_empty() {
                None
            } else {
                Some(price.parse()?)
            },
            needed_in: if needed.is_empty() {
                None
            } else {
                Some(number(&needed, "days until needed")?)
            },
        };
        purchases.push(Purchase {
            id,
            name,
            ratings,
            evidence,
            timing,
        });
    }
    if !fields.is_empty() {
        return Err("Unexpected form fields".into());
    }
    let ranked = rank(&purchases, weights, as_of)?;
    let mut output = Vec::new();
    field(&mut output, "count", ranked.len());
    field(&mut output, "necessity_weight", necessity_weight);
    field(&mut output, "urgency_weight", urgency_weight);
    field(&mut output, "want_weight", want_weight);
    for (i, item) in ranked.into_iter().enumerate() {
        let key = |name: &str| format!("r{i}_{name}");
        field(&mut output, &key("id"), item.purchase.id);
        field(&mut output, &key("name"), &item.purchase.name);
        field(&mut output, &key("score"), item.score);
        field(&mut output, &key("base"), item.breakdown.total());
        for (name, contribution) in [
            ("necessity", item.breakdown.necessity),
            ("urgency", item.breakdown.urgency),
            ("want", item.breakdown.want),
        ] {
            field(&mut output, &key(name), contribution.rating);
            field(
                &mut output,
                &key(&format!("{name}_value")),
                contribution.value,
            );
        }
        field(&mut output, &key("skipped"), item.skipped);
        field(&mut output, &key("review"), item.review);
        field(
            &mut output,
            &key("consequence"),
            item.purchase.evidence.delay_consequence,
        );
        field(
            &mut output,
            &key("alternative"),
            item.purchase.evidence.adequate_alternative,
        );
        field(
            &mut output,
            &key("needed_in"),
            item.days_until_needed
                .map_or("No deadline".into(), |d| d.to_string()),
        );
        let timing = item.date_adjustment;
        field(&mut output, &key("penalty"), timing.penalty);
        field(&mut output, &key("age"), timing.age_days);
        field(&mut output, &key("horizon"), timing.horizon_days);
    }
    Ok(output.join("&"))
}
