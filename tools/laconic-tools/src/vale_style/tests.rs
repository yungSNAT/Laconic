// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use super::*;
use std::collections::BTreeSet;

use laconic_check::lint::lint;

use crate::root;

/// `lint` rules with no Vale rule, and why; `vale/README.md` gives each reason.
const NOT_GENERATED: &[(&str, &str)] = &[
    (
        "misspelling",
        "exempts names, acronyms and identifiers by the characters around each word",
    ),
    (
        "repeated-word",
        "exempts names and compounds by the case and hyphen around the pair",
    ),
    (
        "possible-typo",
        "needs a dictionary and counts each word's uses across the document",
    ),
    (
        "spacing",
        "tells layout from prose: table rows, list markers and aligned values",
    ),
    ("grammar", "reads the clause around each slip"),
    ("wordy-phrase", "no Vale rule has been written for it"),
    (
        "serial-comma",
        "telling a list from joined clauses needs lint's clause analysis",
    ),
    (
        "clause-dashes",
        "counts dashes across the sentences of a paragraph",
    ),
    (
        "hyphen-consistency",
        "compares every compound in the document",
    ),
    ("weekday", "needs the calendar"),
    (
        "acronym-before-definition",
        "compares uses and definitions across the document",
    ),
    (
        "unglossed-term",
        "checks whether each unfamiliar acronym is glossed earlier in the document",
    ),
    ("bold-label", "counts consecutive list items"),
    (
        "ai-vocabulary",
        "checks the words after each phrase and the rest of its sentence for literal uses",
    ),
    (
        "signposting",
        "compares the openings of the document's paragraphs",
    ),
    (
        "unanchored-magnitude",
        "checks the surrounding sentence for citations, denominators, links or timeframes",
    ),
    (
        "unattributed-superlative",
        "checks the surrounding sentence for a baseline or named source",
    ),
    (
        "unnamed-evidence",
        "checks the surrounding sentence for a named source or citation",
    ),
    (
        "ai-placeholder",
        "opt-in prose rule that skips inline code and fenced blocks",
    ),
    (
        "chat-filler",
        "opt-in chat-profile rule targeting architectural plan filler",
    ),
    (
        "broken-anchor",
        "it compares link fragments and reference labels with the whole document's headings and definitions",
    ),
    (
        "broken-link",
        "it reads the files a link names, which Vale cannot",
    ),
    (
        "reference-shape",
        "computes ISBN-10 and ISBN-13 checksums and validates arXiv epochs and digit counts",
    ),
    (
        "unused-suppression",
        "Vale has its own comments for turning rules off",
    ),
];

fn fixture(name: &str) -> String {
    let path = root().join("vale/tests").join(name);
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .replace("\r\n", "\n")
}

/// The `lint` rule a generated Vale rule follows: its file name, less any suffix after the
/// rule's own name.
fn lint_rule(vale_rule: &str) -> &'static str {
    RULES
        .iter()
        .map(|r| r.name)
        .filter(|name| vale_rule.starts_with(name))
        .max_by_key(|name| name.len())
        .unwrap_or_else(|| panic!("'{vale_rule}' follows no lint rule"))
}

#[test]
fn the_repository_style_matches_the_rule_table() {
    assert_eq!(
        run(&root(), true),
        Ok(format!("{STYLE_DIR} matches lint's rule table"))
    );
}

#[test]
fn each_lint_rule_is_generated_or_listed_with_a_reason_and_documented() {
    let generated: BTreeSet<&str> = rules().iter().map(|(n, _)| lint_rule(n)).collect();
    let listed: BTreeSet<&str> = NOT_GENERATED.iter().map(|(n, _)| *n).collect();
    assert!(generated.is_disjoint(&listed), "{generated:?} {listed:?}");
    let every: BTreeSet<&str> = RULES.iter().map(|r| r.name).collect();
    assert_eq!(
        &generated | &listed,
        every,
        "a rule is neither generated nor listed"
    );
    let readme = fs::read_to_string(root().join("vale/README.md")).unwrap();
    for name in &every {
        assert!(
            readme.contains(&format!("`{name}`")),
            "vale/README.md: {name}"
        );
    }
}

/// The expected Vale output for `faults.md`, which the `vale-style` workflow compares with
/// Vale's own, as (line, `lint` rule) pairs.
fn vale_expected() -> BTreeSet<(usize, &'static str)> {
    fixture("faults.expected")
        .lines()
        .map(|line| {
            let mut fields = line.splitn(5, ':');
            let (Some("faults.md"), Some(number), Some(_), Some(check)) =
                (fields.next(), fields.next(), fields.next(), fields.next())
            else {
                panic!("not a Vale line: {line}");
            };
            let rule = check
                .strip_prefix("Laconic.")
                .unwrap_or_else(|| panic!("not a Laconic rule: {line}"));
            (number.parse().unwrap(), lint_rule(rule))
        })
        .collect()
}

#[test]
fn vale_flags_the_lines_and_rules_lint_flags_in_the_fixtures() {
    assert_eq!(lint(&fixture("clean.md")), []);
    let listed: Vec<&str> = NOT_GENERATED.iter().map(|(n, _)| *n).collect();
    let findings = lint(&fixture("faults.md"));
    let from_lint: BTreeSet<(usize, &str)> = findings
        .iter()
        .map(|f| (f.line, f.rule.name()))
        .filter(|(_, rule)| !listed.contains(rule))
        .collect();
    assert_eq!(from_lint, vale_expected());
    // Every generated rule is exercised.
    let exercised: BTreeSet<&str> = from_lint.iter().map(|(_, rule)| *rule).collect();
    let generated: BTreeSet<&str> = rules().iter().map(|(n, _)| lint_rule(n)).collect();
    assert_eq!(exercised, generated);
}

#[test]
fn literals_escape_regex_syntax_and_match_either_apostrophe() {
    assert_eq!(literal("bottom line:"), r"bottom\s+line:");
    assert_eq!(literal("it's (a.b)"), r"it['’]s\s+\(a\.b\)");
    assert_eq!(
        phrases(&["in short:", "deep dive"]),
        r"(?:\bin\s+short:|\bdeep\s+dive\b)"
    );
}

#[test]
fn yaml_quotes_double_a_single_quote() {
    assert_eq!(quote("it's"), "'it''s'");
}

#[test]
fn writing_reports_stale_rules_and_refuses_strays() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("laconic-vale-{}", std::process::id()));
    let style = dir.join(STYLE_DIR);
    assert!(run(&dir, true).unwrap_err().contains("differs"));
    assert!(run(&dir, false).unwrap().contains(": wrote "));
    assert!(run(&dir, true).is_ok());
    fs::write(style.join("em-dash.yml"), "changed").unwrap();
    assert!(run(&dir, true).unwrap_err().contains("(em-dash)"));
    assert!(run(&dir, false).unwrap().contains(": wrote 1 of "));
    // A Windows checkout's CRLF endings are not a difference.
    let crlf = fs::read_to_string(style.join("em-dash.yml"))
        .unwrap()
        .replace('\n', "\r\n");
    fs::write(style.join("em-dash.yml"), crlf).unwrap();
    assert!(run(&dir, true).is_ok());
    // Vale loads rules from subfolders too.
    fs::create_dir_all(style.join("Extra")).unwrap();
    fs::write(style.join("Extra/extra.yml"), "").unwrap();
    assert!(run(&dir, true).unwrap_err().contains("extra.yml"));
    fs::remove_dir_all(style.join("Extra")).unwrap();
    fs::write(style.join("Old.yml"), "").unwrap();
    assert!(run(&dir, false).unwrap_err().contains("Old.yml"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn date_rule_skips_hyphenated_paths_and_decimal_versions() {
    let yaml = fs::read_to_string(root().join(STYLE_DIR).join("date.yml")).unwrap();
    assert!(yaml.contains(r"(?<![/\w.-])"));
    assert!(yaml.contains(r"(?![/\w-]|\.\w)"));
}
