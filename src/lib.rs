//! Pure version-1 purchase-priority evaluation.
//!
//! The public boundary accepts caller-supplied JSON bytes and returns either a
//! complete evaluation result or a complete validation-failure document. It
//! performs no I/O and reads no ambient state.

mod canonical;
mod evaluator;
mod raw;
mod validation;

use serde_json::Value;
use validation::{ValidationError, failure_document, validate_request};

/// Evaluate one raw UTF-8 JSON document using the version-1 contract.
///
/// Malformed UTF-8 or JSON produces one root `INVALID_JSON` error. Duplicate
/// object members are detected before schema validation. A successful parse is
/// passed to the private parsed-value boundary used by the evaluator.
#[must_use]
pub fn evaluate_json(document_utf8: &[u8]) -> Value {
    let preflight = match raw::parse_document(document_utf8) {
        Ok(preflight) => preflight,
        Err(raw::RawError::InvalidJson) => {
            return failure_document(vec![ValidationError {
                code: "INVALID_JSON",
                path: String::new(),
                message: "The document is not valid UTF-8 JSON.".to_owned(),
            }]);
        }
    };

    if !preflight.duplicate_paths.is_empty() {
        let errors = preflight
            .duplicate_paths
            .into_iter()
            .map(|path| ValidationError {
                code: "DUPLICATE_OBJECT_KEY",
                message: format!("The object property at '{path}' appears more than once."),
                path,
            })
            .collect();
        return failure_document(errors);
    }

    evaluate_parsed(preflight.value, &preflight.unicode_error_paths)
}

fn evaluate_parsed(value: Value, unicode_error_paths: &[String]) -> Value {
    let errors = validate_request(&value, unicode_error_paths);
    if errors.is_empty() {
        evaluator::evaluate_validated(value)
    } else {
        failure_document(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_json_returns_only_the_root_parser_error() {
        let result = evaluate_json(br#"{"a": 1, "a": 2"#);
        assert_eq!(result["status"], "invalid");
        assert_eq!(result["errors"].as_array().unwrap().len(), 1);
        assert_eq!(result["errors"][0]["code"], "INVALID_JSON");
        assert_eq!(result["errors"][0]["path"], "");
    }
}
