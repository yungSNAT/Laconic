// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `lint --sarif`: findings as a SARIF 2.1.0 log with the properties GitHub code scanning
//! reads.

use std::path::Path;

use std::rc::Rc;

use crate::lint::{Finding, ProjectRule, RULES, RULES_URL, RuleRef, SCOPE_NOTE};
use crate::mcp::{Json, object, text};
use crate::style_pages::{citation, relation};

/// A rule's level: advisory findings are notes and the rest warnings, since a finding is a
/// reason to look, not proof of a defect; `lint`'s exit status is the gate.
fn level(advisory: bool) -> Json {
    text(if advisory { "note" } else { "warning" })
}

fn message(s: &str) -> Json {
    object(vec![("text", text(s))])
}

/// The 0-based start and end of the character at a 1-based `column`, which `lint` counts in
/// characters, in the code units `width` gives each character. Past the line's end, a
/// character is one unit.
pub(crate) fn span(line: &str, column: usize, width: fn(char) -> usize) -> (usize, usize) {
    let mut units = line.chars().map(width).chain(std::iter::repeat(1));
    let start = units.by_ref().take(column.saturating_sub(1)).sum();
    (start, start + units.next().unwrap_or(1))
}

/// One finding in the file at `uri`, whose text on the finding's line is `line`, as a region
/// of the character at the finding. SARIF counts columns in UTF-16 code units by default;
/// `lint` counts characters. `project` is the project file's rules, which `log` lists after
/// the house rules. `advisory` is the finding's effective severity after any active profile.
pub fn result(
    uri: &str,
    finding: Finding,
    line: &str,
    project: &[Rc<ProjectRule>],
    advisory: bool,
) -> Json {
    let index = match &finding.rule {
        RuleRef::Builtin(id) => *id as usize,
        RuleRef::Project(rule) => {
            RULES.len()
                + project
                    .iter()
                    .position(|r| r.name == rule.name)
                    .unwrap_or(0)
        }
    };
    let (start, end) = span(line, finding.column, char::len_utf16);
    let (start, end) = (start + 1, end + 1);
    let number = |n: usize| Json::Number(n.to_string());
    let confidence = finding.rule.confidence().as_str();
    object(vec![
        ("ruleId", text(finding.rule.name())),
        ("ruleIndex", number(index)),
        ("level", level(advisory)),
        ("message", message(&finding.message)),
        (
            "properties",
            object(vec![
                ("severity", level(advisory)),
                ("confidence", text(confidence)),
            ]),
        ),
        (
            "locations",
            Json::Array(vec![object(vec![(
                "physicalLocation",
                object(vec![
                    ("artifactLocation", object(vec![("uri", text(uri))])),
                    (
                        "region",
                        object(vec![
                            ("startLine", number(finding.line)),
                            ("startColumn", number(start)),
                            ("endLine", number(finding.line)),
                            ("endColumn", number(end)),
                        ]),
                    ),
                ]),
            )])]),
        ),
    ])
}

/// A rule's help text: what it checks, the Style Manual sections behind it and its reference.
fn help(rule: &str, checks: &str, url: &str) -> String {
    let cited = citation(rule).map_or(String::new(), |c| format!(" {c}"));
    format!("{checks}{cited} See {url}")
}

/// A house rule's properties: its confidence and, for a rule with a Style Manual basis,
/// `sourceRelation`, `direct` when the cited section states the rule and `derived` when the
/// rule is house style with the section as background.
fn properties(rule: &str, confidence: &str) -> Vec<(&'static str, Json)> {
    let mut properties = vec![("confidence", text(confidence))];
    if let Some(relation) = relation(rule) {
        properties.push(("sourceRelation", text(relation.as_str())));
    }
    properties
}

/// The log of one `lint` run: every house rule and project rule, then `results`. `complete`
/// is false when a file could not be read.
pub fn log(results: Vec<Json>, complete: bool, project: &[Rc<ProjectRule>]) -> Json {
    let house = RULES.iter().map(|rule| {
        let url = format!("{RULES_URL}#{}", rule.name);
        object(vec![
            ("id", text(rule.name)),
            ("shortDescription", message(rule.checks)),
            ("fullDescription", message(rule.checks)),
            ("help", message(&help(rule.name, rule.checks, &url))),
            ("helpUri", text(&url)),
            (
                "defaultConfiguration",
                object(vec![("level", level(rule.advisory))]),
            ),
            (
                "properties",
                object(properties(rule.name, rule.confidence.as_str())),
            ),
        ])
    });
    let own = project.iter().map(|rule| {
        let description = rule.description();
        object(vec![
            ("id", text(&rule.name)),
            ("shortDescription", message(&description)),
            ("fullDescription", message(&description)),
            ("help", message(&description)),
            (
                "defaultConfiguration",
                object(vec![("level", level(false))]),
            ),
            ("properties", object(vec![("confidence", text("high"))])),
        ])
    });
    let rules = house.chain(own).collect();
    object(vec![
        (
            "$schema",
            text("https://json.schemastore.org/sarif-2.1.0.json"),
        ),
        ("version", text("2.1.0")),
        (
            "runs",
            Json::Array(vec![object(vec![
                (
                    "tool",
                    object(vec![(
                        "driver",
                        object(vec![
                            ("name", text("laconic-check")),
                            ("version", text(env!("CARGO_PKG_VERSION"))),
                            (
                                "informationUri",
                                text("https://github.com/yungSNAT/Laconic"),
                            ),
                            ("rules", Json::Array(rules)),
                        ]),
                    )]),
                ),
                (
                    "invocations",
                    Json::Array(vec![object(vec![(
                        "executionSuccessful",
                        Json::Bool(complete),
                    )])]),
                ),
                ("results", Json::Array(results)),
                ("properties", object(vec![("scope", text(SCOPE_NOTE))])),
            ])]),
        ),
    ])
}

/// A file's location as an absolute `file` URI, with `.`, `..` and symbolic links resolved,
/// so code scanning maps it to the same repository path from any directory; standard input
/// stays `-`. A path that cannot be resolved is written as given.
pub fn artifact_uri(path: &str) -> String {
    if path == "-" {
        return path.to_owned();
    }
    match std::fs::canonicalize(path) {
        Ok(full) => file_uri(&without_verbatim(&full.to_string_lossy())),
        Err(_) => file_uri(path),
    }
}

/// A Windows path without the verbatim prefix `canonicalize` gives it: `\\?\C:\...` is
/// `C:\...` and `\\?\UNC\server\share\...` is `\\server\share\...`.
fn without_verbatim(path: &str) -> String {
    match path.strip_prefix(r"\\?\") {
        Some(rest) => rest
            .strip_prefix(r"UNC\")
            .map_or_else(|| rest.to_owned(), |unc| format!(r"\\{unc}")),
        None => path.to_owned(),
    }
}

/// A path as a URI reference: a relative path stays relative and an absolute one becomes a
/// `file` URI. Characters outside RFC 3986's unreserved set and `/` are percent-encoded.
fn file_uri(path: &str) -> String {
    uri_of(path, cfg!(windows), Path::new(path).is_absolute())
}

/// `file_uri` for a path on Windows or elsewhere, which the system says is `absolute` or not.
fn uri_of(path: &str, windows: bool, absolute: bool) -> String {
    let slashed = if windows {
        path.replace('\\', "/")
    } else {
        path.to_owned()
    };
    let (prefix, rest) = if !absolute {
        ("", slashed.as_str())
    } else if !windows {
        ("file://", slashed.as_str())
    } else if slashed.starts_with("//") {
        // A UNC path, `\\server\share\...`.
        ("file:", slashed.as_str())
    } else {
        // `C:/...`: the drive's colon stays as it is.
        return format!("file:///{}{}", &slashed[..2], encode(&slashed[2..]));
    };
    format!("{prefix}{}", encode(rest))
}

fn encode(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_cites_the_style_manual_only_for_a_mapped_rule() {
        let mapped = help("em-dash", "Em dashes.", "https://x/#em-dash");
        assert!(mapped.starts_with(
            "Em dashes. Style Manual (derived house style: the section is background): Dashes: Em dash (https://www.stylemanual.gov.au/"
        ));
        assert!(mapped.ends_with(". See https://x/#em-dash"));
        assert!(
            help("time", "Times.", "u").starts_with(
                "Times. Style Manual (direct: the section states the rule): Dates and time: Use numerals for times of day ("
            )
        );
        assert_eq!(help("closer", "A closer.", "u"), "A closer. See u");
    }

    /// The SARIF text of a house rule's `properties`, with its confidence from the rule table.
    fn rendered_properties(name: &str) -> String {
        let confidence = RULES
            .iter()
            .find(|r| r.name == name)
            .map(|r| r.confidence.as_str())
            .unwrap_or("missing");
        crate::mcp::to_string(&object(properties(name, confidence)))
    }

    #[test]
    fn a_mapped_rule_says_whether_its_style_manual_section_states_it() {
        assert_eq!(
            rendered_properties("em-dash"),
            format!(
                r#"{{"confidence":"{}","sourceRelation":"derived"}}"#,
                RULES
                    .iter()
                    .find(|r| r.name == "em-dash")
                    .unwrap()
                    .confidence
                    .as_str()
            )
        );
        assert!(rendered_properties("date").ends_with(r#","sourceRelation":"direct"}"#));
        assert!(!rendered_properties("word-choice").contains("sourceRelation"));
        assert!(!rendered_properties("closer").contains("sourceRelation"));
    }

    #[test]
    fn the_log_carries_each_mapped_rules_relation() {
        let text = crate::mcp::to_string(&log(Vec::new(), true, &[]));
        let derived = rendered_properties("em-dash");
        assert!(text.contains(&format!(r#""properties":{derived}"#)));
        let plain = rendered_properties("word-choice");
        assert!(text.contains(&format!(r#""properties":{plain}"#)));
    }

    #[test]
    fn a_path_becomes_a_uri_reference() {
        assert_eq!(artifact_uri("-"), "-");
        assert_eq!(file_uri("docs/a b#1%.md"), "docs/a%20b%231%25.md");
        assert_eq!(file_uri("a:b.md"), "a%3Ab.md");
        assert_eq!(file_uri("caf\u{e9}.md"), "caf%C3%A9.md");
        assert_eq!(without_verbatim(r"\\?\C:\work\a.md"), r"C:\work\a.md");
        assert_eq!(
            without_verbatim(r"\\?\UNC\host\share\a.md"),
            r"\\host\share\a.md"
        );
        assert_eq!(without_verbatim("/work/a.md"), "/work/a.md");
        assert_eq!(uri_of(r"docs\a.md", true, false), "docs/a.md");
        assert_eq!(
            uri_of(r"C:\work\a b.md", true, true),
            "file:///C:/work/a%20b.md"
        );
        assert_eq!(
            uri_of(r"\\host\share\a.md", true, true),
            "file://host/share/a.md"
        );
        assert_eq!(uri_of(r"docs\a.md", false, false), "docs%5Ca.md");
        assert_eq!(uri_of("/work/a b.md", false, true), "file:///work/a%20b.md");
        // A path that cannot be resolved is written as given.
        assert_eq!(artifact_uri("no such/a.md"), "no%20such/a.md");
    }
}
