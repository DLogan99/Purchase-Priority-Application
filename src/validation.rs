#![allow(
    clippy::collapsible_if,
    clippy::needless_borrows_for_generic_args,
    reason = "explicit nested guards keep validation-stage prerequisites and suppression visible"
)]

use serde_json::{Map, Value, json};
use std::collections::{BTreeSet, HashSet};

const SAFE_INTEGER_MIN: i64 = -9_007_199_254_740_991;
const SAFE_INTEGER_MAX: i64 = 9_007_199_254_740_991;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ValidationError {
    pub code: &'static str,
    pub path: String,
    pub message: String,
}

pub(crate) fn validate_request(
    value: &Value,
    unicode_error_paths: &[String],
) -> Vec<ValidationError> {
    let mut validator = Validator {
        errors: Vec::new(),
        unicode_error_paths: unicode_error_paths.iter().cloned().collect(),
    };

    // A correctly typed unsupported version is the version-neutral gate. It
    // prevents even version-1 structural traversal because the implementation
    // cannot assume that another version has the same fields.
    if let Some(version) = value
        .as_object()
        .and_then(|object| object.get("schema_version"))
        .filter(|version| is_json_integer(version))
    {
        if safe_integer(version) != Ok(1) {
            validator.error(
                "UNSUPPORTED_SCHEMA_VERSION",
                "/schema_version",
                "Only evaluation request schema version 1 is supported.",
            );
            return finish_errors(validator.errors);
        }
    }

    validator.validate_structure(value);
    validator.validate_scalars(value);
    validator.validate_relationships(value);
    validator.validate_rules(value);
    finish_errors(validator.errors)
}

pub(crate) fn failure_document(errors: Vec<ValidationError>) -> Value {
    let errors = finish_errors(errors);
    debug_assert!(!errors.is_empty());
    let errors = errors
        .into_iter()
        .map(|error| {
            json!({
                "code": error.code,
                "path": error.path,
                "message": error.message,
            })
        })
        .collect::<Vec<_>>();

    json!({
        "document_type": "purchase_priority.validation_failure",
        "schema_version": 1,
        "status": "invalid",
        "errors": errors,
    })
}

/// Parse a strict proleptic-Gregorian `YYYY-MM-DD` date and return its
/// one-based ordinal (`0001-01-01` is 1).
pub(crate) fn parse_calendar_date(value: &str) -> Option<i64> {
    let bytes = value.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
    {
        return None;
    }

    let year = parse_ascii_digits(&bytes[0..4])? as i64;
    let month = parse_ascii_digits(&bytes[5..7])? as usize;
    let day = parse_ascii_digits(&bytes[8..10])? as i64;
    if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
        return None;
    }

    let leap = is_leap_year(year);
    let month_lengths = [
        31_i64,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if day == 0 || day > month_lengths[month - 1] {
        return None;
    }

    let previous_year = year - 1;
    let days_before_year =
        365 * previous_year + previous_year / 4 - previous_year / 100 + previous_year / 400;
    let days_before_month: i64 = month_lengths[..month - 1].iter().sum();
    Some(days_before_year + days_before_month + day)
}

fn parse_ascii_digits(bytes: &[u8]) -> Option<u32> {
    bytes.iter().try_fold(0_u32, |value, byte| {
        byte.is_ascii_digit()
            .then_some(value * 10 + u32::from(*byte - b'0'))
    })
}

fn is_leap_year(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn finish_errors(mut errors: Vec<ValidationError>) -> Vec<ValidationError> {
    errors.sort_by(|left, right| {
        left.path
            .cmp(&right.path)
            .then_with(|| left.code.cmp(right.code))
    });
    errors.dedup_by(|left, right| left.path == right.path && left.code == right.code);
    errors
}

#[derive(Clone, Copy)]
enum ExpectedType {
    Object,
    Array,
    String,
    Integer,
    Boolean,
    NullableObject,
    NullableString,
    NullableInteger,
}

impl ExpectedType {
    fn description(self) -> &'static str {
        match self {
            Self::Object => "object",
            Self::Array => "array",
            Self::String => "string",
            Self::Integer => "integer",
            Self::Boolean => "boolean",
            Self::NullableObject => "object or null",
            Self::NullableString => "string or null",
            Self::NullableInteger => "integer or null",
        }
    }

    fn matches(self, value: &Value) -> bool {
        match self {
            Self::Object => value.is_object(),
            Self::Array => value.is_array(),
            Self::String => value.is_string(),
            Self::Integer => is_json_integer(value),
            Self::Boolean => value.is_boolean(),
            Self::NullableObject => value.is_null() || value.is_object(),
            Self::NullableString => value.is_null() || value.is_string(),
            Self::NullableInteger => value.is_null() || is_json_integer(value),
        }
    }
}

struct Validator {
    errors: Vec<ValidationError>,
    unicode_error_paths: BTreeSet<String>,
}

impl Validator {
    fn error(&mut self, code: &'static str, path: impl Into<String>, message: impl Into<String>) {
        self.errors.push(ValidationError {
            code,
            path: path.into(),
            message: message.into(),
        });
    }

    fn validate_structure(&mut self, value: &Value) {
        let Some(root) = self.object_shape(
            value,
            "",
            &[
                "document_type",
                "schema_version",
                "evaluation_date",
                "owned_items",
                "candidates",
                "effective_rules",
            ],
        ) else {
            return;
        };

        self.member_type(root, "", "document_type", ExpectedType::String);
        self.member_type(root, "", "schema_version", ExpectedType::Integer);
        self.member_type(root, "", "evaluation_date", ExpectedType::String);
        self.member_type(root, "", "owned_items", ExpectedType::Array);
        self.member_type(root, "", "candidates", ExpectedType::Array);
        self.member_type(root, "", "effective_rules", ExpectedType::Object);

        if let Some(Value::Array(items)) = root.get("owned_items") {
            for (index, item) in items.iter().enumerate() {
                self.structural_owned_item(item, &index_path("/owned_items", index));
            }
        }
        if let Some(Value::Array(candidates)) = root.get("candidates") {
            for (index, candidate) in candidates.iter().enumerate() {
                self.structural_candidate(candidate, &index_path("/candidates", index));
            }
        }
        if let Some(rules) = root
            .get("effective_rules")
            .filter(|rules| rules.is_object())
        {
            self.structural_rules(rules, "/effective_rules");
        }
    }

    fn structural_owned_item(&mut self, value: &Value, path: &str) {
        let Some(object) = self.object_shape(value, path, &["owned_item_id", "title"]) else {
            return;
        };
        self.member_type(object, path, "owned_item_id", ExpectedType::String);
        self.member_type(object, path, "title", ExpectedType::String);
    }

    fn structural_candidate(&mut self, value: &Value, path: &str) {
        let Some(object) = self.object_shape(
            value,
            path,
            &["candidate_id", "date_added", "metadata", "inputs"],
        ) else {
            return;
        };
        self.member_type(object, path, "candidate_id", ExpectedType::String);
        self.member_type(object, path, "date_added", ExpectedType::String);
        self.member_type(object, path, "metadata", ExpectedType::Object);
        self.member_type(object, path, "inputs", ExpectedType::Object);

        if let Some(metadata) = object.get("metadata").filter(|value| value.is_object()) {
            self.structural_metadata(metadata, &member_path(path, "metadata"));
        }
        if let Some(inputs) = object.get("inputs").filter(|value| value.is_object()) {
            self.structural_inputs(inputs, &member_path(path, "inputs"));
        }
    }

    fn structural_metadata(&mut self, value: &Value, path: &str) {
        let Some(object) = self.object_shape(
            value,
            path,
            &["title", "purchase_source", "cost", "justification"],
        ) else {
            return;
        };
        self.member_type(object, path, "title", ExpectedType::String);
        self.member_type(
            object,
            path,
            "purchase_source",
            ExpectedType::NullableObject,
        );
        self.member_type(object, path, "cost", ExpectedType::NullableObject);
        self.member_type(object, path, "justification", ExpectedType::NullableString);

        if let Some(source) = object
            .get("purchase_source")
            .filter(|value| value.is_object())
        {
            let source_path = member_path(path, "purchase_source");
            if let Some(source) = self.object_shape(source, &source_path, &["label", "url"]) {
                self.member_type(source, &source_path, "label", ExpectedType::NullableString);
                self.member_type(source, &source_path, "url", ExpectedType::NullableString);
            }
        }

        if let Some(cost) = object.get("cost").filter(|value| value.is_object()) {
            let cost_path = member_path(path, "cost");
            if let Some(cost) = self.object_shape(
                cost,
                &cost_path,
                &["amount_minor", "minor_unit_digits", "currency"],
            ) {
                self.member_type(cost, &cost_path, "amount_minor", ExpectedType::Integer);
                self.member_type(cost, &cost_path, "minor_unit_digits", ExpectedType::Integer);
                self.member_type(cost, &cost_path, "currency", ExpectedType::String);
            }
        }
    }

    fn structural_inputs(&mut self, value: &Value, path: &str) {
        let Some(object) = self.object_shape(
            value,
            path,
            &[
                "urgency",
                "perceived_value",
                "price_comparison",
                "owned_item_effect",
            ],
        ) else {
            return;
        };
        self.member_type(object, path, "urgency", ExpectedType::String);
        self.member_type(object, path, "perceived_value", ExpectedType::String);
        self.member_type(object, path, "price_comparison", ExpectedType::Object);
        self.member_type(object, path, "owned_item_effect", ExpectedType::Object);

        if let Some(comparison) = object
            .get("price_comparison")
            .filter(|value| value.is_object())
        {
            let comparison_path = member_path(path, "price_comparison");
            if let Some(comparison) =
                self.object_shape(comparison, &comparison_path, &["rating", "basis"])
            {
                self.member_type(
                    comparison,
                    &comparison_path,
                    "rating",
                    ExpectedType::Integer,
                );
                self.member_type(comparison, &comparison_path, "basis", ExpectedType::String);
            }
        }

        if let Some(effect) = object
            .get("owned_item_effect")
            .filter(|value| value.is_object())
        {
            let effect_path = member_path(path, "owned_item_effect");
            if let Some(effect) =
                self.object_shape(effect, &effect_path, &["rating", "owned_item_ids"])
            {
                self.member_type(effect, &effect_path, "rating", ExpectedType::String);
                self.member_type(effect, &effect_path, "owned_item_ids", ExpectedType::Array);
                if let Some(Value::Array(references)) = effect.get("owned_item_ids") {
                    for (index, reference) in references.iter().enumerate() {
                        self.expect_type(
                            reference,
                            &index_path(&member_path(&effect_path, "owned_item_ids"), index),
                            ExpectedType::String,
                        );
                    }
                }
            }
        }
    }

    fn structural_rules(&mut self, value: &Value, path: &str) {
        let fields = [
            "rules_schema_version",
            "rule_set_id",
            "revision",
            "formula_kind",
            "day_count_convention",
            "date_tiers",
            "ordinary_urgency_points",
            "subjective_level_points",
            "price_rating_points",
            "ordinary_weights_bp",
            "urgent_strategy",
            "urgent_weights_bp",
            "score_scale",
            "score_bands_unscaled",
            "rounding_mode",
            "ranking",
            "collection_relative",
            "owned_item_aggregation",
            "justification_adjustment",
        ];
        let Some(object) = self.object_shape(value, path, &fields) else {
            return;
        };

        for field in ["rules_schema_version", "score_scale"] {
            self.member_type(object, path, field, ExpectedType::Integer);
        }
        for field in [
            "rule_set_id",
            "revision",
            "formula_kind",
            "day_count_convention",
            "urgent_strategy",
            "rounding_mode",
            "owned_item_aggregation",
        ] {
            self.member_type(object, path, field, ExpectedType::String);
        }
        for field in ["date_tiers", "price_rating_points"] {
            self.member_type(object, path, field, ExpectedType::Array);
        }
        for field in [
            "ordinary_urgency_points",
            "subjective_level_points",
            "ordinary_weights_bp",
            "urgent_weights_bp",
            "score_bands_unscaled",
            "ranking",
            "collection_relative",
            "justification_adjustment",
        ] {
            self.member_type(object, path, field, ExpectedType::Object);
        }

        if let Some(Value::Array(tiers)) = object.get("date_tiers") {
            let tiers_path = member_path(path, "date_tiers");
            for (index, tier) in tiers.iter().enumerate() {
                let tier_path = index_path(&tiers_path, index);
                let Some(tier) = self.object_shape(
                    tier,
                    &tier_path,
                    &["tier_id", "min_days", "max_days_exclusive", "factor_points"],
                ) else {
                    continue;
                };
                self.member_type(tier, &tier_path, "tier_id", ExpectedType::String);
                self.member_type(tier, &tier_path, "min_days", ExpectedType::Integer);
                self.member_type(
                    tier,
                    &tier_path,
                    "max_days_exclusive",
                    ExpectedType::NullableInteger,
                );
                self.member_type(tier, &tier_path, "factor_points", ExpectedType::Integer);
            }
        }

        if let Some(Value::Array(points)) = object.get("price_rating_points") {
            let points_path = member_path(path, "price_rating_points");
            for (index, point) in points.iter().enumerate() {
                self.expect_type(
                    point,
                    &index_path(&points_path, index),
                    ExpectedType::Integer,
                );
            }
        }

        self.structural_integer_object(
            object.get("ordinary_urgency_points"),
            &member_path(path, "ordinary_urgency_points"),
            &["convenience", "request", "priority"],
        );
        self.structural_integer_object(
            object.get("subjective_level_points"),
            &member_path(path, "subjective_level_points"),
            &["low", "medium", "high"],
        );
        self.structural_integer_object(
            object.get("ordinary_weights_bp"),
            &member_path(path, "ordinary_weights_bp"),
            &[
                "date",
                "urgency",
                "perceived_value",
                "price_comparison",
                "owned_item_effect",
            ],
        );
        self.structural_integer_object(
            object.get("urgent_weights_bp"),
            &member_path(path, "urgent_weights_bp"),
            &["perceived_value", "price_comparison", "owned_item_effect"],
        );

        if let Some(bands) = object
            .get("score_bands_unscaled")
            .filter(|value| value.is_object())
        {
            let bands_path = member_path(path, "score_bands_unscaled");
            if let Some(bands) = self.object_shape(bands, &bands_path, &["ordinary", "urgent"]) {
                for band_name in ["ordinary", "urgent"] {
                    self.member_type(bands, &bands_path, band_name, ExpectedType::Object);
                    if let Some(band) = bands.get(band_name).filter(|value| value.is_object()) {
                        let band_path = member_path(&bands_path, band_name);
                        if let Some(band) =
                            self.object_shape(band, &band_path, &["minimum", "maximum"])
                        {
                            self.member_type(band, &band_path, "minimum", ExpectedType::Integer);
                            self.member_type(band, &band_path, "maximum", ExpectedType::Integer);
                        }
                    }
                }
            }
        }

        self.structural_string_object(
            object.get("ranking"),
            &member_path(path, "ranking"),
            &["score_basis", "rank_method", "presentation_tie_breaker"],
        );

        if let Some(relative) = object
            .get("collection_relative")
            .filter(|value| value.is_object())
        {
            let relative_path = member_path(path, "collection_relative");
            if let Some(relative) = self.object_shape(
                relative,
                &relative_path,
                &["method", "minimum", "maximum", "singleton"],
            ) {
                self.member_type(relative, &relative_path, "method", ExpectedType::String);
                for field in ["minimum", "maximum", "singleton"] {
                    self.member_type(relative, &relative_path, field, ExpectedType::Integer);
                }
            }
        }

        if let Some(adjustment) = object
            .get("justification_adjustment")
            .filter(|value| value.is_object())
        {
            let adjustment_path = member_path(path, "justification_adjustment");
            if let Some(adjustment) = self.object_shape(adjustment, &adjustment_path, &["enabled"])
            {
                self.member_type(
                    adjustment,
                    &adjustment_path,
                    "enabled",
                    ExpectedType::Boolean,
                );
            }
        }
    }

    fn structural_integer_object(&mut self, value: Option<&Value>, path: &str, fields: &[&str]) {
        let Some(value) = value.filter(|value| value.is_object()) else {
            return;
        };
        if let Some(object) = self.object_shape(value, path, fields) {
            for field in fields {
                self.member_type(object, path, field, ExpectedType::Integer);
            }
        }
    }

    fn structural_string_object(&mut self, value: Option<&Value>, path: &str, fields: &[&str]) {
        let Some(value) = value.filter(|value| value.is_object()) else {
            return;
        };
        if let Some(object) = self.object_shape(value, path, fields) {
            for field in fields {
                self.member_type(object, path, field, ExpectedType::String);
            }
        }
    }

    fn object_shape<'a>(
        &mut self,
        value: &'a Value,
        path: &str,
        fields: &[&str],
    ) -> Option<&'a Map<String, Value>> {
        let Some(object) = value.as_object() else {
            self.expect_type(value, path, ExpectedType::Object);
            return None;
        };
        for field in fields {
            if !object.contains_key(*field) {
                self.error(
                    "MISSING_REQUIRED_FIELD",
                    member_path(path, field),
                    format!("Required field '{field}' is missing."),
                );
            }
        }
        let allowed: HashSet<&str> = fields.iter().copied().collect();
        for field in object.keys() {
            if !allowed.contains(field.as_str()) {
                self.error(
                    "UNKNOWN_FIELD",
                    member_path(path, field),
                    format!("Field '{field}' is not allowed."),
                );
            }
        }
        Some(object)
    }

    fn member_type(
        &mut self,
        object: &Map<String, Value>,
        parent_path: &str,
        field: &str,
        expected: ExpectedType,
    ) {
        if let Some(value) = object.get(field) {
            self.expect_type(value, &member_path(parent_path, field), expected);
        }
    }

    fn expect_type(&mut self, value: &Value, path: &str, expected: ExpectedType) -> bool {
        if expected.matches(value) {
            true
        } else {
            self.error(
                "TYPE_MISMATCH",
                path,
                format!("Expected {}.", expected.description()),
            );
            false
        }
    }

    fn validate_scalars(&mut self, value: &Value) {
        if !value.is_object() {
            return;
        }

        self.enum_string(
            value,
            "/document_type",
            &["purchase_priority.evaluation_request"],
        );
        self.date_string(value, "/evaluation_date");

        if let Some(Value::Array(items)) = value.pointer("/owned_items") {
            for (index, _) in items.iter().enumerate() {
                let base = index_path("/owned_items", index);
                self.identifier(value, &member_path(&base, "owned_item_id"));
                self.nonempty_string(value, &member_path(&base, "title"));
            }
        }

        if let Some(Value::Array(candidates)) = value.pointer("/candidates") {
            if candidates.is_empty() {
                self.error(
                    "OUT_OF_RANGE",
                    "/candidates",
                    "At least one candidate is required.",
                );
            }
            for (index, _) in candidates.iter().enumerate() {
                self.scalar_candidate(value, &index_path("/candidates", index));
            }
        }

        self.scalar_rules(value);
    }

    fn scalar_candidate(&mut self, root: &Value, path: &str) {
        self.identifier(root, &member_path(path, "candidate_id"));
        self.date_string(root, &member_path(path, "date_added"));

        let metadata_path = member_path(path, "metadata");
        self.nonempty_string(root, &member_path(&metadata_path, "title"));
        let source_path = member_path(&metadata_path, "purchase_source");
        if root.pointer(&source_path).is_some_and(Value::is_object) {
            self.unicode_only(root, &member_path(&source_path, "label"));
            let url_path = member_path(&source_path, "url");
            if let Some(url) = self.checked_string(root, &url_path) {
                if url::Url::parse(url).is_err() {
                    self.error("INVALID_FORMAT", url_path, "URL must be absolute.");
                }
            }
        }

        let cost_path = member_path(&metadata_path, "cost");
        if root.pointer(&cost_path).is_some_and(Value::is_object) {
            self.integer_range(
                root,
                &member_path(&cost_path, "amount_minor"),
                0,
                SAFE_INTEGER_MAX,
            );
            self.integer_range(root, &member_path(&cost_path, "minor_unit_digits"), 0, 3);
            self.currency(root, &member_path(&cost_path, "currency"));
        }

        let justification_path = member_path(&metadata_path, "justification");
        if root
            .pointer(&justification_path)
            .is_some_and(|value| !value.is_null())
        {
            self.nonempty_string(root, &justification_path);
        }

        let inputs_path = member_path(path, "inputs");
        self.enum_string(
            root,
            &member_path(&inputs_path, "urgency"),
            &["convenience", "request", "priority", "urgent"],
        );
        self.enum_string(
            root,
            &member_path(&inputs_path, "perceived_value"),
            &["low", "medium", "high"],
        );
        let comparison_path = member_path(&inputs_path, "price_comparison");
        self.integer_range(root, &member_path(&comparison_path, "rating"), 1, 5);
        self.enum_string(
            root,
            &member_path(&comparison_path, "basis"),
            &["exact_product", "close_substitute", "category_typical"],
        );
        let effect_path = member_path(&inputs_path, "owned_item_effect");
        self.enum_string(
            root,
            &member_path(&effect_path, "rating"),
            &["low", "medium", "high"],
        );
        let references_path = member_path(&effect_path, "owned_item_ids");
        if let Some(Value::Array(references)) = root.pointer(&references_path) {
            for (index, _) in references.iter().enumerate() {
                self.identifier(root, &index_path(&references_path, index));
            }
        }
    }

    fn scalar_rules(&mut self, root: &Value) {
        let Some(rules) = root
            .pointer("/effective_rules")
            .filter(|value| value.is_object())
        else {
            return;
        };
        let base = "/effective_rules";
        self.integer_range(
            root,
            &member_path(base, "rules_schema_version"),
            SAFE_INTEGER_MIN,
            SAFE_INTEGER_MAX,
        );
        self.identifier(root, &member_path(base, "rule_set_id"));
        self.identifier(root, &member_path(base, "revision"));
        for field in [
            "formula_kind",
            "day_count_convention",
            "urgent_strategy",
            "rounding_mode",
            "owned_item_aggregation",
        ] {
            self.unicode_only(root, &member_path(base, field));
        }

        if let Some(Value::Array(tiers)) = rules.get("date_tiers") {
            let tiers_path = member_path(base, "date_tiers");
            for (index, _) in tiers.iter().enumerate() {
                let tier_path = index_path(&tiers_path, index);
                self.unicode_only(root, &member_path(&tier_path, "tier_id"));
                self.integer_range(
                    root,
                    &member_path(&tier_path, "min_days"),
                    0,
                    SAFE_INTEGER_MAX,
                );
                let maximum_path = member_path(&tier_path, "max_days_exclusive");
                if root
                    .pointer(&maximum_path)
                    .is_some_and(|value| !value.is_null())
                {
                    self.integer_range(root, &maximum_path, 0, SAFE_INTEGER_MAX);
                }
                self.integer_range(root, &member_path(&tier_path, "factor_points"), 0, 4);
            }
        }

        self.integer_object_ranges(
            root,
            &member_path(base, "ordinary_urgency_points"),
            &["convenience", "request", "priority"],
            0,
            4,
        );
        self.integer_object_ranges(
            root,
            &member_path(base, "subjective_level_points"),
            &["low", "medium", "high"],
            0,
            4,
        );
        if let Some(Value::Array(points)) = rules.get("price_rating_points") {
            let points_path = member_path(base, "price_rating_points");
            for (index, _) in points.iter().enumerate() {
                self.integer_range(root, &index_path(&points_path, index), 0, 4);
            }
        }
        self.integer_object_ranges(
            root,
            &member_path(base, "ordinary_weights_bp"),
            &[
                "date",
                "urgency",
                "perceived_value",
                "price_comparison",
                "owned_item_effect",
            ],
            1,
            10_000,
        );
        self.integer_object_ranges(
            root,
            &member_path(base, "urgent_weights_bp"),
            &["perceived_value", "price_comparison", "owned_item_effect"],
            1,
            10_000,
        );
        self.integer_range(
            root,
            &member_path(base, "score_scale"),
            SAFE_INTEGER_MIN,
            SAFE_INTEGER_MAX,
        );
        for band in ["ordinary", "urgent"] {
            let band_path = member_path(&member_path(base, "score_bands_unscaled"), band);
            for endpoint in ["minimum", "maximum"] {
                self.integer_range(root, &member_path(&band_path, endpoint), 100, 1000);
            }
        }

        let ranking_path = member_path(base, "ranking");
        for field in ["score_basis", "rank_method", "presentation_tie_breaker"] {
            self.unicode_only(root, &member_path(&ranking_path, field));
        }
        let relative_path = member_path(base, "collection_relative");
        self.unicode_only(root, &member_path(&relative_path, "method"));
        for field in ["minimum", "maximum", "singleton"] {
            self.integer_range(
                root,
                &member_path(&relative_path, field),
                SAFE_INTEGER_MIN,
                SAFE_INTEGER_MAX,
            );
        }
    }

    fn integer_object_ranges(
        &mut self,
        root: &Value,
        path: &str,
        fields: &[&str],
        minimum: i64,
        maximum: i64,
    ) {
        for field in fields {
            self.integer_range(root, &member_path(path, field), minimum, maximum);
        }
    }

    fn unicode_only(&mut self, root: &Value, path: &str) {
        let _ = self.checked_string(root, path);
    }

    fn nonempty_string(&mut self, root: &Value, path: &str) {
        if let Some(value) = self.checked_string(root, path) {
            if value.is_empty() {
                self.error("INVALID_FORMAT", path, "String must not be empty.");
            }
        }
    }

    fn identifier(&mut self, root: &Value, path: &str) {
        if let Some(value) = self.checked_string(root, path) {
            if !is_valid_identifier(value) {
                self.error(
                    "INVALID_FORMAT",
                    path,
                    "Identifier does not match the required lowercase ASCII format.",
                );
            }
        }
    }

    fn date_string(&mut self, root: &Value, path: &str) {
        if let Some(value) = self.checked_string(root, path) {
            if parse_calendar_date(value).is_none() {
                self.error(
                    "INVALID_FORMAT",
                    path,
                    "Date must be a valid calendar date in YYYY-MM-DD form.",
                );
            }
        }
    }

    fn currency(&mut self, root: &Value, path: &str) {
        if let Some(value) = self.checked_string(root, path) {
            if value.len() != 3 || !value.bytes().all(|byte| byte.is_ascii_uppercase()) {
                self.error(
                    "INVALID_FORMAT",
                    path,
                    "Currency must contain exactly three uppercase ASCII letters.",
                );
            }
        }
    }

    fn enum_string(&mut self, root: &Value, path: &str, allowed: &[&str]) {
        if let Some(value) = self.checked_string(root, path) {
            if !allowed.contains(&value) {
                self.error(
                    "UNKNOWN_ENUM_VALUE",
                    path,
                    format!("'{value}' is not a supported value."),
                );
            }
        }
    }

    fn checked_string<'a>(&mut self, root: &'a Value, path: &str) -> Option<&'a str> {
        let value = root.pointer(path)?.as_str()?;
        if self.unicode_error_paths.contains(path) {
            self.error(
                "INVALID_FORMAT",
                path,
                "String contains an invalid Unicode scalar value.",
            );
            None
        } else {
            Some(value)
        }
    }

    fn integer_range(&mut self, root: &Value, path: &str, minimum: i64, maximum: i64) {
        let Some(value) = root.pointer(path) else {
            return;
        };
        match safe_integer(value) {
            Ok(value) if value < minimum || value > maximum => self.error(
                "OUT_OF_RANGE",
                path,
                format!("Integer must be between {minimum} and {maximum}, inclusive."),
            ),
            Err(IntegerError::OutOfSafeRange) => self.error(
                "OUT_OF_RANGE",
                path,
                "Integer is outside the interoperable exact range.",
            ),
            _ => {}
        }
    }

    fn validate_relationships(&mut self, root: &Value) {
        if !root.is_object() {
            return;
        }

        let mut owned_ids = HashSet::new();
        if let Some(Value::Array(items)) = root.pointer("/owned_items") {
            for (index, _) in items.iter().enumerate() {
                let path = member_path(&index_path("/owned_items", index), "owned_item_id");
                if let Some(id) = self.valid_identifier_at(root, &path) {
                    if !owned_ids.insert(id.to_owned()) {
                        self.error(
                            "DUPLICATE_ID",
                            path,
                            format!("Owned item ID '{id}' is duplicated."),
                        );
                    }
                }
            }
        }

        let evaluation_date = self.valid_date_at(root, "/evaluation_date");
        let mut candidate_ids = HashSet::new();
        if let Some(Value::Array(candidates)) = root.pointer("/candidates") {
            for (index, _) in candidates.iter().enumerate() {
                let candidate_path = index_path("/candidates", index);
                let id_path = member_path(&candidate_path, "candidate_id");
                if let Some(id) = self.valid_identifier_at(root, &id_path) {
                    if !candidate_ids.insert(id.to_owned()) {
                        self.error(
                            "DUPLICATE_ID",
                            id_path,
                            format!("Candidate ID '{id}' is duplicated."),
                        );
                    }
                }

                let date_path = member_path(&candidate_path, "date_added");
                if let (Some(evaluation_date), Some(date_added)) =
                    (evaluation_date, self.valid_date_at(root, &date_path))
                {
                    if date_added > evaluation_date {
                        self.error(
                            "DATE_ORDER_INVALID",
                            date_path,
                            "Candidate date_added must not be later than evaluation_date.",
                        );
                    }
                }

                let effect_path =
                    member_path(&member_path(&candidate_path, "inputs"), "owned_item_effect");
                let rating_path = member_path(&effect_path, "rating");
                let references_path = member_path(&effect_path, "owned_item_ids");
                let rating = self.valid_enum_at(root, &rating_path, &["low", "medium", "high"]);
                let mut seen_references = HashSet::new();
                if let Some(Value::Array(references)) = root.pointer(&references_path) {
                    for (reference_index, _) in references.iter().enumerate() {
                        let reference_path = index_path(&references_path, reference_index);
                        let Some(reference) = self.valid_identifier_at(root, &reference_path)
                        else {
                            continue;
                        };
                        if !seen_references.insert(reference.to_owned()) {
                            self.error(
                                "DUPLICATE_REFERENCE",
                                &reference_path,
                                format!("Owned item reference '{reference}' is duplicated."),
                            );
                        }
                        if !owned_ids.contains(reference) {
                            self.error(
                                "DANGLING_OWNED_ITEM_REFERENCE",
                                &reference_path,
                                format!("Owned item '{reference}' is not present in owned_items."),
                            );
                        }
                    }

                    if matches!(rating, Some("medium" | "high")) && references.is_empty() {
                        self.error(
                            "INCONSISTENT_OWNED_ITEM_EFFECT",
                            references_path,
                            "A medium or high owned-item effect requires at least one valid owned-item reference.",
                        );
                    }
                }
            }
        }
    }

    fn validate_rules(&mut self, root: &Value) {
        let Some(Value::Object(_)) = root.pointer("/effective_rules") else {
            return;
        };
        let base = "/effective_rules";

        self.rule_integer_equals(root, &member_path(base, "rules_schema_version"), 1);
        self.rule_string_equals(
            root,
            &member_path(base, "formula_kind"),
            "weighted_rescale_v1",
        );
        self.rule_string_equals(
            root,
            &member_path(base, "day_count_convention"),
            "calendar_date_difference",
        );
        self.rule_string_equals(
            root,
            &member_path(base, "urgent_strategy"),
            "reserved_band_exclude_date",
        );
        self.rule_integer_equals(root, &member_path(base, "score_scale"), 100);
        self.rule_string_equals(root, &member_path(base, "rounding_mode"), "half_up");
        self.rule_string_equals(
            root,
            &member_path(base, "owned_item_aggregation"),
            "single_aggregate_no_reference_count_bonus",
        );

        let ranking_path = member_path(base, "ranking");
        self.rule_string_equals(
            root,
            &member_path(&ranking_path, "score_basis"),
            "rounded_method_score",
        );
        self.rule_string_equals(
            root,
            &member_path(&ranking_path, "rank_method"),
            "competition",
        );
        self.rule_string_equals(
            root,
            &member_path(&ranking_path, "presentation_tie_breaker"),
            "candidate_id_ascending",
        );

        let relative_path = member_path(base, "collection_relative");
        self.rule_string_equals(
            root,
            &member_path(&relative_path, "method"),
            "midrank_percentile_bp",
        );
        self.rule_integer_equals(root, &member_path(&relative_path, "minimum"), 0);
        self.rule_integer_equals(root, &member_path(&relative_path, "maximum"), 10_000);
        self.rule_integer_equals(root, &member_path(&relative_path, "singleton"), 5_000);

        let enabled_path = member_path(&member_path(base, "justification_adjustment"), "enabled");
        if let Some(enabled) = root.pointer(&enabled_path).and_then(Value::as_bool) {
            if enabled {
                self.invalid_rule(
                    &enabled_path,
                    "Justification adjustment must remain disabled.",
                );
            }
        }

        self.validate_rule_tiers(root);
        self.validate_point_sequence(
            root,
            &member_path(base, "ordinary_urgency_points"),
            &["convenience", "request", "priority"],
        );
        self.validate_point_sequence(
            root,
            &member_path(base, "subjective_level_points"),
            &["low", "medium", "high"],
        );
        self.validate_price_points(root);
        self.validate_weight_sum(
            root,
            &member_path(base, "ordinary_weights_bp"),
            &[
                "date",
                "urgency",
                "perceived_value",
                "price_comparison",
                "owned_item_effect",
            ],
        );
        self.validate_weight_sum(
            root,
            &member_path(base, "urgent_weights_bp"),
            &["perceived_value", "price_comparison", "owned_item_effect"],
        );
        self.validate_score_bands(root);
    }

    fn validate_rule_tiers(&mut self, root: &Value) {
        let tiers_path = "/effective_rules/date_tiers";
        let Some(Value::Array(tiers)) = root.pointer(tiers_path) else {
            return;
        };
        if tiers.len() != 4 {
            self.invalid_rule(tiers_path, "Exactly four date tiers are required.");
            return;
        }

        let expected_ids = ["new", "week", "month", "eight_months"];
        let mut minimums = [None; 4];
        let mut maximums = [None; 4];
        let mut maximum_is_valid = [false; 4];
        let mut points = [None; 4];

        for index in 0..4 {
            let tier_path = index_path(tiers_path, index);
            let id_path = member_path(&tier_path, "tier_id");
            if let Some(id) = self.valid_unicode_string_at(root, &id_path) {
                if id != expected_ids[index] {
                    self.invalid_rule(
                        &id_path,
                        format!("Date tier {index} must have ID '{}'.", expected_ids[index]),
                    );
                }
            }

            let minimum_path = member_path(&tier_path, "min_days");
            minimums[index] = self.valid_integer_at(root, &minimum_path, 0, SAFE_INTEGER_MAX);
            let maximum_path = member_path(&tier_path, "max_days_exclusive");
            match root.pointer(&maximum_path) {
                Some(Value::Null) => {
                    maximum_is_valid[index] = true;
                    maximums[index] = None;
                }
                Some(value) if is_json_integer(value) => {
                    if let Some(maximum) =
                        self.valid_integer_at(root, &maximum_path, 0, SAFE_INTEGER_MAX)
                    {
                        maximum_is_valid[index] = true;
                        maximums[index] = Some(maximum);
                    }
                }
                _ => {}
            }
            points[index] =
                self.valid_integer_at(root, &member_path(&tier_path, "factor_points"), 0, 4);
        }

        if let Some(first) = minimums[0] {
            if first != 0 {
                self.rule_conflict(
                    &member_path(&index_path(tiers_path, 0), "min_days"),
                    "Date tiers must begin at day 0.",
                );
            }
        }
        for index in 0..4 {
            let tier_path = index_path(tiers_path, index);
            let maximum_path = member_path(&tier_path, "max_days_exclusive");
            if maximum_is_valid[index] {
                if index < 3 && maximums[index].is_none() {
                    self.rule_conflict(
                        &maximum_path,
                        "Only the final date tier may have an unbounded maximum.",
                    );
                }
                if index == 3 && maximums[index].is_some() {
                    self.rule_conflict(
                        &maximum_path,
                        "The final date tier must have an unbounded maximum.",
                    );
                }
            }
            if let (Some(minimum), Some(maximum)) = (minimums[index], maximums[index]) {
                if maximum <= minimum {
                    self.rule_conflict(
                        &maximum_path,
                        "A bounded date tier maximum must be greater than its minimum.",
                    );
                }
            }
            if index > 0 {
                if let (Some(previous_maximum), Some(minimum)) =
                    (maximums[index - 1], minimums[index])
                {
                    if minimum != previous_maximum {
                        self.rule_conflict(
                            &member_path(&tier_path, "min_days"),
                            "Date tiers must be contiguous and non-overlapping.",
                        );
                    }
                }
            }
        }

        if let Some(first) = points[0] {
            if first != 0 {
                self.invalid_rule(
                    &member_path(&index_path(tiers_path, 0), "factor_points"),
                    "Date-tier factor points must begin at 0.",
                );
            }
        }
        if let Some(last) = points[3] {
            if last != 4 {
                self.invalid_rule(
                    &member_path(&index_path(tiers_path, 3), "factor_points"),
                    "Date-tier factor points must end at 4.",
                );
            }
        }
        for index in 1..4 {
            if let (Some(previous), Some(current)) = (points[index - 1], points[index]) {
                if current <= previous {
                    self.rule_conflict(
                        &member_path(&index_path(tiers_path, index), "factor_points"),
                        "Date-tier factor points must strictly increase.",
                    );
                }
            }
        }
    }

    fn validate_point_sequence(&mut self, root: &Value, path: &str, fields: &[&str]) {
        let values = fields
            .iter()
            .map(|field| self.valid_integer_at(root, &member_path(path, field), 0, 4))
            .collect::<Vec<_>>();
        if let Some(Some(first)) = values.first() {
            if *first != 0 {
                self.invalid_rule(
                    &member_path(path, fields[0]),
                    "Point sequence must begin at 0.",
                );
            }
        }
        if let Some(Some(last)) = values.last() {
            if *last != 4 {
                self.invalid_rule(
                    &member_path(path, fields[fields.len() - 1]),
                    "Point sequence must end at 4.",
                );
            }
        }
        for index in 1..values.len() {
            if let (Some(previous), Some(current)) = (values[index - 1], values[index]) {
                if current <= previous {
                    self.rule_conflict(
                        &member_path(path, fields[index]),
                        "Point sequence must strictly increase.",
                    );
                }
            }
        }
    }

    fn validate_price_points(&mut self, root: &Value) {
        let path = "/effective_rules/price_rating_points";
        let Some(Value::Array(values)) = root.pointer(path) else {
            return;
        };
        if values.len() != 5 {
            self.invalid_rule(path, "Exactly five price-rating point values are required.");
            return;
        }
        let values = (0..5)
            .map(|index| self.valid_integer_at(root, &index_path(path, index), 0, 4))
            .collect::<Vec<_>>();
        if let Some(first) = values[0] {
            if first != 0 {
                self.invalid_rule(&index_path(path, 0), "Price-rating points must begin at 0.");
            }
        }
        if let Some(last) = values[4] {
            if last != 4 {
                self.invalid_rule(&index_path(path, 4), "Price-rating points must end at 4.");
            }
        }
        for index in 1..5 {
            if let (Some(previous), Some(current)) = (values[index - 1], values[index]) {
                if current <= previous {
                    self.rule_conflict(
                        &index_path(path, index),
                        "Price-rating points must strictly increase.",
                    );
                }
            }
        }
    }

    fn validate_weight_sum(&mut self, root: &Value, path: &str, fields: &[&str]) {
        let values = fields
            .iter()
            .map(|field| self.valid_integer_at(root, &member_path(path, field), 1, 10_000))
            .collect::<Option<Vec<_>>>();
        if let Some(values) = values {
            if values.iter().sum::<i64>() != 10_000 {
                self.error(
                    "RULE_WEIGHT_SUM_INVALID",
                    path,
                    "Active weights must sum to 10000 basis points.",
                );
            }
        }
    }

    fn validate_score_bands(&mut self, root: &Value) {
        let bands_path = "/effective_rules/score_bands_unscaled";
        let ordinary_path = member_path(bands_path, "ordinary");
        let urgent_path = member_path(bands_path, "urgent");
        let ordinary_minimum =
            self.valid_integer_at(root, &member_path(&ordinary_path, "minimum"), 100, 1000);
        let ordinary_maximum =
            self.valid_integer_at(root, &member_path(&ordinary_path, "maximum"), 100, 1000);
        let urgent_minimum =
            self.valid_integer_at(root, &member_path(&urgent_path, "minimum"), 100, 1000);
        let urgent_maximum =
            self.valid_integer_at(root, &member_path(&urgent_path, "maximum"), 100, 1000);

        if let (Some(minimum), Some(maximum)) = (ordinary_minimum, ordinary_maximum) {
            if minimum >= maximum {
                self.rule_conflict(
                    &member_path(&ordinary_path, "maximum"),
                    "Ordinary band minimum must be less than its maximum.",
                );
            }
        }
        if let (Some(minimum), Some(maximum)) = (urgent_minimum, urgent_maximum) {
            if minimum >= maximum {
                self.rule_conflict(
                    &member_path(&urgent_path, "maximum"),
                    "Urgent band minimum must be less than its maximum.",
                );
            }
        }
        if let (Some(ordinary_maximum), Some(urgent_minimum)) = (ordinary_maximum, urgent_minimum) {
            if urgent_minimum <= ordinary_maximum {
                self.rule_conflict(
                    &member_path(&urgent_path, "minimum"),
                    "Urgent band minimum must exceed ordinary band maximum.",
                );
            }
        }
    }

    fn rule_string_equals(&mut self, root: &Value, path: &str, expected: &str) {
        if let Some(value) = self.valid_unicode_string_at(root, path) {
            if value != expected {
                self.invalid_rule(path, format!("Rule value must be '{expected}'."));
            }
        }
    }

    fn rule_integer_equals(&mut self, root: &Value, path: &str, expected: i64) {
        if let Some(value) = self.valid_integer_at(root, path, SAFE_INTEGER_MIN, SAFE_INTEGER_MAX) {
            if value != expected {
                self.invalid_rule(path, format!("Rule value must equal {expected}."));
            }
        }
    }

    fn invalid_rule(&mut self, path: impl Into<String>, message: impl Into<String>) {
        self.error("INVALID_RULE_SET", path, message);
    }

    fn rule_conflict(&mut self, path: impl Into<String>, message: impl Into<String>) {
        self.error("RULE_CONFLICT", path, message);
    }

    fn valid_unicode_string_at<'a>(&self, root: &'a Value, path: &str) -> Option<&'a str> {
        if self.unicode_error_paths.contains(path) {
            None
        } else {
            root.pointer(path)?.as_str()
        }
    }

    fn valid_identifier_at<'a>(&self, root: &'a Value, path: &str) -> Option<&'a str> {
        let value = self.valid_unicode_string_at(root, path)?;
        is_valid_identifier(value).then_some(value)
    }

    fn valid_enum_at<'a>(&self, root: &'a Value, path: &str, allowed: &[&str]) -> Option<&'a str> {
        let value = self.valid_unicode_string_at(root, path)?;
        allowed.contains(&value).then_some(value)
    }

    fn valid_date_at(&self, root: &Value, path: &str) -> Option<i64> {
        let value = self.valid_unicode_string_at(root, path)?;
        parse_calendar_date(value)
    }

    fn valid_integer_at(
        &self,
        root: &Value,
        path: &str,
        minimum: i64,
        maximum: i64,
    ) -> Option<i64> {
        let value = safe_integer(root.pointer(path)?).ok()?;
        (minimum..=maximum).contains(&value).then_some(value)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum IntegerError {
    NotInteger,
    OutOfSafeRange,
}

fn number_text(value: &Value) -> Option<String> {
    value.as_number().map(ToString::to_string)
}

fn is_json_integer(value: &Value) -> bool {
    matches!(
        safe_integer(value),
        Ok(_) | Err(IntegerError::OutOfSafeRange)
    )
}

fn safe_integer(value: &Value) -> Result<i64, IntegerError> {
    let text = number_text(value).ok_or(IntegerError::NotInteger)?;
    let (negative, unsigned) = text
        .strip_prefix('-')
        .map_or((false, text.as_str()), |rest| (true, rest));
    let (mantissa, exponent_text) = unsigned
        .split_once(['e', 'E'])
        .map_or((unsigned, None), |(mantissa, exponent)| {
            (mantissa, Some(exponent))
        });
    let exponent = exponent_text.map_or(0, parse_decimal_exponent);
    let fractional_digits = mantissa
        .split_once('.')
        .map_or(0_usize, |(_, fraction)| fraction.len());
    let mut digits: Vec<u8> = mantissa.bytes().filter(|byte| *byte != b'.').collect();

    if digits.iter().all(|digit| *digit == b'0') {
        return Ok(0);
    }

    let power = exponent.saturating_sub(i64::try_from(fractional_digits).unwrap_or(i64::MAX));
    if power < 0 {
        let required_trailing_zeros = power.unsigned_abs();
        let actual_trailing_zeros = digits
            .iter()
            .rev()
            .take_while(|digit| **digit == b'0')
            .count() as u64;
        if required_trailing_zeros > actual_trailing_zeros {
            return Err(IntegerError::NotInteger);
        }
        digits.truncate(digits.len() - required_trailing_zeros as usize);
    }

    let first_significant = digits
        .iter()
        .position(|digit| *digit != b'0')
        .unwrap_or(digits.len());
    let significant = &digits[first_significant..];
    let appended_zeros = if power > 0 { power as u64 } else { 0 };
    if significant.len() as u64 + appended_zeros > 16 {
        return Err(IntegerError::OutOfSafeRange);
    }

    let parsed = significant.iter().try_fold(0_i128, |result, digit| {
        result
            .checked_mul(10)?
            .checked_add(i128::from(*digit - b'0'))
    });
    if let Some(mut result) = parsed {
        for _ in 0..appended_zeros {
            result = result.checked_mul(10).ok_or(IntegerError::OutOfSafeRange)?;
        }
        if negative {
            result = -result;
        }
        if (i128::from(SAFE_INTEGER_MIN)..=i128::from(SAFE_INTEGER_MAX)).contains(&result) {
            return Ok(result as i64);
        }
    }
    Err(IntegerError::OutOfSafeRange)
}

fn parse_decimal_exponent(value: &str) -> i64 {
    let (negative, digits) = value.strip_prefix('-').map_or_else(
        || (false, value.strip_prefix('+').unwrap_or(value)),
        |rest| (true, rest),
    );
    let magnitude = digits.bytes().fold(0_i64, |result, digit| {
        result
            .saturating_mul(10)
            .saturating_add(i64::from(digit - b'0'))
    });
    if negative { -magnitude } else { magnitude }
}

pub(crate) fn exact_integer(value: &Value) -> Option<i64> {
    safe_integer(value).ok()
}

fn is_valid_identifier(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.is_empty() || bytes.len() > 64 || !is_lowercase_ascii_alphanumeric(bytes[0]) {
        return false;
    }
    bytes[1..].iter().all(|byte| {
        is_lowercase_ascii_alphanumeric(*byte) || matches!(*byte, b'.' | b'_' | b':' | b'-')
    })
}

fn is_lowercase_ascii_alphanumeric(byte: u8) -> bool {
    byte.is_ascii_lowercase() || byte.is_ascii_digit()
}

fn pointer_escape(value: &str) -> String {
    value.replace('~', "~0").replace('/', "~1")
}

fn member_path(parent: &str, member: &str) -> String {
    format!("{parent}/{}", pointer_escape(member))
}

fn index_path(parent: &str, index: usize) -> String {
    format!("{parent}/{index}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canonical_request() -> Value {
        serde_json::from_str(include_str!("../fixtures/v1/evaluation-request.json")).unwrap()
    }

    #[test]
    fn canonical_request_is_valid() {
        assert_eq!(validate_request(&canonical_request(), &[]), Vec::new());
    }

    #[test]
    fn parses_strict_gregorian_dates() {
        assert_eq!(parse_calendar_date("0001-01-01"), Some(1));
        assert_eq!(
            parse_calendar_date("2000-03-01").unwrap() - parse_calendar_date("2000-02-28").unwrap(),
            2
        );
        assert_eq!(parse_calendar_date("1900-02-29"), None);
        assert_eq!(parse_calendar_date("2000-02-29"), Some(730_179));
        assert!(parse_calendar_date("9999-12-31").is_some());
        for invalid in ["0000-01-01", "2026-2-01", "2026-04-31", "2026-01-01Z"] {
            assert_eq!(parse_calendar_date(invalid), None);
        }
    }

    #[test]
    fn suppresses_descendants_of_an_invalid_parent_and_escapes_unknown_paths() {
        let mut request = canonical_request();
        request["candidates"][0]["metadata"] = json!(42);
        request
            .as_object_mut()
            .unwrap()
            .insert("bad~/field".to_owned(), Value::Null);
        let errors = validate_request(&request, &[]);
        assert!(errors.iter().any(|error| {
            error.code == "TYPE_MISMATCH" && error.path == "/candidates/0/metadata"
        }));
        assert!(
            !errors
                .iter()
                .any(|error| error.path.starts_with("/candidates/0/metadata/"))
        );
        assert!(
            errors
                .iter()
                .any(|error| { error.code == "UNKNOWN_FIELD" && error.path == "/bad~0~1field" })
        );
    }

    #[test]
    fn unsupported_version_suppresses_version_specific_scalar_errors() {
        let request = json!({"schema_version": 2, "shape_from_another_version": true});
        assert_eq!(
            validate_request(&request, &[]),
            vec![ValidationError {
                code: "UNSUPPORTED_SCHEMA_VERSION",
                path: "/schema_version".to_owned(),
                message: "Only evaluation request schema version 1 is supported.".to_owned(),
            }]
        );
    }

    #[test]
    fn unicode_error_suppresses_competing_enum_error() {
        let mut request = canonical_request();
        request["candidates"][0]["inputs"]["urgency"] = json!("not-known");
        let path = "/candidates/0/inputs/urgency".to_owned();
        let errors = validate_request(&request, std::slice::from_ref(&path));
        assert_eq!(
            errors
                .iter()
                .filter(|error| error.path == path)
                .map(|error| error.code)
                .collect::<Vec<_>>(),
            vec!["INVALID_FORMAT"]
        );
    }

    #[test]
    fn reports_relationship_failures_without_partial_suppression() {
        let mut request = canonical_request();
        request["candidates"][0]["date_added"] = json!("2026-09-01");
        request["candidates"][0]["inputs"]["owned_item_effect"] = json!({
            "rating": "high",
            "owned_item_ids": ["owned.missing", "owned.missing"]
        });
        let errors = validate_request(&request, &[]);
        let codes = errors.iter().map(|error| error.code).collect::<Vec<_>>();
        assert!(codes.contains(&"DATE_ORDER_INVALID"));
        assert!(codes.contains(&"DANGLING_OWNED_ITEM_REFERENCE"));
        assert!(codes.contains(&"DUPLICATE_REFERENCE"));
        assert!(!codes.contains(&"INCONSISTENT_OWNED_ITEM_EFFECT"));
        assert!(errors.windows(2).all(|pair| {
            (pair[0].path.as_str(), pair[0].code) < (pair[1].path.as_str(), pair[1].code)
        }));
    }

    #[test]
    fn distinguishes_weight_and_band_rule_failures() {
        let mut request = canonical_request();
        request["effective_rules"]["ordinary_weights_bp"]["date"] = json!(2999);
        request["effective_rules"]["score_bands_unscaled"]["urgent"]["minimum"] = json!(800);
        let errors = validate_request(&request, &[]);
        assert!(errors.iter().any(|error| {
            error.code == "RULE_WEIGHT_SUM_INVALID"
                && error.path == "/effective_rules/ordinary_weights_bp"
        }));
        assert!(errors.iter().any(|error| {
            error.code == "RULE_CONFLICT"
                && error.path == "/effective_rules/score_bands_unscaled/urgent/minimum"
        }));
    }

    #[test]
    fn mathematical_integer_spellings_are_valid_and_large_integers_are_out_of_range() {
        let mut request = canonical_request();
        request["candidates"][0]["inputs"]["price_comparison"]["rating"] =
            serde_json::from_str("1.0").unwrap();
        request["candidates"][1]["metadata"]["cost"]["amount_minor"] =
            serde_json::from_str("9007199254740992").unwrap();
        let errors = validate_request(&request, &[]);
        assert!(
            !errors
                .iter()
                .any(|error| { error.path == "/candidates/0/inputs/price_comparison/rating" })
        );
        assert!(errors.iter().any(|error| {
            error.code == "OUT_OF_RANGE" && error.path == "/candidates/1/metadata/cost/amount_minor"
        }));
        for (spelling, expected) in [
            ("1.2e1", Some(12)),
            ("1.20e1", Some(12)),
            ("1200e-2", Some(12)),
            ("-0.0", Some(0)),
            ("0e9999999999999", Some(0)),
            ("9007199254740991.0", Some(SAFE_INTEGER_MAX)),
            ("9007199254740992.0", None),
            ("12e-1", None),
            ("1e-9999999999999", None),
        ] {
            assert_eq!(
                exact_integer(&serde_json::from_str(spelling).unwrap()),
                expected,
                "unexpected integer classification for {spelling}"
            );
        }
    }

    #[test]
    fn failure_document_sorts_and_deduplicates_path_code_pairs() {
        let error = ValidationError {
            code: "INVALID_FORMAT",
            path: "/z".to_owned(),
            message: "bad".to_owned(),
        };
        let document = failure_document(vec![
            error.clone(),
            ValidationError {
                code: "TYPE_MISMATCH",
                path: "/a".to_owned(),
                message: "wrong type".to_owned(),
            },
            error,
        ]);
        assert_eq!(document["errors"].as_array().unwrap().len(), 2);
        assert_eq!(document["errors"][0]["path"], "/a");
        assert_eq!(document.as_object().unwrap().len(), 4);
    }
}
