//! Spreadsheet-readable, reversible register backups.
use super::{
    decode_name, deserialize, encode_name, serialize, show_optional_text, SavedState, HEADER,
    MAX_BYTES,
};

const PURCHASE_FIELDS: [&str; 18] = [
    "record",
    "id",
    "name",
    "necessity ratings",
    "want ratings",
    "delay consequence",
    "adequate alternative",
    "added",
    "needed in days",
    "lead days",
    "price cents",
    "product URL",
    "legacy owned item",
    "owned impact",
    "legacy reference cents",
    "legacy candidate cents",
    "legacy comparison unit",
    "price comparison rating",
];

fn dangerous(s: &str) -> bool {
    s.starts_with(['\t', '\r', '\n', '\''])
        || s.trim_start_matches(char::is_whitespace)
            .chars()
            .next()
            .is_some_and(|c| matches!(c, '=' | '+' | '-' | '@') || c.is_control())
}

fn row(fields: &[String], output: &mut String) {
    for (i, field) in fields.iter().enumerate() {
        if i != 0 {
            output.push(',');
        }
        output.push('"');
        if dangerous(field) {
            output.push('\'');
        }
        output.push_str(&field.replace('"', "\"\""));
        output.push('"');
    }
    output.push_str("\r\n");
}

/// Export every persisted setting and input, including category ratings.
pub fn export(state: &SavedState) -> Result<String, String> {
    let snapshot = serialize(state)?;
    let mut result = String::new();
    row(&["PPA CSV".into(), "1".into()], &mut result);
    row(&PURCHASE_FIELDS.map(str::to_string), &mut result);
    for line in snapshot.lines() {
        let mut fields: Vec<String> = line.split('\t').map(str::to_string).collect();
        if fields.first().is_some_and(|f| f == "purchase") {
            for i in [2, 11, 12, 16] {
                if i < fields.len() && fields[i] != "-" {
                    fields[i] = decode_name(&fields[i])?;
                } else if i < fields.len() && i != 2 {
                    fields[i].clear();
                }
            }
        }
        row(&fields, &mut result);
    }
    Ok(result)
}

fn parse(input: &str) -> Result<Vec<Vec<String>>, String> {
    if input.len() as u64 > MAX_BYTES * 3 {
        return Err("CSV is too large.".into());
    }
    let mut rows = Vec::new();
    let mut fields = Vec::new();
    let mut chars = input.chars().peekable();
    while chars.peek().is_some() {
        if chars.next() != Some('"') {
            return Err("Expected quoted CSV field.".into());
        }
        let mut field = String::new();
        loop {
            match chars.next() {
                Some('"') if chars.peek() == Some(&'"') => {
                    chars.next();
                    field.push('"');
                }
                Some('"') => break,
                Some(c) => field.push(c),
                None => return Err("Unclosed CSV field.".into()),
            }
        }
        if let Some(original) = field.strip_prefix('\'') {
            if dangerous(original) {
                field = original.to_owned();
            }
        }
        fields.push(field);
        if fields.len() > PURCHASE_FIELDS.len() {
            return Err("Too many CSV fields.".into());
        }
        match chars.next() {
            Some(',') => (),
            Some('\r') if chars.next() == Some('\n') => {
                rows.push(std::mem::take(&mut fields));
            }
            Some('\n') => rows.push(std::mem::take(&mut fields)),
            None => {
                rows.push(std::mem::take(&mut fields));
                break;
            }
            _ => return Err("Invalid CSV separator.".into()),
        }
        if rows.len() > 10_010 {
            return Err("Too many CSV rows.".into());
        }
    }
    if !fields.is_empty() {
        return Err("Incomplete CSV row.".into());
    }
    Ok(rows)
}

/// Read only this application's backup format and validate the entire snapshot.
pub fn import(input: &str) -> Result<SavedState, String> {
    let mut rows = parse(input)?.into_iter();
    if rows.next().as_deref() != Some(&["PPA CSV".to_string(), "1".to_string()]) {
        return Err("Unsupported CSV backup format.".into());
    }
    if rows.next().as_deref() != Some(&PURCHASE_FIELDS.map(str::to_string)) {
        return Err("CSV field definitions do not match.".into());
    }
    let mut snapshot = String::new();
    for mut fields in rows {
        if fields.first().is_some_and(|f| f == "purchase") {
            if fields.len() != PURCHASE_FIELDS.len() {
                return Err("Invalid purchase field count.".into());
            }
            fields[2] = encode_name(&fields[2]);
            fields[11] = if fields[11].is_empty() {
                "-".into()
            } else {
                encode_name(&fields[11])
            };
            fields[12] = if fields[12].is_empty() {
                "-".into()
            } else {
                show_optional_text(Some(&fields[12]))
            };
            fields[16] = if fields[16].is_empty() {
                "-".into()
            } else {
                show_optional_text(Some(&fields[16]))
            };
        }
        if fields.iter().any(|f| f.contains(['\t', '\r', '\n'])) {
            return Err("Unexpected control character in CSV.".into());
        }
        snapshot.push_str(&fields.join("\t"));
        snapshot.push('\n');
    }
    if !snapshot.starts_with(HEADER) {
        return Err("Unsupported snapshot version in CSV.".into());
    }
    if snapshot.len() as u64 > MAX_BYTES {
        return Err("Snapshot exceeds size limit.".into());
    }
    deserialize(&snapshot)
}
