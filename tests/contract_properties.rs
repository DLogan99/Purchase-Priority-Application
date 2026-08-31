use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use purchase_priority_engine::evaluate_json;
use serde_json::{Value, json};

fn fixture(name: &str) -> Vec<u8> {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("fixtures/v1");
    path.push(name);
    fs::read(path).unwrap()
}

fn canonical_request() -> Value {
    serde_json::from_slice(&fixture("evaluation-request.json")).unwrap()
}

fn evaluate_value(value: Value) -> Value {
    evaluate_json(&serde_json::to_vec(&value).unwrap())
}

fn single_request() -> Value {
    let mut request = canonical_request();
    let mut candidate = request["candidates"][0].clone();
    candidate["candidate_id"] = json!("candidate.test");
    request["candidates"] = json!([candidate]);
    request
}

fn set_factors(
    request: &mut Value,
    age: usize,
    urgency: &str,
    perceived: &str,
    price: i64,
    owned: &str,
) {
    let date = match age {
        0 => "2026-08-31",
        6 => "2026-08-25",
        7 => "2026-08-24",
        29 => "2026-08-02",
        30 => "2026-08-01",
        239 => "2026-01-04",
        240 => "2026-01-03",
        _ => panic!("unsupported test age"),
    };
    let candidate = &mut request["candidates"][0];
    candidate["date_added"] = json!(date);
    candidate["inputs"]["urgency"] = json!(urgency);
    candidate["inputs"]["perceived_value"] = json!(perceived);
    candidate["inputs"]["price_comparison"]["rating"] = json!(price);
    candidate["inputs"]["owned_item_effect"]["rating"] = json!(owned);
    candidate["inputs"]["owned_item_effect"]["owned_item_ids"] = if owned == "low" {
        json!([])
    } else {
        json!(["owned.car"])
    };
}

fn success(request: Value) -> Value {
    let result = evaluate_value(request);
    assert_eq!(result["status"], "ok", "unexpected result: {result:#}");
    result
}

fn score(request: Value) -> i64 {
    success(request)["calculation"]["items"][0]["method_score"]["unscaled"]
        .as_i64()
        .unwrap()
}

fn error_pairs(result: &Value) -> Vec<(String, String)> {
    result["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|error| {
            (
                error["path"].as_str().unwrap().to_owned(),
                error["code"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn equivalent_integral_number_spellings_have_identical_scores_diagnostics_and_hashes() {
    let integer_document = fixture("evaluation-request.json");
    let decimal_document = String::from_utf8(integer_document.clone())
        .unwrap()
        .replacen("\"rating\": 1", "\"rating\": 1.0", 1)
        .replacen(
            "\"max_days_exclusive\": 7",
            "\"max_days_exclusive\": 7e0",
            1,
        )
        .into_bytes();

    let integer_result = evaluate_json(&integer_document);
    let decimal_result = evaluate_json(&decimal_document);

    assert_eq!(integer_result["status"], "ok");
    assert_eq!(decimal_result["status"], "ok");
    assert_eq!(decimal_result["calculation"], integer_result["calculation"]);
    assert_eq!(decimal_result["diagnostics"], integer_result["diagnostics"]);
    assert_eq!(decimal_result["integrity"], integer_result["integrity"]);
    assert_ne!(decimal_result["snapshot"], integer_result["snapshot"]);
}

#[test]
fn exhaustive_initial_domain_matches_the_exact_formula_and_bounds() {
    let ages = [(0, 0), (7, 1), (30, 3), (240, 4)];
    let urgencies = [("convenience", 0), ("request", 2), ("priority", 4)];
    let levels = [("low", 0), ("medium", 2), ("high", 4)];
    let mut ordinary_scores = BTreeSet::new();

    for (age, date_points) in ages {
        for (urgency, urgency_points) in urgencies {
            for (perceived, perceived_points) in levels {
                for price in 1..=5 {
                    for (owned, owned_points) in levels {
                        let mut request = single_request();
                        set_factors(&mut request, age, urgency, perceived, price, owned);
                        let actual = score(request);
                        let weighted = 3_000 * date_points
                            + 3_000 * urgency_points
                            + 2_000 * perceived_points
                            + 1_000 * (price - 1)
                            + 1_000 * owned_points;
                        let expected = (100 * 40_000 + 700 * weighted + 20_000) / 40_000;
                        assert_eq!(actual, expected);
                        assert!((100..=800).contains(&actual));
                        ordinary_scores.insert(actual);
                    }
                }
            }
        }
    }

    assert_eq!(ordinary_scores.first(), Some(&100));
    assert_eq!(ordinary_scores.last(), Some(&800));
    assert_eq!(ordinary_scores.len(), 41);

    let mut urgent_scores = BTreeSet::new();
    for (perceived, perceived_points) in levels {
        for price in 1..=5 {
            for (owned, owned_points) in levels {
                let mut request = single_request();
                set_factors(&mut request, 0, "urgent", perceived, price, owned);
                let actual = score(request);
                let weighted =
                    5_000 * perceived_points + 2_500 * (price - 1) + 2_500 * owned_points;
                let expected = (900 * 40_000 + 100 * weighted + 20_000) / 40_000;
                assert_eq!(actual, expected);
                assert!((900..=1000).contains(&actual));
                urgent_scores.insert(actual);
            }
        }
    }

    assert_eq!(urgent_scores.first(), Some(&900));
    assert_eq!(urgent_scores.last(), Some(&1000));
    assert_eq!(urgent_scores.len(), 17);
    assert!(ordinary_scores.last().unwrap() < urgent_scores.first().unwrap());
}

#[test]
fn every_favorable_input_is_monotonic_and_urgent_is_age_invariant() {
    let ages = [0, 7, 30, 240];
    let urgencies = ["convenience", "request", "priority"];
    let levels = ["low", "medium", "high"];
    let mut ordinary = BTreeMap::new();

    for (age_index, age) in ages.into_iter().enumerate() {
        for (urgency_index, urgency) in urgencies.into_iter().enumerate() {
            for (perceived_index, perceived) in levels.into_iter().enumerate() {
                for price in 1..=5 {
                    for (owned_index, owned) in levels.into_iter().enumerate() {
                        let mut request = single_request();
                        set_factors(&mut request, age, urgency, perceived, price, owned);
                        ordinary.insert(
                            (
                                age_index,
                                urgency_index,
                                perceived_index,
                                price,
                                owned_index,
                            ),
                            score(request),
                        );
                    }
                }
            }
        }
    }

    for (&key, &current) in &ordinary {
        let (age, urgency, perceived, price, owned) = key;
        for better in [
            (age + 1, urgency, perceived, price, owned, age < 3),
            (age, urgency + 1, perceived, price, owned, urgency < 2),
            (age, urgency, perceived + 1, price, owned, perceived < 2),
            (age, urgency, perceived, price + 1, owned, price < 5),
            (age, urgency, perceived, price, owned + 1, owned < 2),
        ] {
            if better.5 {
                assert!(ordinary[&(better.0, better.1, better.2, better.3, better.4)] >= current);
            }
        }
    }

    for perceived in levels {
        for price in 1..=5 {
            for owned in levels {
                let scores: BTreeSet<_> = ages
                    .into_iter()
                    .map(|age| {
                        let mut request = single_request();
                        set_factors(&mut request, age, "urgent", perceived, price, owned);
                        score(request)
                    })
                    .collect();
                assert_eq!(scores.len(), 1);
            }
        }
    }
}

#[test]
fn exact_date_boundaries_and_half_up_cases_are_preserved() {
    let expected = [
        (0, 100, "new", Value::Null),
        (6, 100, "new", Value::Null),
        (7, 153, "week", json!(7)),
        (29, 153, "week", json!(7)),
        (30, 258, "month", json!(30)),
        (239, 258, "month", json!(30)),
        (240, 310, "eight_months", json!(240)),
    ];
    for (age, expected_score, tier, boundary) in expected {
        let mut request = single_request();
        set_factors(&mut request, age, "convenience", "low", 1, "low");
        let result = success(request);
        assert_eq!(
            result["calculation"]["items"][0]["method_score"]["unscaled"],
            expected_score
        );
        assert_eq!(result["diagnostics"]["items"][0]["date_tier_id"], tier);
        assert_eq!(
            result["diagnostics"]["items"][0]["triggered_date_boundary_days"],
            boundary
        );
    }

    let mut ordinary_half = single_request();
    set_factors(&mut ordinary_half, 0, "convenience", "low", 2, "low");
    assert_eq!(score(ordinary_half), 118);

    let mut urgent_half = single_request();
    set_factors(&mut urgent_half, 0, "urgent", "low", 3, "low");
    assert_eq!(score(urgent_half), 913);

    let mut urgent_worked = single_request();
    set_factors(&mut urgent_worked, 30, "urgent", "medium", 4, "medium");
    assert_eq!(score(urgent_worked), 956);
}

#[test]
fn canonical_collection_has_competition_ranks_relative_scores_and_id_only_ties() {
    let request = canonical_request();
    let result = success(request.clone());
    assert_eq!(result["snapshot"]["request"], request);

    let items = result["calculation"]["items"].as_array().unwrap();
    let compact: Vec<_> = items
        .iter()
        .map(|item| {
            (
                item["candidate_id"].as_str().unwrap(),
                item["method_score"]["unscaled"].as_i64().unwrap(),
                item["global_rank"].as_i64().unwrap(),
                item["score_tie_size"].as_i64().unwrap(),
                item["collection_relative_score_bp"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        compact,
        [
            ("candidate.tires", 994, 1, 1, 10_000),
            ("candidate.desk", 625, 2, 1, 7_500),
            ("candidate.headphones", 468, 3, 1, 5_000),
            ("candidate.cable-a", 100, 4, 2, 1_250),
            ("candidate.cable-b", 100, 4, 2, 1_250),
        ]
    );
}

#[test]
fn singleton_all_equal_and_reference_count_properties_hold() {
    let singleton = success(single_request());
    assert_eq!(
        singleton["calculation"]["items"][0]["collection_relative_score_bp"],
        5000
    );

    let mut equal_request = single_request();
    let original = equal_request["candidates"][0].clone();
    let mut a = original.clone();
    let mut b = original.clone();
    let mut c = original;
    a["candidate_id"] = json!("candidate.a");
    b["candidate_id"] = json!("candidate.b");
    c["candidate_id"] = json!("candidate.c");
    equal_request["candidates"] = json!([c, a, b]);
    let equal = success(equal_request);
    for (index, item) in equal["calculation"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        assert_eq!(
            item["candidate_id"],
            format!("candidate.{}", (b'a' + index as u8) as char)
        );
        assert_eq!(item["global_rank"], 1);
        assert_eq!(item["score_tie_size"], 3);
        assert_eq!(item["collection_relative_score_bp"], 5000);
    }

    let mut one_reference = single_request();
    set_factors(&mut one_reference, 30, "priority", "medium", 4, "medium");
    one_reference["owned_items"] = json!([
        {"owned_item_id": "owned.car", "title": "Car"},
        {"owned_item_id": "owned.second", "title": "Second item"}
    ]);
    let one = success(one_reference.clone());
    one_reference["candidates"][0]["inputs"]["owned_item_effect"]["owned_item_ids"] =
        json!(["owned.second", "owned.car"]);
    let two = success(one_reference);
    assert_eq!(one["calculation"], two["calculation"]);
    assert_ne!(one["diagnostics"], two["diagnostics"]);
}

#[test]
fn set_like_input_order_and_metadata_do_not_change_scoring_outputs() {
    let request = canonical_request();
    let original = success(request.clone());

    let mut permuted = request.clone();
    permuted["candidates"].as_array_mut().unwrap().reverse();
    permuted["owned_items"].as_array_mut().unwrap().reverse();
    let reordered = success(permuted);
    assert_eq!(original["calculation"], reordered["calculation"]);
    assert_eq!(original["diagnostics"], reordered["diagnostics"]);
    assert_eq!(
        original["integrity"]["calculation_sha256"],
        reordered["integrity"]["calculation_sha256"]
    );
    assert_eq!(
        original["integrity"]["diagnostics_sha256"],
        reordered["integrity"]["diagnostics_sha256"]
    );
    assert_ne!(
        original["integrity"]["request_sha256"],
        reordered["integrity"]["request_sha256"]
    );

    let mut metadata_changed = request;
    metadata_changed["candidates"][0]["metadata"]["title"] = json!("Changed metadata only");
    let changed = success(metadata_changed);
    assert_eq!(original["calculation"], changed["calculation"]);
    assert_eq!(original["diagnostics"], changed["diagnostics"]);
    assert_ne!(
        original["integrity"]["request_sha256"],
        changed["integrity"]["request_sha256"]
    );
}

#[test]
fn raw_boundary_is_strict_and_duplicate_failures_precede_schema_validation() {
    for raw in [b"{".as_slice(), b"null trailing".as_slice(), &[0xff][..]] {
        let result = evaluate_json(raw);
        assert_eq!(
            error_pairs(&result),
            [(String::new(), "INVALID_JSON".to_owned())]
        );
    }

    let duplicate = evaluate_json(br#"{"a":1,"a":2,"nested":{"x":1,"x":2}}"#);
    assert_eq!(
        error_pairs(&duplicate),
        [
            ("/a".to_owned(), "DUPLICATE_OBJECT_KEY".to_owned()),
            ("/nested/x".to_owned(), "DUPLICATE_OBJECT_KEY".to_owned()),
        ]
    );

    let escaped = evaluate_json(br#"{"ti~tle":1,"ti\u007etle":2}"#);
    assert_eq!(
        error_pairs(&escaped),
        [("/ti~0tle".to_owned(), "DUPLICATE_OBJECT_KEY".to_owned())]
    );
}

#[test]
fn validation_is_all_or_nothing_stable_and_ordered() {
    let mut request = single_request();
    request
        .as_object_mut()
        .unwrap()
        .insert("z/unknown~field".to_owned(), json!(true));
    request["candidates"][0]["inputs"]
        .as_object_mut()
        .unwrap()
        .remove("urgency");
    request["candidates"][0]["inputs"]["price_comparison"]["rating"] = json!(9);
    let first = evaluate_value(request.clone());
    let second = evaluate_value(request);
    assert_eq!(first, second);
    assert_eq!(first["status"], "invalid");
    for forbidden in ["calculation", "diagnostics", "snapshot", "integrity"] {
        assert!(first.get(forbidden).is_none());
    }
    let pairs = error_pairs(&first);
    let mut sorted = pairs.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(pairs, sorted);
    assert!(pairs.contains(&(
        "/candidates/0/inputs/urgency".to_owned(),
        "MISSING_REQUIRED_FIELD".to_owned()
    )));
    assert!(pairs.contains(&(
        "/candidates/0/inputs/price_comparison/rating".to_owned(),
        "OUT_OF_RANGE".to_owned()
    )));
    assert!(pairs.contains(&("/z~1unknown~0field".to_owned(), "UNKNOWN_FIELD".to_owned())));
}

#[test]
fn relationship_and_rule_failures_use_specific_codes() {
    let dangling = evaluate_json(&fixture("invalid-dangling-request.json"));
    assert_eq!(
        error_pairs(&dangling),
        [(
            "/candidates/0/inputs/owned_item_effect/owned_item_ids/0".to_owned(),
            "DANGLING_OWNED_ITEM_REFERENCE".to_owned()
        )]
    );

    let mut weight_sum = single_request();
    weight_sum["effective_rules"]["ordinary_weights_bp"]["date"] = json!(3001);
    let result = evaluate_value(weight_sum);
    assert!(
        error_pairs(&result)
            .iter()
            .any(|(_, code)| code == "RULE_WEIGHT_SUM_INVALID")
    );

    let mut tier_gap = single_request();
    tier_gap["effective_rules"]["date_tiers"][1]["min_days"] = json!(8);
    let result = evaluate_value(tier_gap);
    assert!(
        error_pairs(&result)
            .iter()
            .any(|(_, code)| code == "RULE_CONFLICT")
    );

    let mut constant = single_request();
    constant["effective_rules"]["rounding_mode"] = json!("bankers");
    let result = evaluate_value(constant);
    assert!(
        error_pairs(&result)
            .iter()
            .any(|(_, code)| code == "INVALID_RULE_SET")
    );
}

#[test]
fn repeatability_and_collection_independence_hold_at_the_public_boundary() {
    let raw = fixture("evaluation-request.json");
    let first = evaluate_json(&raw);
    let second = evaluate_json(&raw);
    assert_eq!(first, second);
    assert_eq!(
        serde_json::to_vec(&first).unwrap(),
        serde_json::to_vec(&second).unwrap()
    );

    let full = success(canonical_request());
    let full_item = full["calculation"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["candidate_id"] == "candidate.desk")
        .unwrap();
    let mut full_diagnostic = full["diagnostics"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["candidate_id"] == "candidate.desk")
        .unwrap()
        .clone();

    let mut alone_request = canonical_request();
    let desk = alone_request["candidates"][2].clone();
    alone_request["candidates"] = json!([desk]);
    let alone = success(alone_request);
    assert_eq!(
        full_item["method_score"],
        alone["calculation"]["items"][0]["method_score"]
    );
    let mut alone_diagnostic = alone["diagnostics"]["items"][0].clone();
    full_diagnostic.as_object_mut().unwrap().remove("ranking");
    alone_diagnostic.as_object_mut().unwrap().remove("ranking");
    assert_eq!(full_diagnostic, alone_diagnostic);
}

#[test]
fn reference_order_is_set_like_but_the_snapshot_preserves_it() {
    let mut left = single_request();
    left["owned_items"] = json!([
        {"owned_item_id": "owned.car", "title": "Car"},
        {"owned_item_id": "owned.second", "title": "Second"}
    ]);
    set_factors(&mut left, 30, "priority", "medium", 4, "high");
    left["candidates"][0]["inputs"]["owned_item_effect"]["owned_item_ids"] =
        json!(["owned.car", "owned.second"]);
    let mut right = left.clone();
    right["candidates"][0]["inputs"]["owned_item_effect"]["owned_item_ids"] =
        json!(["owned.second", "owned.car"]);

    let left_result = success(left);
    let right_result = success(right);
    assert_eq!(left_result["calculation"], right_result["calculation"]);
    assert_eq!(left_result["diagnostics"], right_result["diagnostics"]);
    assert_eq!(
        left_result["integrity"]["diagnostics_sha256"],
        right_result["integrity"]["diagnostics_sha256"]
    );
    assert_ne!(
        left_result["integrity"]["request_sha256"],
        right_result["integrity"]["request_sha256"]
    );
}

#[test]
fn all_metadata_fields_are_non_scoring_but_remain_in_the_snapshot() {
    let baseline_request = canonical_request();
    let baseline = success(baseline_request.clone());
    let mutations = [
        (
            "/candidates/0/metadata/title",
            json!("Changed title metadata"),
        ),
        (
            "/candidates/0/metadata/purchase_source",
            json!({"label": "Store", "url": "https://example.com/item"}),
        ),
        (
            "/candidates/0/metadata/cost",
            json!({"amount_minor": 1234, "minor_unit_digits": 2, "currency": "USD"}),
        ),
        (
            "/candidates/0/metadata/justification",
            json!("Changed justification metadata."),
        ),
        ("/owned_items/0/title", json!("Renamed owned item metadata")),
    ];

    for (path, value) in mutations {
        let mut changed_request = baseline_request.clone();
        *changed_request.pointer_mut(path).unwrap() = value;
        let changed = success(changed_request);
        assert_eq!(baseline["calculation"], changed["calculation"]);
        assert_eq!(baseline["diagnostics"], changed["diagnostics"]);
        assert_ne!(
            baseline["integrity"]["request_sha256"],
            changed["integrity"]["request_sha256"]
        );
    }
}

#[test]
fn valid_rule_experiments_work_and_ranking_uses_only_the_rounded_score() {
    let mut request = single_request();
    let mut lower = request["candidates"][0].clone();
    let mut slightly_higher = lower.clone();
    lower["candidate_id"] = json!("candidate.a");
    slightly_higher["candidate_id"] = json!("candidate.b");
    lower["inputs"]["price_comparison"]["rating"] = json!(1);
    slightly_higher["inputs"]["price_comparison"]["rating"] = json!(2);
    request["candidates"] = json!([slightly_higher, lower]);
    request["effective_rules"]["score_bands_unscaled"]["ordinary"]["maximum"] = json!(101);

    let result = success(request);
    let items = result["calculation"]["items"].as_array().unwrap();
    assert_eq!(items[0]["candidate_id"], "candidate.a");
    assert_eq!(items[1]["candidate_id"], "candidate.b");
    for item in items {
        assert_eq!(item["method_score"]["unscaled"], 100);
        assert_eq!(item["global_rank"], 1);
        assert_eq!(item["score_tie_size"], 2);
        assert_eq!(item["collection_relative_score_bp"], 5000);
    }
}
