// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! The Language Server Protocol shapes the server reads and writes: positions, diagnostics,
//! notifications and `file` URIs.

use std::path::{Component, PathBuf};

use crate::lint::{Finding, RuleRef};
use crate::mcp::{self, Json, object, text};
use crate::settings::Settings;

pub(super) fn number(n: usize) -> Json {
    Json::Number(n.to_string())
}

/// A position's line and character.
pub(super) fn position(json: &Json) -> Option<(usize, usize)> {
    let field = |key| match json.get(key)? {
        Json::Number(n) => n.parse().ok(),
        _ => None,
    };
    Some((field("line")?, field("character")?))
}

pub(super) fn to_diagnostic(
    (finding, start, end): &(Finding, usize, usize),
    settings: &Settings,
) -> Json {
    let severity = if settings.is_advisory(&finding.rule) {
        3
    } else {
        2
    };
    diagnostic(
        finding.line - 1,
        *start,
        *end,
        severity,
        Some(&finding.rule),
        &finding.message,
    )
}

pub(super) fn diagnostic(
    line: usize,
    start: usize,
    end: usize,
    severity: usize,
    rule: Option<&RuleRef>,
    message: &str,
) -> Json {
    let position = |character| {
        object(vec![
            ("line", number(line)),
            ("character", number(character)),
        ])
    };
    let mut members = vec![
        (
            "range",
            object(vec![("start", position(start)), ("end", position(end))]),
        ),
        ("severity", number(severity)),
        ("source", text("laconic-check")),
        ("message", text(message)),
    ];
    if let Some(rule) = rule {
        members.push(("code", text(rule.name())));
        // A project file's rule has no entry in the rule reference.
        if let Some(href) = rule.url() {
            members.push(("codeDescription", object(vec![("href", text(&href))])));
        }
    }
    object(members)
}

pub(super) fn notify(method: &str, params: Json) -> String {
    mcp::to_string(&object(vec![
        ("jsonrpc", text("2.0")),
        ("method", text(method)),
        ("params", params),
    ]))
}

pub(super) fn publish(uri: &str, diagnostics: Vec<Json>) -> String {
    notify(
        "textDocument/publishDiagnostics",
        object(vec![
            ("uri", text(uri)),
            ("diagnostics", Json::Array(diagnostics)),
        ]),
    )
}

/// The local path of a `file` URI with an empty or `localhost` authority; `None` for any
/// other, or for a path with a `..` part, which could name a folder outside the one it seems
/// to be in. On Windows, `/c%3A/x` is `C:/x`, its drive letter in capitals.
pub(super) fn file_path(uri: &str, windows: bool) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    if !rest.starts_with('/') {
        return None;
    }
    let mut bytes = Vec::with_capacity(rest.len());
    let mut raw = rest.bytes();
    while let Some(b) = raw.next() {
        if b == b'%' {
            let hex = [raw.next()?, raw.next()?];
            bytes.push(u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?);
        } else {
            bytes.push(b);
        }
    }
    let mut path = String::from_utf8(bytes).ok()?;
    if windows {
        // Only an absolute path from a drive's root: `C:x` is relative to C:'s current folder.
        let drive = path.strip_prefix('/')?;
        let [letter, b':', b'/', ..] = *drive.as_bytes() else {
            return None;
        };
        if !letter.is_ascii_alphabetic() {
            return None;
        }
        path = format!("{}{}", char::from(letter.to_ascii_uppercase()), &drive[1..]);
    }
    let path = PathBuf::from(path);
    (!path.components().any(|c| c == Component::ParentDir)).then_some(path)
}
