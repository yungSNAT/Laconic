// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use super::*;
use crate::lint::{RuleId, lint_in};

fn rule(name: &str, phrases: &[(&str, Option<&str>)]) -> Rc<ProjectRule> {
    Rc::new(ProjectRule {
        name: format!("project/{name}"),
        phrases: phrases
            .iter()
            .map(|(text, replacement)| Phrase {
                text: (*text).into(),
                replacement: replacement.map(Into::into),
            })
            .collect(),
    })
}

/// Each project finding as (line, column, rule, message).
fn found(text: &str, rules: &[Rc<ProjectRule>]) -> Vec<(usize, usize, String, String)> {
    lint_in(text, rules, false, None)
        .0
        .into_iter()
        .filter(|f| matches!(f.rule, RuleRef::Project(_)))
        .map(|f| (f.line, f.column, f.rule.name().to_owned(), f.message))
        .collect()
}

#[test]
fn a_lower_case_phrase_matches_any_case_and_a_capital_only_as_written() {
    let rules = [
        rule("plain", &[("utilise", Some("use"))]),
        rule("names", &[("Javascript", Some("JavaScript"))]),
    ];
    let text = "We utilise it. UTILISE it. Utilise Javascript, javascript and JavaScript.";
    assert_eq!(
        found(text, &rules),
        [
            (
                1,
                4,
                "project/plain".into(),
                "'utilise': the project file prefers 'use'".into()
            ),
            (
                1,
                16,
                "project/plain".into(),
                "'UTILISE': the project file prefers 'use'".into()
            ),
            (
                1,
                28,
                "project/plain".into(),
                "'Utilise': the project file prefers 'use'".into()
            ),
            (
                1,
                36,
                "project/names".into(),
                "'Javascript': the project file prefers 'JavaScript'".into()
            ),
        ]
    );
}

#[test]
fn a_match_written_as_its_replacement_is_not_a_finding() {
    let rules = [rule("names", &[("github", Some("GitHub"))])];
    let columns: Vec<usize> = found("GitHub, github and GITHUB.", &rules)
        .iter()
        .map(|f| f.1)
        .collect();
    assert_eq!(columns, [9, 20]);
}

#[test]
fn phrases_are_whole_words_and_hyphens_join_words() {
    let rules = [
        rule("plain", &[("utilise", Some("use"))]),
        rule("mail", &[("e-mail", Some("email"))]),
    ];
    let text = "We utilised it, re-utilise it, utilise-ready, e-mail and e-mailed.";
    let columns: Vec<usize> = found(text, &rules).iter().map(|f| f.1).collect();
    assert_eq!(columns, [47]);
}

#[test]
fn an_apostrophe_inside_a_word_joins_it_and_one_at_its_end_does_not() {
    let rules = [rule("short", &[("it", None), ("s", None), ("users", None)])];
    let text = "It's fine, it\u{2019}s fine, the users' logs, and it ends.";
    let columns: Vec<usize> = found(text, &rules).iter().map(|f| f.1).collect();
    assert_eq!(columns, [27, 44]);
}

#[test]
fn a_banned_phrase_matches_across_a_line_wrap_and_either_apostrophe() {
    let rules = [rule(
        "filler",
        &[("going forward", None), ("it's worth", None)],
    )];
    let text = "We will keep going\nforward. It\u{2019}s worth it, and going  forward too.";
    assert_eq!(
        found(text, &rules),
        [
            (
                1,
                14,
                "project/filler".into(),
                "'going forward': the project file bans this phrase".into()
            ),
            (
                2,
                10,
                "project/filler".into(),
                "'It\u{2019}s worth': the project file bans this phrase".into()
            ),
            (
                2,
                29,
                "project/filler".into(),
                "'going  forward': the project file bans this phrase".into()
            ),
        ]
    );
}

#[test]
fn code_urls_and_quotations_never_match() {
    let rules = [rule("plain", &[("utilise", Some("use"))])];
    let text = "Run `utilise` at https://e.com/utilise and say 'utilise this' once.\n\n\
                ```\nutilise\n```";
    assert_eq!(found(text, &rules), []);
}

#[test]
fn a_suppression_names_a_project_rule_and_an_unknown_one_is_reported() {
    let rules = [rule("plain", &[("utilise", Some("use"))])];
    let text = "<!-- laconic-check-disable-next-line project/plain -->\nWe utilise it.\n\n\
                <!-- laconic-check-disable-next-line project/other -->\nWe utilise it.\n";
    let (findings, suppressed) = lint_in(text, &rules, false, None);
    assert_eq!(suppressed, 1);
    let named: Vec<(usize, &str)> = findings.iter().map(|f| (f.line, f.rule.name())).collect();
    assert_eq!(
        named,
        [(4, "unused-suppression"), (5, "project/plain")],
        "{findings:?}"
    );
    assert!(
        findings[0]
            .message
            .starts_with("'project/other' is not a rule")
    );
    assert!(!findings[1].rule.advisory());
    assert_eq!(findings[1].rule.url(), None);
    assert!(findings[1].rule != RuleId::UsSpelling);
}

#[test]
fn without_project_rules_the_house_rules_are_unchanged() {
    let text = "We utilise the color.";
    assert_eq!(lint_in(text, &[], false, None).0, crate::lint::lint(text));
    let with = lint_in(
        text,
        &[rule("plain", &[("utilise", Some("use"))])],
        false,
        None,
    )
    .0;
    assert_eq!(with.len(), 2);
    assert_eq!(with[0].rule, RuleId::UsSpelling);
    assert_eq!(with[1].rule.name(), "project/plain");
}

#[test]
fn the_description_lists_each_phrase() {
    let r = rule(
        "plain",
        &[("utilise", Some("use")), ("going forward", None)],
    );
    assert_eq!(
        r.description(),
        "The project file's rule for 'utilise' (write 'use'), 'going forward' (banned)."
    );
}

#[test]
fn phrase_index_groups_case_variants_but_separates_unrelated_initials() {
    // A constant key preserves the findings but makes every word scan every phrase.
    assert_eq!(first_key('A'), first_key('a'));
    assert_eq!(first_key('É'), first_key('é'));
    assert_ne!(first_key('a'), first_key('b'));
    assert_ne!(first_key('e'), first_key('é'));
}

#[test]
fn multi_rule_shared_first_char_unicode_and_empty_inputs_preserve_order() {
    let rules = [
        rule("empty", &[("", Some("nope"))]),
        rule(
            "first",
            &[
                ("utilise", Some("use")),
                ("Utilise", Some("Use")),
                ("util", None),
            ],
        ),
        rule(
            "second",
            &[
                ("utilise", Some("apply")),
                ("école", Some("school")),
                ("İstanbul", Some("Istanbul")),
                ("index", None),
                ("Σ", Some("sigma")),
            ],
        ),
    ];
    // Punctuation-only and empty paragraphs produce no findings.
    assert_eq!(found("", &rules), []);
    assert_eq!(found("... --- !", &rules), []);
    // Shared first char keeps exact rule/phrase evaluation order and handles Unicode folding.
    let text = "Utilise util École école İstanbul istanbul index \u{0130}ndex σ Σ.";
    let got = found(text, &rules);
    let expected_naive = |s: &str| {
        let chars: Vec<char> = s.chars().collect();
        let mut out = Vec::new();
        for start in 0..chars.len() {
            if !chars[start].is_alphanumeric() || (start > 0 && is_word_char(&chars, start - 1)) {
                continue;
            }
            for r in &rules {
                for p in &r.phrases {
                    let exact = p.text.chars().any(char::is_uppercase);
                    let Some(end) = match_phrase(&chars, start, p.text.chars(), exact, false, true)
                    else {
                        continue;
                    };
                    let word: String = chars[start..end].iter().collect();
                    let msg = match &p.replacement {
                        Some(rep) if *rep == word => continue,
                        Some(rep) => format!("'{word}': the project file prefers '{rep}'"),
                        None => format!("'{word}': the project file bans this phrase"),
                    };
                    out.push((1, start + 1, r.name.clone(), msg));
                }
            }
        }
        out
    };
    assert_eq!(got, expected_naive(text));
    // Verify order directly on the shared-first-char word `Utilise`.
    let at_one: Vec<&str> = got
        .iter()
        .filter(|f| f.1 == 1)
        .map(|f| f.2.as_str())
        .collect();
    assert_eq!(at_one, ["project/first", "project/first", "project/second"]);
}
