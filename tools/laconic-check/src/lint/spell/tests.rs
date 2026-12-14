// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use super::*;
use crate::lint::lint_all;

fn typos(text: &str) -> Vec<String> {
    lint_all(text)
        .into_iter()
        .filter(|f| f.rule.house().map(|r| r.name()) == Some("possible-typo"))
        .map(|f| format!("{}:{} {}", f.line, f.column, f.message))
        .collect()
}

#[test]
fn the_affix_rules_expand_the_entries() {
    let known = dictionary();
    for word in [
        "ledger",
        "ledgers",
        "received",
        "organisation",
        "colour",
        "unhappy",
        "rereads",
        "happiness",
        "company's",
    ] {
        assert!(known.contains(word), "{word}");
    }
    for word in ["ledgrs", "color", "organization", "Sydney"] {
        assert!(!known.contains(word), "{word}");
    }
}

#[test]
fn conditions_follow_hunspell() {
    let affix = |strip, add, test| Affix {
        strip,
        add,
        condition: condition(test),
    };
    assert_eq!(
        affix("y", "ies", "[^aeiou]y").suffixed("party").as_deref(),
        Some("parties")
    );
    assert_eq!(affix("y", "ies", "[^aeiou]y").suffixed("day"), None);
    assert_eq!(
        affix("", "es", "[sxzh]").suffixed("box").as_deref(),
        Some("boxes")
    );
    assert_eq!(affix("", "s", ".").suffixed("x").as_deref(), Some("xs"));
    assert_eq!(affix("", "able", "ee").suffixed("e"), None);
    assert_eq!(affix("", "re", ".").prefixed("do").as_deref(), Some("redo"));
    assert_eq!(affix("", "re", "ab").prefixed("a"), None);
}

#[test]
fn one_restored_or_swapped_letter_is_a_slip() {
    assert_eq!(correction("ledgrs").as_deref(), Some("ledgers"));
    assert_eq!(correction("amphibius").as_deref(), Some("amphibious"));
    assert_eq!(correction("liabilites").as_deref(), Some("liabilities"));
    assert_eq!(correction("invocie").as_deref(), Some("invoice"));
    assert_eq!(correction("payabel").as_deref(), Some("payable"));
}

#[test]
fn words_names_and_variants_pass() {
    for word in [
        // Words, short words and words with no single fix (including ambiguous 'sligh' -> sleigh/slight).
        "ledgers",
        "teh",
        "wierd",
        "sligh",
        // Not ASCII lower case.
        "Kogarah",
        "Teh",
        "café",
        // Listed misspellings, which `misspelling` reports.
        "recieved",
        "becuase",
        // US forms.
        "color",
        "center",
        "archeological",
        "traveled",
        // Compounds and known words with an ending or beginning added.
        "hotspot",
        "relocations",
        "unturned",
        "witchiest",
    ] {
        assert_eq!(correction(word), None, "{word}");
    }
}

#[test]
fn lint_reports_a_slip_used_once_in_lower_case() {
    assert_eq!(
        typos("The ledgrs were closed.\n"),
        ["1:5 'ledgrs' is not in the dictionary (advisory); did you mean 'ledgers'?"]
    );
    // A spelling used twice is deliberate, and a name or identifier is not a candidate.
    assert!(typos("The ledgrs and more ledgrs.\n").is_empty());
    assert!(typos("Ledgrs opened.\n").is_empty());
    for joined in [
        "ledgrs_v2",
        "ledgrs2",
        "ledgrs's",
        "x/ledgrs",
        "ledgrs.md",
        "`ledgrs`",
    ] {
        assert!(
            typos(&format!("See {joined} here.\n")).is_empty(),
            "{joined}"
        );
    }
    // Default lint leaves the opt-in rule off.
    assert!(crate::lint::lint("The ledgrs were closed.\n").is_empty());
}
