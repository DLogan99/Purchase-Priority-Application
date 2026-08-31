use std::cmp::Ordering;

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::validation::exact_integer;

/// Serialize the engine's accepted I-JSON domain using RFC 8785 ordering and
/// escaping. Validation guarantees that every number reaching this function is
/// an interoperable-range integer, so the ECMAScript floating-number branch of
/// JCS is deliberately outside this engine's accepted domain.
pub(crate) fn canonicalize(value: &Value) -> Vec<u8> {
    let mut output = Vec::new();
    write_value(value, &mut output);
    output
}

pub(crate) fn sha256_hex(value: &Value) -> String {
    let digest = Sha256::digest(canonicalize(value));
    let mut encoded = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        write!(&mut encoded, "{byte:02x}").unwrap();
    }
    encoded
}

fn write_value(value: &Value, output: &mut Vec<u8>) {
    match value {
        Value::Null => output.extend_from_slice(b"null"),
        Value::Bool(true) => output.extend_from_slice(b"true"),
        Value::Bool(false) => output.extend_from_slice(b"false"),
        Value::Number(_) => {
            let integer = exact_integer(value)
                .expect("validated canonical values contain only safe integers");
            output.extend_from_slice(integer.to_string().as_bytes());
        }
        Value::String(string) => write_string(string, output),
        Value::Array(values) => {
            output.push(b'[');
            for (index, value) in values.iter().enumerate() {
                if index != 0 {
                    output.push(b',');
                }
                write_value(value, output);
            }
            output.push(b']');
        }
        Value::Object(object) => {
            let mut entries: Vec<_> = object.iter().collect();
            entries.sort_by(|(left, _), (right, _)| compare_utf16(left, right));
            output.push(b'{');
            for (index, (key, value)) in entries.into_iter().enumerate() {
                if index != 0 {
                    output.push(b',');
                }
                write_string(key, output);
                output.push(b':');
                write_value(value, output);
            }
            output.push(b'}');
        }
    }
}

fn write_string(value: &str, output: &mut Vec<u8>) {
    const HEX: &[u8; 16] = b"0123456789abcdef";

    output.push(b'"');
    for character in value.chars() {
        match character {
            '"' => output.extend_from_slice(br#"\""#),
            '\\' => output.extend_from_slice(br"\\"),
            '\u{0008}' => output.extend_from_slice(br"\b"),
            '\t' => output.extend_from_slice(br"\t"),
            '\n' => output.extend_from_slice(br"\n"),
            '\u{000c}' => output.extend_from_slice(br"\f"),
            '\r' => output.extend_from_slice(br"\r"),
            character if character <= '\u{001f}' => {
                let byte = character as u8;
                output.extend_from_slice(br"\u00");
                output.push(HEX[(byte >> 4) as usize]);
                output.push(HEX[(byte & 0x0f) as usize]);
            }
            character => {
                let mut encoded = [0; 4];
                output.extend_from_slice(character.encode_utf8(&mut encoded).as_bytes());
            }
        }
    }
    output.push(b'"');
}

fn compare_utf16(left: &str, right: &str) -> Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn serializes_the_accepted_jcs_domain() {
        let value = json!({
            "z": [true, null, "line\nfeed"],
            "a": -12
        });
        assert_eq!(
            String::from_utf8(canonicalize(&value)).unwrap(),
            r#"{"a":-12,"z":[true,null,"line\nfeed"]}"#
        );
    }

    #[test]
    fn sorts_object_names_by_utf16_code_units() {
        let value = json!({"\u{e000}": 2, "\u{1f600}": 1});
        assert_eq!(
            String::from_utf8(canonicalize(&value)).unwrap(),
            "{\"😀\":1,\"\":2}"
        );
    }

    #[test]
    fn produces_a_known_sha256_digest() {
        assert_eq!(
            sha256_hex(&json!({})),
            "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a"
        );
    }
}
