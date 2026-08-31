use std::collections::{BTreeSet, HashSet};
use std::ops::Range;

use serde_json::Value;

pub(crate) struct Preflight {
    pub value: Value,
    pub duplicate_paths: Vec<String>,
    pub unicode_error_paths: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RawError {
    InvalidJson,
}

pub(crate) fn parse_document(bytes: &[u8]) -> Result<Preflight, RawError> {
    let document = std::str::from_utf8(bytes).map_err(|_| RawError::InvalidJson)?;
    let (sanitized, invalid_surrogates) = sanitize_unpaired_surrogates(document);
    let value: Value = serde_json::from_slice(&sanitized).map_err(|_| RawError::InvalidJson)?;

    let mut scanner = Scanner {
        bytes: &sanitized,
        invalid_surrogates: &invalid_surrogates,
        position: 0,
        duplicate_paths: BTreeSet::new(),
        unicode_error_paths: BTreeSet::new(),
    };
    scanner.scan_value("");

    Ok(Preflight {
        value,
        duplicate_paths: scanner.duplicate_paths.into_iter().collect(),
        unicode_error_paths: scanner.unicode_error_paths.into_iter().collect(),
    })
}

/// `serde_json` correctly rejects lone surrogate escapes because Rust strings
/// contain Unicode scalar values only. The contract classifies those escapes as
/// stage-3 string-format errors rather than JSON grammar errors, so this pass
/// replaces only the offending six-byte escape with `\ufffd` for value-tree
/// construction and records its byte span. The replacement is the same length,
/// allowing the path scanner to map the original defect precisely.
fn sanitize_unpaired_surrogates(document: &str) -> (Vec<u8>, Vec<Range<usize>>) {
    let mut bytes = document.as_bytes().to_vec();
    let mut invalid = Vec::new();
    let mut position = 0;

    while position < bytes.len() {
        if bytes[position] != b'"' {
            position += 1;
            continue;
        }

        position += 1;
        while position < bytes.len() {
            match bytes[position] {
                b'"' => {
                    position += 1;
                    break;
                }
                b'\\' if position + 1 < bytes.len() => {
                    if bytes[position + 1] == b'u' {
                        let Some(code_unit) = parse_hex_quad(&bytes, position + 2) else {
                            position += 2;
                            continue;
                        };

                        if (0xd800..=0xdbff).contains(&code_unit) {
                            let paired = position + 11 < bytes.len()
                                && bytes[position + 6] == b'\\'
                                && bytes[position + 7] == b'u'
                                && parse_hex_quad(&bytes, position + 8)
                                    .is_some_and(|low| (0xdc00..=0xdfff).contains(&low));
                            if paired {
                                position += 12;
                            } else {
                                bytes[position + 2..position + 6].copy_from_slice(b"fffd");
                                invalid.push(position..position + 6);
                                position += 6;
                            }
                        } else if (0xdc00..=0xdfff).contains(&code_unit) {
                            bytes[position + 2..position + 6].copy_from_slice(b"fffd");
                            invalid.push(position..position + 6);
                            position += 6;
                        } else {
                            position += 6;
                        }
                    } else {
                        position += 2;
                    }
                }
                _ => position += 1,
            }
        }
    }

    (bytes, invalid)
}

fn parse_hex_quad(bytes: &[u8], start: usize) -> Option<u16> {
    if start + 4 > bytes.len() {
        return None;
    }
    bytes[start..start + 4]
        .iter()
        .try_fold(0_u16, |value, byte| {
            let digit = match byte {
                b'0'..=b'9' => u16::from(byte - b'0'),
                b'a'..=b'f' => u16::from(byte - b'a') + 10,
                b'A'..=b'F' => u16::from(byte - b'A') + 10,
                _ => return None,
            };
            Some(value * 16 + digit)
        })
}

struct Scanner<'a> {
    bytes: &'a [u8],
    invalid_surrogates: &'a [Range<usize>],
    position: usize,
    duplicate_paths: BTreeSet<String>,
    unicode_error_paths: BTreeSet<String>,
}

impl Scanner<'_> {
    fn scan_value(&mut self, path: &str) {
        self.skip_whitespace();
        match self.bytes[self.position] {
            b'{' => self.scan_object(path),
            b'[' => self.scan_array(path),
            b'"' => {
                let (start, end, _) = self.scan_string();
                self.record_unicode_error(start, end, path);
            }
            _ => {
                while self.position < self.bytes.len()
                    && !matches!(
                        self.bytes[self.position],
                        b',' | b']' | b'}' | b' ' | b'\t' | b'\r' | b'\n'
                    )
                {
                    self.position += 1;
                }
            }
        }
        self.skip_whitespace();
    }

    fn scan_object(&mut self, path: &str) {
        self.position += 1;
        self.skip_whitespace();
        if self.bytes[self.position] == b'}' {
            self.position += 1;
            return;
        }

        let mut seen = HashSet::new();
        loop {
            let (start, end, key) = self.scan_string();
            let child_path = child_path(path, &key);
            self.record_unicode_error(start, end, &child_path);
            if !seen.insert(key) {
                self.duplicate_paths.insert(child_path.clone());
            }

            self.skip_whitespace();
            self.position += 1; // colon
            self.scan_value(&child_path);
            if self.bytes[self.position] == b'}' {
                self.position += 1;
                break;
            }
            self.position += 1; // comma
            self.skip_whitespace();
        }
    }

    fn scan_array(&mut self, path: &str) {
        self.position += 1;
        self.skip_whitespace();
        if self.bytes[self.position] == b']' {
            self.position += 1;
            return;
        }

        let mut index = 0;
        loop {
            self.scan_value(&format!("{path}/{index}"));
            if self.bytes[self.position] == b']' {
                self.position += 1;
                break;
            }
            self.position += 1; // comma
            self.skip_whitespace();
            index += 1;
        }
    }

    fn scan_string(&mut self) -> (usize, usize, String) {
        let start = self.position;
        self.position += 1;
        while self.position < self.bytes.len() {
            match self.bytes[self.position] {
                b'"' => {
                    self.position += 1;
                    break;
                }
                b'\\' => {
                    self.position += 2;
                    if self.bytes[self.position - 1] == b'u' {
                        self.position += 4;
                    }
                }
                _ => self.position += 1,
            }
        }
        let end = self.position;
        let decoded: String = serde_json::from_slice(&self.bytes[start..end]).unwrap();
        (start, end, decoded)
    }

    fn record_unicode_error(&mut self, start: usize, end: usize, path: &str) {
        if self
            .invalid_surrogates
            .iter()
            .any(|range| range.start >= start && range.start < end)
        {
            self.unicode_error_paths.insert(path.to_owned());
        }
    }

    fn skip_whitespace(&mut self) {
        while self.position < self.bytes.len()
            && matches!(self.bytes[self.position], b' ' | b'\t' | b'\r' | b'\n')
        {
            self.position += 1;
        }
    }
}

fn child_path(parent: &str, token: &str) -> String {
    let escaped = token.replace('~', "~0").replace('/', "~1");
    format!("{parent}/{escaped}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_decoded_duplicate_keys_and_escapes_the_pointer() {
        let parsed = parse_document(br#"{"a/b":{"ti~tle":1,"ti\u007etle":2}}"#).unwrap();
        assert_eq!(parsed.duplicate_paths, ["/a~1b/ti~0tle"]);
    }

    #[test]
    fn malformed_json_wins_over_an_observed_duplicate() {
        assert_eq!(
            parse_document(br#"{"a":1,"a":2"#).err(),
            Some(RawError::InvalidJson)
        );
    }

    #[test]
    fn maps_unpaired_surrogates_to_the_containing_string_path() {
        let parsed = parse_document(br#"{"metadata":{"title":"bad \uD800 value"}}"#).unwrap();
        assert_eq!(parsed.unicode_error_paths, ["/metadata/title"]);
        assert_eq!(parsed.value["metadata"]["title"], "bad � value");
    }

    #[test]
    fn accepts_a_valid_surrogate_pair() {
        let parsed = parse_document(br#"{"value":"\uD83D\uDE00"}"#).unwrap();
        assert!(parsed.unicode_error_paths.is_empty());
        assert_eq!(parsed.value["value"], "😀");
    }
}
