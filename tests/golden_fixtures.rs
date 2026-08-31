use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use purchase_priority_engine::evaluate_json;
use serde_json::{Value, json};

fn fixture_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/v1")
        .join(name)
}

fn schema_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("schemas/v1")
        .join(name)
}

fn read_json(path: PathBuf) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn canonical_success_and_failure_are_exact_evaluator_goldens() {
    let request = fs::read(fixture_path("evaluation-request.json")).unwrap();
    let expected_result = read_json(fixture_path("evaluation-result.json"));
    let actual_result = evaluate_json(&request);
    assert_eq!(actual_result, expected_result);

    let invalid = fs::read(fixture_path("invalid-dangling-request.json")).unwrap();
    let expected_failure = read_json(fixture_path("validation-failure.json"));
    let actual_failure = evaluate_json(&invalid);
    assert_eq!(actual_failure, expected_failure);

    assert_eq!(
        actual_result["integrity"],
        json!({
            "rules_sha256": "e8eb84225c6a19a1ce15593e73fc411f88b54ff3fd2d424bb93eb870d5175536",
            "request_sha256": "126bed1260fccce836def21270ffeff18d40c38d3939209c43f8cb4ec583e998",
            "calculation_sha256": "7dd7d9489d169b0fabc4070037b7c7850e8b210521f4d4eba75ebae819013186",
            "diagnostics_sha256": "1087ac32ffdbe9e3c942420fef0275a9569b83b4d778dae035525426e0480319"
        })
    );
}

#[test]
fn canonical_record_contains_one_complete_success_and_no_duplicate_request() {
    let record = read_json(fixture_path("evaluation-record.json"));
    let result = read_json(fixture_path("evaluation-result.json"));
    assert_eq!(record["result"], result);
    assert_eq!(
        record["document_type"],
        "purchase_priority.evaluation_record"
    );
    assert_eq!(record["recorded_at"], "2026-08-31T14:03:27.123Z");
    assert!(record.get("request").is_none());
    assert_eq!(record.as_object().unwrap().len(), 6);
}

#[test]
fn emitted_result_satisfies_all_cross_item_invariants() {
    let request = read_json(fixture_path("evaluation-request.json"));
    let result = read_json(fixture_path("evaluation-result.json"));
    let candidates = request["candidates"].as_array().unwrap();
    let calculation = result["calculation"]["items"].as_array().unwrap();
    let diagnostics = result["diagnostics"]["items"].as_array().unwrap();
    let size = candidates.len();

    assert_eq!(result["calculation"]["collection_size"], size);
    assert_eq!(calculation.len(), size);
    assert_eq!(diagnostics.len(), size);
    assert_eq!(result["snapshot"]["request"], request);

    let expected_ids: BTreeSet<_> = candidates
        .iter()
        .map(|candidate| candidate["candidate_id"].as_str().unwrap())
        .collect();
    let calculation_ids: BTreeSet<_> = calculation
        .iter()
        .map(|item| item["candidate_id"].as_str().unwrap())
        .collect();
    let diagnostic_ids: BTreeSet<_> = diagnostics
        .iter()
        .map(|item| item["candidate_id"].as_str().unwrap())
        .collect();
    assert_eq!(calculation_ids, expected_ids);
    assert_eq!(diagnostic_ids, expected_ids);

    let by_id: BTreeMap<_, _> = diagnostics
        .iter()
        .map(|item| (item["candidate_id"].as_str().unwrap(), item))
        .collect();
    let mut orders = BTreeSet::new();
    for calculation_item in calculation {
        let diagnostic = by_id[calculation_item["candidate_id"].as_str().unwrap()];
        assert_eq!(calculation_item["method_score"], diagnostic["method_score"]);
        assert_eq!(
            calculation_item["priority_band"],
            diagnostic["priority_band"]
        );
        assert_eq!(
            calculation_item["global_rank"],
            diagnostic["ranking"]["global_rank"]
        );
        assert_eq!(
            calculation_item["score_tie_size"],
            diagnostic["ranking"]["score_tie_size"]
        );
        assert_eq!(
            calculation_item["presentation_order"],
            diagnostic["ranking"]["presentation_order"]
        );
        assert_eq!(calculation_item["rank_out_of"], size);
        assert_eq!(calculation_item["method_score"]["scale"], 100);
        orders.insert(calculation_item["presentation_order"].as_u64().unwrap());

        let contributions = diagnostic["component_contribution_numerators"]
            .as_object()
            .unwrap()
            .values()
            .map(|value| value.as_i64().unwrap())
            .sum::<i64>();
        assert_eq!(contributions, diagnostic["weighted_factor"]["numerator"]);
        assert_eq!(diagnostic["weighted_factor"]["denominator"], 40_000);
        assert_eq!(
            diagnostic["unrounded_score_unscaled"]["denominator"],
            40_000
        );
        assert_eq!(diagnostic["justification_adjustment_applied"], false);
        assert_eq!(diagnostic["bounds_guard_fired"], false);
    }
    assert_eq!(orders, (1..=size as u64).collect());
}

#[test]
fn all_three_machine_readable_schemas_parse_and_link_locally() {
    let request = read_json(schema_path("evaluation-request.schema.json"));
    let result = read_json(schema_path("evaluation-result.schema.json"));
    let record = read_json(schema_path("evaluation-record.schema.json"));

    for schema in [&request, &result, &record] {
        assert_eq!(
            schema["$schema"],
            "https://json-schema.org/draft/2020-12/schema"
        );
        assert!(schema["$id"].as_str().unwrap().ends_with(".schema.json"));
    }
    assert_eq!(request["additionalProperties"], false);
    assert_eq!(result["oneOf"].as_array().unwrap().len(), 2);
    assert!(result["$defs"].get("evaluationResult").is_some());
    assert!(result["$defs"].get("validationFailure").is_some());
    assert_eq!(record["additionalProperties"], false);
    assert_eq!(
        record["properties"]["result"]["$ref"],
        "evaluation-result.schema.json#/$defs/evaluationResult"
    );
    assert!(schema_path("evaluation-request.schema.json").is_file());
    assert!(schema_path("evaluation-result.schema.json").is_file());
}
