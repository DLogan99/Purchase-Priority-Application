use purchase_priority::budget::{select, BudgetCandidate, BudgetDecision};
use purchase_priority::ranking::{rank, Evidence, Purchase, Ratings, Weights};
use purchase_priority::storage::{SavedPurchase, SavedState};
use purchase_priority::timing::{Date, Price, PurchaseTiming};
use std::collections::HashMap;

const MAX_PURCHASES: usize = 10_000;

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

/// Validated worksheet inputs shared by ranking and local persistence.
pub(super) struct Input {
    purchases: Vec<Purchase>,
    weights: Weights,
    as_of: Date,
    budget: Option<Price>,
    saved: SavedState,
}

fn optional_number(value: &str, label: &str) -> Result<Option<u32>, String> {
    if value.is_empty() {
        Ok(None)
    } else {
        number(value, label).map(Some)
    }
}

pub(super) fn parse(body: &str) -> Result<Input, String> {
    let mut fields = form_fields(body)?;
    let revision: u64 = match fields.remove("revision") {
        Some(value) if !value.is_empty() => number(&value, "revision")?,
        _ => 0,
    };
    let follow_today: bool = match fields.remove("follow_today") {
        Some(value) if !value.is_empty() => number(&value, "follow today")?,
        _ => true,
    };
    let as_of_text = take(&mut fields, "as_of")?;
    let as_of: Date = as_of_text.parse()?;
    let necessity_weight: u32 =
        number(&take(&mut fields, "necessity_weight")?, "necessity weight")?;
    let urgency_weight: u32 = number(&take(&mut fields, "urgency_weight")?, "urgency weight")?;
    let want_weight: u32 = number(&take(&mut fields, "want_weight")?, "want weight")?;
    let weights = Weights::new(necessity_weight, urgency_weight, want_weight)?;
    let budget = match fields.remove("budget") {
        Some(value) if !value.is_empty() => Some(value.parse::<Price>()?),
        _ => None,
    };
    let count: usize = number(&take(&mut fields, "count")?, "purchase count")?;
    if count > MAX_PURCHASES {
        return Err(format!("Enter at most {MAX_PURCHASES} purchases"));
    }
    let mut purchases = Vec::with_capacity(count);
    let mut saved_purchases = Vec::with_capacity(count);
    for i in 0..count {
        let key = |name: &str| format!("p{i}_{name}");
        let id = number(&take(&mut fields, &key("id"))?, "purchase ID")?;
        let name = take(&mut fields, &key("name"))?;
        if name.trim().is_empty()
            || name.chars().count() > 120
            || name.chars().any(char::is_control)
        {
            return Err("Purchase names must contain 1–120 characters".into());
        }
        let necessity = number(&take(&mut fields, &key("necessity"))?, "necessity rating")?;
        let want = number(&take(&mut fields, &key("want"))?, "want rating")?;
        let ratings = Ratings::new(necessity, want)?;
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
        let lead = fields.remove(&key("lead_days")).unwrap_or_default();
        let added_text = take(&mut fields, &key("added"))?;
        let added = added_text.parse::<Date>()?;
        let timing = PurchaseTiming {
            added,
            price: if price.is_empty() {
                None
            } else {
                Some(price.parse()?)
            },
            needed_in: optional_number(&needed, "days until needed")?,
            lead_days: optional_number(&lead, "lead days")?.unwrap_or(0),
        };
        saved_purchases.push(SavedPurchase {
            id,
            name: name.clone(),
            necessity,
            want,
            delay_consequence: consequence,
            adequate_alternative: alternative,
            added: added_text,
            needed_in: timing.needed_in,
            lead_days: timing.lead_days,
            price_cents: timing.price.map(Price::cents),
        });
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
    // Also validates unique IDs before a worksheet can be saved.
    rank(&purchases, weights, as_of)?;
    let saved = SavedState {
        revision,
        follow_today,
        as_of: as_of_text,
        weights: [necessity_weight, urgency_weight, want_weight],
        budget_cents: budget.map(Price::cents),
        purchases: saved_purchases,
    };
    Ok(Input {
        purchases,
        weights,
        as_of,
        budget,
        saved,
    })
}

pub(super) fn saved_state(body: &str) -> Result<SavedState, String> {
    Ok(parse(body)?.saved)
}

fn money(cents: u64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

/// Restore the same input form fields used by the worksheet.
pub(super) fn state_form(state: Option<SavedState>) -> Result<String, String> {
    let as_of = match &state {
        Some(saved) => saved.as_of.clone(),
        None => Date::today_utc()?.to_string(),
    };
    let mut output = Vec::new();
    field(
        &mut output,
        "revision",
        state.as_ref().map_or(0, |s| s.revision),
    );
    field(
        &mut output,
        "follow_today",
        state.as_ref().map_or(true, |s| s.follow_today),
    );
    field(&mut output, "as_of", as_of);
    let weights = state.as_ref().map_or([50, 30, 20], |s| s.weights);
    for (key, value) in ["necessity_weight", "urgency_weight", "want_weight"]
        .into_iter()
        .zip(weights)
    {
        field(&mut output, key, value);
    }
    field(
        &mut output,
        "budget",
        state
            .as_ref()
            .and_then(|s| s.budget_cents)
            .map_or(String::new(), money),
    );
    let purchases = state.map_or_else(Vec::new, |s| s.purchases);
    field(&mut output, "count", purchases.len());
    for (i, item) in purchases.iter().enumerate() {
        let key = |name: &str| format!("p{i}_{name}");
        field(&mut output, &key("id"), item.id);
        field(&mut output, &key("name"), &item.name);
        field(&mut output, &key("necessity"), item.necessity);
        field(&mut output, &key("want"), item.want);
        field(&mut output, &key("consequence"), item.delay_consequence);
        field(&mut output, &key("alternative"), item.adequate_alternative);
        field(&mut output, &key("added"), &item.added);
        field(
            &mut output,
            &key("needed_in"),
            item.needed_in.map_or(String::new(), |v| v.to_string()),
        );
        field(&mut output, &key("lead_days"), item.lead_days);
        field(
            &mut output,
            &key("price"),
            item.price_cents.map_or(String::new(), money),
        );
    }
    let body = output.join("&");
    // Validate loaded snapshots using the same rules as submitted forms.
    parse(&body)?;
    Ok(body)
}

/// Convert validated form input to ranked and optionally budgeted results.
pub(super) fn calculate(body: &str) -> Result<String, String> {
    let input = parse(body)?;
    let ranked = rank(&input.purchases, input.weights, input.as_of)?;
    let plan = if let Some(budget) = input.budget {
        let candidates: Vec<_> = ranked
            .iter()
            .map(|item| BudgetCandidate {
                id: item.purchase.id,
                cost_cents: item.purchase.timing.price.map(Price::cents),
                skipped: item.skipped,
                review: item.review,
            })
            .collect();
        Some(select(budget.cents(), &candidates)?)
    } else {
        None
    };
    let mut output = Vec::new();
    field(&mut output, "count", ranked.len());
    field(
        &mut output,
        "remaining_cents",
        plan.as_ref()
            .map_or(String::new(), |p| p.remaining_cents.to_string()),
    );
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
                .map_or(String::new(), |d| d.to_string()),
        );
        field(
            &mut output,
            &key("action_days"),
            item.days_until_action
                .map_or(String::new(), |d| d.to_string()),
        );
        field(&mut output, &key("age"), item.age_days);
        let (decision, balance, shortfall) = match plan.as_ref().map(|p| p.lines[i]) {
            None => ("unallocated", String::new(), String::new()),
            Some(line) => {
                let decision = match line.decision {
                    BudgetDecision::Selected { .. } => "selected",
                    BudgetDecision::DeferredInsufficientFunds { .. } => "deferred",
                    BudgetDecision::DeferredMissingPrice => "missing_price",
                    BudgetDecision::DeferredReview => "review",
                    BudgetDecision::Skipped => "skipped",
                };
                let shortfall = match line.decision {
                    BudgetDecision::DeferredInsufficientFunds {
                        shortfall_cents, ..
                    } => shortfall_cents.to_string(),
                    _ => String::new(),
                };
                (decision, line.balance_before_cents.to_string(), shortfall)
            }
        };
        field(&mut output, &key("decision"), decision);
        field(&mut output, &key("balance_cents"), balance);
        field(&mut output, &key("shortfall_cents"), shortfall);
    }
    Ok(output.join("&"))
}
