// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Keep source addresses in the directory listing, the root licence and
//! the manifest's link fields. The portal also checks indirect references.

use super::{LICENCE, MANIFEST};
use serde_json::{Map, Value};

fn take_link(fields: &mut Map<String, Value>, key: &str) -> Result<(), String> {
    if let Some(value) = fields.remove(key)
        && !value.as_str().is_some_and(|s| {
            s.strip_prefix("https://").is_some_and(|host| {
                host.starts_with(|c: char| c.is_ascii_alphanumeric())
                    && !host.contains(char::is_whitespace)
            })
        })
    {
        return Err(format!("{MANIFEST} has an invalid directory link in {key}"));
    }
    Ok(())
}

// After JSON validation, each colon outside a string marks one member.
// A map drops earlier duplicate keys, even inside arrays of objects.
fn members(json: &[u8]) -> usize {
    let mut bytes = json.iter();
    let mut quoted = false;
    let mut count = 0;
    while let Some(byte) = bytes.next() {
        match byte {
            b'\\' => {
                bytes.next();
            }
            b'"' => quoted = !quoted,
            b':' if !quoted => count += 1,
            _ => {}
        }
    }
    count
}

// Check the source manifest before stamping it and every JSON file before shipping.
pub(super) fn parse_json(path: &str, bytes: &[u8]) -> Result<(Value, String), String> {
    let data: Value = serde_json::from_slice(bytes).map_err(|e| format!("{path}: {e}"))?;
    let rendered = data.to_string();
    if members(bytes) != members(rendered.as_bytes()) {
        return Err(format!("{path} contains duplicate JSON keys"));
    }
    Ok((data, rendered))
}

pub(super) fn check(path: &str, text: &str) -> Result<(), String> {
    if matches!(path, "README.md" | LICENCE) {
        return Ok(());
    }
    // Inspect decoded strings too, so an escaped slash or dot cannot hide a link.
    let decoded;
    let text = if super::extension(path) == "json" {
        let (mut data, rendered) = parse_json(path, text.as_bytes())?;
        if path == MANIFEST {
            let Value::Object(fields) = &mut data else {
                return Err(format!("{path} must be an object"));
            };
            take_link(fields, "homepage")?;
            take_link(fields, "repository")?;
            if let Some(Value::Object(author)) = fields.get_mut("author") {
                take_link(author, "url")?;
            }
            decoded = data.to_string();
        } else {
            decoded = rendered;
        }
        &decoded
    } else {
        text
    };
    if let Some(link) = restricted(text) {
        return Err(format!(
            "{path} has a restricted directory link or reference: {link}"
        ));
    }
    Ok(())
}

fn restricted(text: &str) -> Option<&str> {
    if text.contains("//") {
        return Some("//");
    }
    let mut after_repository = false;
    text.split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '.' | '-'))
        .map(|word| word.trim_matches('.'))
        .filter(|word| !word.is_empty())
        .find(|word| {
            let lower = word.to_ascii_lowercase();
            let is_field = after_repository && lower == "field";
            after_repository = lower == "repository";
            if is_field
                || *word == LICENCE
                || matches!(
                    lower.as_str(),
                    "readme" | "readme.md" | "changelog" | "changelog.md" | "homepage"
                )
            {
                return true;
            }
            // Dotted words include local file names, abbreviations and version numbers.
            lower.rsplit_once('.').is_some_and(|(_, suffix)| {
                suffix.len() >= 2
                    && suffix.bytes().all(|b| b.is_ascii_alphabetic())
                    && !matches!(suffix, "md" | "txt" | "json" | "yaml" | "yml" | "py")
            })
        })
}
