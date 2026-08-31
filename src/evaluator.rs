use serde_json::{Map, Value, json};

use crate::canonical::sha256_hex;
use crate::validation::{exact_integer, parse_calendar_date};

const FORMULA_DENOMINATOR: i64 = 40_000;

struct ScoredItem {
    candidate_id: String,
    priority_band: &'static str,
    method_score: i64,
    diagnostic: Value,
}

pub(crate) fn evaluate_validated(request: Value) -> Value {
    let mut scored = score_candidates(&request);
    scored.sort_by(|left, right| {
        right
            .method_score
            .cmp(&left.method_score)
            .then_with(|| left.candidate_id.cmp(&right.candidate_id))
    });

    let collection_size = scored.len();
    let mut calculation_items = Vec::with_capacity(collection_size);
    let mut diagnostic_items = Vec::with_capacity(collection_size);

    let mut group_start = 0;
    while group_start < collection_size {
        let score = scored[group_start].method_score;
        let mut group_end = group_start + 1;
        while group_end < collection_size && scored[group_end].method_score == score {
            group_end += 1;
        }

        let equal = group_end - group_start;
        let below = collection_size - group_end;
        let global_rank = group_start + 1;
        let relative_bp = if collection_size == 1 {
            5_000
        } else {
            let numerator = 10_000_i128 * (2 * below as i128 + equal as i128 - 1);
            let denominator = 2_i128 * (collection_size as i128 - 1);
            ((numerator + denominator / 2) / denominator) as i64
        };

        for (index, item) in scored
            .iter_mut()
            .enumerate()
            .take(group_end)
            .skip(group_start)
        {
            let presentation_order = index + 1;
            calculation_items.push(json!({
                "candidate_id": item.candidate_id,
                "priority_band": item.priority_band,
                "method_score": {
                    "unscaled": item.method_score,
                    "scale": 100
                },
                "global_rank": global_rank,
                "rank_out_of": collection_size,
                "score_tie_size": equal,
                "presentation_order": presentation_order,
                "collection_relative_score_bp": relative_bp
            }));

            item.diagnostic["ranking"] = json!({
                "global_rank": global_rank,
                "score_tie_size": equal,
                "presentation_order": presentation_order,
                "id_tie_break_used": equal > 1
            });
            diagnostic_items.push(item.diagnostic.clone());
        }

        group_start = group_end;
    }

    let calculation = json!({
        "collection_size": collection_size,
        "items": calculation_items
    });
    let diagnostics = json!({"items": diagnostic_items});
    let rules_sha256 = sha256_hex(&request["effective_rules"]);
    let request_sha256 = sha256_hex(&request);
    let calculation_sha256 = sha256_hex(&calculation);
    let diagnostics_sha256 = sha256_hex(&diagnostics);

    json!({
        "document_type": "purchase_priority.evaluation_result",
        "schema_version": 1,
        "status": "ok",
        "calculation": calculation,
        "diagnostics": diagnostics,
        "snapshot": {
            "request": request
        },
        "integrity": {
            "rules_sha256": rules_sha256,
            "request_sha256": request_sha256,
            "calculation_sha256": calculation_sha256,
            "diagnostics_sha256": diagnostics_sha256
        }
    })
}

fn score_candidates(request: &Value) -> Vec<ScoredItem> {
    let evaluation_ordinal = parse_calendar_date(string(&request["evaluation_date"])).unwrap();
    let rules = object(&request["effective_rules"]);

    request["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|candidate| score_candidate(candidate, evaluation_ordinal, rules))
        .collect()
}

fn score_candidate(
    candidate: &Value,
    evaluation_ordinal: i64,
    rules: &Map<String, Value>,
) -> ScoredItem {
    let candidate_id = string(&candidate["candidate_id"]).to_owned();
    let date_ordinal = parse_calendar_date(string(&candidate["date_added"])).unwrap();
    let age_days = evaluation_ordinal - date_ordinal;
    let (date_tier_id, triggered_date_boundary_days, date_points) =
        select_date_tier(age_days, &rules["date_tiers"]);

    let inputs = object(&candidate["inputs"]);
    let urgency = string(&inputs["urgency"]);
    let perceived_value = string(&inputs["perceived_value"]);
    let price = object(&inputs["price_comparison"]);
    let price_rating = integer(&price["rating"]);
    let price_basis = string(&price["basis"]);
    let owned_effect = object(&inputs["owned_item_effect"]);
    let owned_rating = string(&owned_effect["rating"]);

    let subjective_points = object(&rules["subjective_level_points"]);
    let perceived_points = integer(&subjective_points[perceived_value]);
    let owned_points = integer(&subjective_points[owned_rating]);
    let price_points =
        integer(&rules["price_rating_points"].as_array().unwrap()[(price_rating - 1) as usize]);

    let urgent = urgency == "urgent";
    let (priority_band, ordinary_urgency_points, component_weights, contributions, weighted, band) =
        if urgent {
            let weights = object(&rules["urgent_weights_bp"]);
            let perceived_weight = integer(&weights["perceived_value"]);
            let price_weight = integer(&weights["price_comparison"]);
            let owned_weight = integer(&weights["owned_item_effect"]);
            let contributions = [
                0,
                0,
                perceived_points * perceived_weight,
                price_points * price_weight,
                owned_points * owned_weight,
            ];
            (
                "urgent",
                None,
                [0, 0, perceived_weight, price_weight, owned_weight],
                contributions,
                contributions.iter().sum::<i64>(),
                object(&object(&rules["score_bands_unscaled"])["urgent"]),
            )
        } else {
            let urgency_points = integer(&object(&rules["ordinary_urgency_points"])[urgency]);
            let weights = object(&rules["ordinary_weights_bp"]);
            let date_weight = integer(&weights["date"]);
            let urgency_weight = integer(&weights["urgency"]);
            let perceived_weight = integer(&weights["perceived_value"]);
            let price_weight = integer(&weights["price_comparison"]);
            let owned_weight = integer(&weights["owned_item_effect"]);
            let contributions = [
                date_points * date_weight,
                urgency_points * urgency_weight,
                perceived_points * perceived_weight,
                price_points * price_weight,
                owned_points * owned_weight,
            ];
            (
                "ordinary",
                Some(urgency_points),
                [
                    date_weight,
                    urgency_weight,
                    perceived_weight,
                    price_weight,
                    owned_weight,
                ],
                contributions,
                contributions.iter().sum::<i64>(),
                object(&object(&rules["score_bands_unscaled"])["ordinary"]),
            )
        };

    let band_minimum = integer(&band["minimum"]);
    let band_maximum = integer(&band["maximum"]);
    let unrounded_numerator =
        band_minimum * FORMULA_DENOMINATOR + (band_maximum - band_minimum) * weighted;
    let method_score = round_half_up(unrounded_numerator, FORMULA_DENOMINATOR);
    let mut resolved_owned_item_ids: Vec<_> = owned_effect["owned_item_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| string(value).to_owned())
        .collect();
    resolved_owned_item_ids.sort();

    let mut triggered_rule_ids = vec![
        format!("formula:{}", string(&rules["formula_kind"])),
        format!("date_tier:{date_tier_id}"),
        format!("urgency:{urgency}"),
    ];
    if urgent {
        triggered_rule_ids.push(format!(
            "urgent_strategy:{}",
            string(&rules["urgent_strategy"])
        ));
    }
    triggered_rule_ids.push(format!(
        "owned_item_aggregation:{}",
        string(&rules["owned_item_aggregation"])
    ));
    triggered_rule_ids.push("justification_adjustment:disabled".to_owned());

    let diagnostic = json!({
        "candidate_id": candidate_id,
        "age_days": age_days,
        "date_tier_id": date_tier_id,
        "triggered_date_boundary_days": triggered_date_boundary_days,
        "input_values": {
            "urgency": urgency,
            "perceived_value": perceived_value,
            "price_comparison_rating": price_rating,
            "price_comparison_basis": price_basis,
            "owned_item_effect_rating": owned_rating
        },
        "factor_points": {
            "date": date_points,
            "ordinary_urgency": ordinary_urgency_points,
            "perceived_value": perceived_points,
            "price_comparison": price_points,
            "owned_item_effect": owned_points
        },
        "component_weights_bp": {
            "date": component_weights[0],
            "urgency": component_weights[1],
            "perceived_value": component_weights[2],
            "price_comparison": component_weights[3],
            "owned_item_effect": component_weights[4]
        },
        "component_contribution_numerators": {
            "date": contributions[0],
            "urgency": contributions[1],
            "perceived_value": contributions[2],
            "price_comparison": contributions[3],
            "owned_item_effect": contributions[4]
        },
        "formula_path": priority_band,
        "priority_band": priority_band,
        "weighted_factor": {
            "numerator": weighted,
            "denominator": FORMULA_DENOMINATOR
        },
        "score_band_unscaled": {
            "minimum": band_minimum,
            "maximum": band_maximum
        },
        "unrounded_score_unscaled": {
            "numerator": unrounded_numerator,
            "denominator": FORMULA_DENOMINATOR
        },
        "method_score": {
            "unscaled": method_score,
            "scale": integer(&rules["score_scale"])
        },
        "triggered_rule_ids": triggered_rule_ids,
        "resolved_owned_item_ids": resolved_owned_item_ids,
        "ranking": {
            "global_rank": 0,
            "score_tie_size": 0,
            "presentation_order": 0,
            "id_tie_break_used": false
        },
        "justification_adjustment_applied": false,
        "bounds_guard_fired": false
    });

    ScoredItem {
        candidate_id,
        priority_band,
        method_score,
        diagnostic,
    }
}

fn select_date_tier(age_days: i64, tiers: &Value) -> (&str, Option<i64>, i64) {
    for tier in tiers.as_array().unwrap() {
        let tier = object(tier);
        let minimum = integer(&tier["min_days"]);
        let within_upper = match &tier["max_days_exclusive"] {
            Value::Null => true,
            maximum => age_days < integer(maximum),
        };
        if age_days >= minimum && within_upper {
            let tier_id = string(&tier["tier_id"]);
            let boundary = (tier_id != "new").then_some(minimum);
            return (tier_id, boundary, integer(&tier["factor_points"]));
        }
    }
    unreachable!("validated date tiers cover every non-negative age")
}

fn round_half_up(numerator: i64, denominator: i64) -> i64 {
    (numerator + denominator / 2) / denominator
}

fn object(value: &Value) -> &Map<String, Value> {
    value.as_object().unwrap()
}

fn string(value: &Value) -> &str {
    value.as_str().unwrap()
}

fn integer(value: &Value) -> i64 {
    exact_integer(value).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_half_values_round_up_once() {
        assert_eq!(round_half_up(117 * 40_000 + 20_000, 40_000), 118);
        assert_eq!(round_half_up(117 * 40_000 + 19_999, 40_000), 117);
        assert_eq!(round_half_up(117 * 40_000 + 20_001, 40_000), 118);
    }
}
