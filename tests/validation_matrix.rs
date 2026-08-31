use std::fs;
use std::path::Path;

use purchase_priority_engine::evaluate_json;
use serde_json::{Value, json};

fn request() -> Value {
    serde_json::from_slice(
        &fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/v1/evaluation-request.json"),
        )
        .unwrap(),
    )
    .unwrap()
}

fn evaluate_value(value: Value) -> Value {
    evaluate_json(&serde_json::to_vec(&value).unwrap())
}

fn error_pairs(result: &Value) -> Vec<(&str, &str)> {
    result["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|error| {
            (
                error["path"].as_str().unwrap(),
                error["code"].as_str().unwrap(),
            )
        })
        .collect()
}

fn assert_error(request: Value, path: &str, code: &str) {
    let result = evaluate_value(request);
    assert_eq!(result["status"], "invalid", "unexpected result: {result:#}");
    assert!(
        error_pairs(&result).contains(&(path, code)),
        "missing ({path}, {code}) in {result:#}"
    );
}

fn replace(root: &mut Value, pointer: &str, value: Value) {
    *root.pointer_mut(pointer).unwrap() = value;
}

fn remove(root: &mut Value, pointer: &str) {
    let (parent, member) = pointer.rsplit_once('/').unwrap();
    root.pointer_mut(parent)
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove(member)
        .unwrap();
}

#[test]
fn every_active_input_is_required() {
    for path in [
        "/evaluation_date",
        "/candidates/0/date_added",
        "/candidates/0/inputs/urgency",
        "/candidates/0/inputs/perceived_value",
        "/candidates/0/inputs/price_comparison",
        "/candidates/0/inputs/price_comparison/rating",
        "/candidates/0/inputs/price_comparison/basis",
        "/candidates/0/inputs/owned_item_effect",
        "/candidates/0/inputs/owned_item_effect/rating",
        "/candidates/0/inputs/owned_item_effect/owned_item_ids",
    ] {
        let mut candidate = request();
        remove(&mut candidate, path);
        assert_error(candidate, path, "MISSING_REQUIRED_FIELD");
    }
}

#[test]
fn every_closed_object_shape_rejects_unknown_fields() {
    for object_path in [
        "",
        "/owned_items/0",
        "/candidates/0",
        "/candidates/0/metadata",
        "/candidates/1/metadata/purchase_source",
        "/candidates/1/metadata/cost",
        "/candidates/0/inputs",
        "/candidates/0/inputs/price_comparison",
        "/candidates/0/inputs/owned_item_effect",
        "/effective_rules",
        "/effective_rules/date_tiers/0",
        "/effective_rules/ordinary_urgency_points",
        "/effective_rules/subjective_level_points",
        "/effective_rules/ordinary_weights_bp",
        "/effective_rules/urgent_weights_bp",
        "/effective_rules/score_bands_unscaled",
        "/effective_rules/score_bands_unscaled/ordinary",
        "/effective_rules/ranking",
        "/effective_rules/collection_relative",
        "/effective_rules/justification_adjustment",
    ] {
        let mut candidate = request();
        candidate
            .pointer_mut(object_path)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("extra".to_owned(), Value::Null);
        let error_path = format!("{object_path}/extra");
        assert_error(candidate, &error_path, "UNKNOWN_FIELD");
    }
}

#[test]
fn all_caller_vocabularies_are_closed_and_scalar_formats_are_strict() {
    for (path, value, code) in [
        (
            "/document_type",
            json!("purchase_priority.other"),
            "UNKNOWN_ENUM_VALUE",
        ),
        (
            "/candidates/0/inputs/urgency",
            json!("immediate"),
            "UNKNOWN_ENUM_VALUE",
        ),
        (
            "/candidates/0/inputs/perceived_value",
            json!("average"),
            "UNKNOWN_ENUM_VALUE",
        ),
        (
            "/candidates/0/inputs/price_comparison/basis",
            json!("store_price"),
            "UNKNOWN_ENUM_VALUE",
        ),
        (
            "/candidates/0/inputs/owned_item_effect/rating",
            json!("none"),
            "UNKNOWN_ENUM_VALUE",
        ),
        ("/evaluation_date", json!("2026-02-29"), "INVALID_FORMAT"),
        (
            "/candidates/0/candidate_id",
            json!("Candidate.Bad"),
            "INVALID_FORMAT",
        ),
        (
            "/candidates/1/metadata/purchase_source/url",
            json!("relative/path"),
            "INVALID_FORMAT",
        ),
        (
            "/candidates/1/metadata/cost/currency",
            json!("usd"),
            "INVALID_FORMAT",
        ),
        (
            "/candidates/0/inputs/price_comparison/rating",
            json!(6),
            "OUT_OF_RANGE",
        ),
    ] {
        let mut candidate = request();
        replace(&mut candidate, path, value);
        assert_error(candidate, path, code);
    }
}

#[test]
fn relationship_constraints_have_distinct_stable_codes() {
    let mut empty_effect = request();
    replace(
        &mut empty_effect,
        "/candidates/0/inputs/owned_item_effect/rating",
        json!("medium"),
    );
    assert_error(
        empty_effect,
        "/candidates/0/inputs/owned_item_effect/owned_item_ids",
        "INCONSISTENT_OWNED_ITEM_EFFECT",
    );

    let mut duplicate_id = request();
    let first_id = duplicate_id["candidates"][0]["candidate_id"].clone();
    duplicate_id["candidates"][1]["candidate_id"] = first_id;
    assert_error(duplicate_id, "/candidates/1/candidate_id", "DUPLICATE_ID");

    let mut duplicate_reference = request();
    duplicate_reference["candidates"][1]["inputs"]["owned_item_effect"]["owned_item_ids"] =
        json!(["owned.car", "owned.car"]);
    assert_error(
        duplicate_reference,
        "/candidates/1/inputs/owned_item_effect/owned_item_ids/1",
        "DUPLICATE_REFERENCE",
    );

    let mut future = request();
    future["candidates"][0]["date_added"] = json!("2026-09-01");
    assert_error(future, "/candidates/0/date_added", "DATE_ORDER_INVALID");
}

#[test]
fn every_supported_rule_invariant_has_a_rejecting_mutation() {
    let scalar_mutations = [
        (
            "/effective_rules/rules_schema_version",
            json!(2),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/formula_kind",
            json!("other"),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/day_count_convention",
            json!("elapsed_time"),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/urgent_strategy",
            json!("maximize_date"),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/score_scale",
            json!(10),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/rounding_mode",
            json!("half_even"),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/ranking/score_basis",
            json!("raw_score"),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/ranking/rank_method",
            json!("dense"),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/ranking/presentation_tie_breaker",
            json!("input_order"),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/collection_relative/method",
            json!("linear"),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/collection_relative/minimum",
            json!(1),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/collection_relative/maximum",
            json!(9999),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/collection_relative/singleton",
            json!(0),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/owned_item_aggregation",
            json!("reference_count"),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/justification_adjustment/enabled",
            json!(true),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/date_tiers/0/tier_id",
            json!("fresh"),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/date_tiers/0/min_days",
            json!(1),
            "RULE_CONFLICT",
        ),
        (
            "/effective_rules/date_tiers/1/min_days",
            json!(8),
            "RULE_CONFLICT",
        ),
        (
            "/effective_rules/date_tiers/1/min_days",
            json!(6),
            "RULE_CONFLICT",
        ),
        (
            "/effective_rules/date_tiers/0/max_days_exclusive",
            Value::Null,
            "RULE_CONFLICT",
        ),
        (
            "/effective_rules/date_tiers/3/max_days_exclusive",
            json!(999),
            "RULE_CONFLICT",
        ),
        (
            "/effective_rules/date_tiers/0/factor_points",
            json!(1),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/date_tiers/3/factor_points",
            json!(3),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/date_tiers/2/factor_points",
            json!(1),
            "RULE_CONFLICT",
        ),
        (
            "/effective_rules/ordinary_urgency_points/convenience",
            json!(1),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/ordinary_urgency_points/priority",
            json!(3),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/ordinary_urgency_points/request",
            json!(0),
            "RULE_CONFLICT",
        ),
        (
            "/effective_rules/subjective_level_points/low",
            json!(1),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/subjective_level_points/high",
            json!(3),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/subjective_level_points/medium",
            json!(0),
            "RULE_CONFLICT",
        ),
        (
            "/effective_rules/price_rating_points/0",
            json!(1),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/price_rating_points/4",
            json!(3),
            "INVALID_RULE_SET",
        ),
        (
            "/effective_rules/price_rating_points/2",
            json!(1),
            "RULE_CONFLICT",
        ),
        (
            "/effective_rules/ordinary_weights_bp/date",
            json!(3001),
            "RULE_WEIGHT_SUM_INVALID",
        ),
        (
            "/effective_rules/urgent_weights_bp/perceived_value",
            json!(4999),
            "RULE_WEIGHT_SUM_INVALID",
        ),
        (
            "/effective_rules/ordinary_weights_bp/date",
            json!(0),
            "OUT_OF_RANGE",
        ),
        (
            "/effective_rules/score_bands_unscaled/ordinary/minimum",
            json!(99),
            "OUT_OF_RANGE",
        ),
        (
            "/effective_rules/score_bands_unscaled/ordinary/maximum",
            json!(100),
            "RULE_CONFLICT",
        ),
        (
            "/effective_rules/score_bands_unscaled/urgent/maximum",
            json!(900),
            "RULE_CONFLICT",
        ),
        (
            "/effective_rules/score_bands_unscaled/urgent/minimum",
            json!(800),
            "RULE_CONFLICT",
        ),
    ];

    for (path, value, code) in scalar_mutations {
        let mut candidate = request();
        replace(&mut candidate, path, value);
        let error_path = if code == "RULE_WEIGHT_SUM_INVALID" {
            path.rsplit_once('/').unwrap().0
        } else {
            path
        };
        assert_error(candidate, error_path, code);
    }

    let mut wrong_tier_count = request();
    wrong_tier_count["effective_rules"]["date_tiers"]
        .as_array_mut()
        .unwrap()
        .pop();
    assert_error(
        wrong_tier_count,
        "/effective_rules/date_tiers",
        "INVALID_RULE_SET",
    );

    let mut wrong_price_count = request();
    wrong_price_count["effective_rules"]["price_rating_points"] = json!([0, 1, 2, 3]);
    assert_error(
        wrong_price_count,
        "/effective_rules/price_rating_points",
        "INVALID_RULE_SET",
    );
}

#[test]
fn raw_unicode_and_duplicate_edge_cases_retain_stage_precedence() {
    let source = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/v1/evaluation-request.json"),
    )
    .unwrap();
    let surrogate = source.replacen("Spare cable B", r"bad \uD800 title", 1);
    let result = evaluate_json(surrogate.as_bytes());
    assert_eq!(
        error_pairs(&result),
        [("/candidates/0/metadata/title", "INVALID_FORMAT")]
    );

    let repeated = evaluate_json(br#"{"a":1,"a":2,"a":3}"#);
    assert_eq!(error_pairs(&repeated), [("/a", "DUPLICATE_OBJECT_KEY")]);

    let malformed_duplicate = evaluate_json(br#"{"a":1,"a":2"#);
    assert_eq!(error_pairs(&malformed_duplicate), [("", "INVALID_JSON")]);
}
