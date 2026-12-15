// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use crate::lint::lint;

/// Each finding of `rule` in `text` as its column, its message and the text of its fix.
fn found(rule: &str, text: &str) -> Vec<(usize, String, Option<String>)> {
    lint(text)
        .into_iter()
        .filter(|f| f.rule.name() == rule)
        .map(|f| (f.column, f.message, f.fix.map(|fix| fix.new)))
        .collect()
}

/// The fix each finding of `rule` offers, in order.
fn fixes(rule: &str, text: &str) -> Vec<String> {
    found(rule, text)
        .into_iter()
        .map(|(_, _, fix)| fix.unwrap_or_default())
        .collect()
}

fn clean(rule: &str, text: &str) {
    assert_eq!(found(rule, text), [], "{text}");
}

#[test]
fn misspellings_get_the_right_form_in_the_case_they_were_written() {
    assert_eq!(
        found("misspelling", "We recieved it. Seperate the files."),
        [
            (
                4,
                "'recieved': write 'received'".into(),
                Some("received".into())
            ),
            (
                17,
                "'seperate': write 'separate'".into(),
                Some("Separate".into())
            ),
        ]
    );
    assert_eq!(
        fixes(
            "misspelling",
            "They dont pay alot in febuary, and youre right."
        ),
        ["don't", "a lot", "February", "you're"]
    );
    assert_eq!(
        fixes("misspelling", "It\u{2019}s fine, but i\u{2019}m late."),
        ["I\u{2019}m"]
    );
    // A curly apostrophe is as right as a straight one, and a rare word is still a word.
    clean("misspelling", "I\u{2019}m sure. I'm sure.");
    clean(
        "misspelling",
        "The calender rolls press the paper under Article 6 quater.",
    );
}

#[test]
fn names_acronyms_and_identifiers_are_not_misspellings() {
    for text in [
        "The ADN course and the town of Wich are open.",
        "Set alot_value, re-recieve, recieve2 and docs/alot in the config.",
        "Open recieve.md and mail alot@example.com.",
        "Teh approved the proposal.",
        "I'm sure I've said it.",
        "Run `recieve` first.",
    ] {
        clean("misspelling", text);
    }
}

#[test]
fn a_lower_case_i_is_the_pronoun_only_before_a_verb() {
    assert_eq!(
        found("misspelling", "Then i think so."),
        [(6, "'i': the pronoun is 'I'".into(), Some("I".into()))]
    );
    for text in [
        "For each i in the list, where i is the index.",
        "See items (i) and (ii).",
        "Then i, the author, left.",
        "The value of i",
    ] {
        clean("misspelling", text);
    }
}

#[test]
fn a_repeated_word_is_flagged_once_with_the_first_kept() {
    assert_eq!(
        found(
            "repeated-word",
            "Send the the report to to the the the client."
        ),
        [
            (10, "'the the': repeated word".into(), Some("the".into())),
            (24, "'to to': repeated word".into(), Some("to".into())),
            (31, "'the the': repeated word".into(), Some("the".into())),
        ]
    );
    // Across a line wrap the finding stays and the fix, which would span 2 lines, goes.
    assert_eq!(
        found("repeated-word", "Send the\nthe report."),
        [(1, "'the the': repeated word".into(), None)]
    );
    assert_eq!(fixes("repeated-word", "It is a a start."), ["a"]);
}

#[test]
fn names_allowed_doubles_and_labels_are_not_repeated_words() {
    for text in [
        "The office in Wagga Wagga had had enough.",
        "I know that that is true, and it is very very good.",
        "Compare x x and the `the` the code names.",
        "The cat, the dog and the the-less title.",
        "Complete the check-in in the app, then pay her her share.",
        "A can can rust. What it is is late, and I told you you would win.",
        "Yes; the 'quoted' the rest.",
    ] {
        clean("repeated-word", text);
    }
}

#[test]
fn spacing_flags_gaps_and_misplaced_spaces_with_fixes() {
    assert_eq!(
        found(
            "spacing",
            "The return was lodged  late ,and paid . Then why ?"
        ),
        [
            (
                22,
                "2 spaces between words; write one".into(),
                Some(" ".into())
            ),
            (28, "space before ','".into(), Some(String::new())),
            (29, "no space after a comma".into(), Some(", ".into())),
            (38, "space before '.'".into(), Some(String::new())),
            (49, "space before '?'".into(), Some(String::new())),
        ]
    );
    assert_eq!(
        fixes("spacing", "It ended.   Then red,green and blue ; done."),
        [" ", ", ", ""]
    );
}

#[test]
fn comma_spacing_reads_a_long_word_in_linear_time() {
    // With a backward scan at every letter, 8 times as many letters took 64 times as long.
    let fastest = |len: usize| {
        let text = format!("{},and", "a".repeat(len));
        (0..3)
            .map(|_| {
                let start = std::time::Instant::now();
                let findings = found("spacing", &text);
                let elapsed = start.elapsed();
                assert_eq!(findings.len(), 1);
                assert_eq!(findings[0].0, len + 1);
                elapsed
            })
            .min()
            .unwrap()
    };
    let (small, large) = (fastest(2_000), fastest(16_000));
    assert!(large < small * 24, "spacing took {small:?} then {large:?}");
}

#[test]
fn layout_code_and_abbreviations_are_not_spacing_faults() {
    for text in [
        "| Name   | Value  |\n| --- | --- |\n| a      | b |",
        "1.  First item\n-   Second item",
        "fix(api,cli): handle *.{js,ts} input",
        "Separate codes with a ; or a , as needed.",
        "Total:      $5 and 12   months",
        "Use the .NET runtime, a ... pause and the :smile: sign.",
        "Run `a  b ,c` and plot (x,y) or 1,000 at a,b.",
        "It is !important and ends here",
        "A link [text](https://example.com/a,b) ends.",
    ] {
        clean("spacing", text);
    }
}

#[test]
fn grammar_slips_get_one_likely_fix() {
    let text = "He have signed, and they was told it could of been worse. It should had been \
                sent. Each of the directors are liable for a error in an book. Their going to \
                engage less clients, and your welcome. A hour later an user left an one-off \
                note, and your able to see it.";
    assert_eq!(
        fixes("grammar", text),
        [
            "He has",
            "they were",
            "could have",
            "should have been",
            "is",
            "an",
            "a",
            "They're",
            "fewer",
            "you're",
            "An",
            "a",
            "a",
            "you're",
        ]
    );
    assert_eq!(
        found("grammar", "Neither of those options were a apple.")[0],
        (
            26,
            "'Neither of those options were': write 'was' (advisory)".into(),
            Some("was".into())
        )
    );
    assert_eq!(
        found("grammar", "We ran a IT audit; she do the rest.")
            .into_iter()
            .map(|f| f.1)
            .collect::<Vec<_>>(),
        [
            "'a IT': write 'an' (advisory)",
            "'she do': write 'she does' (advisory)"
        ]
    );
}

#[test]
fn forms_that_are_right_are_not_grammar_slips() {
    for text in [
        "What does it do if it were to fail? We could of course defer it.",
        "If he were rich and she were poor, they have a plan.",
        "Their working papers and your welcome letter are in the file.",
        "Plan A is ready. In May of 2026 the might of the firm grew.",
        "IT are responsible, and the one who called you was Tom.",
        "A user asked for a one-off review, a European tour and an hour of advice.",
        "Take a or b, where a equals 5, from an MP, an honest heir and an HTML page.",
        "Which one of the options are you taking? Each of the options is fine.",
        "Each of the sheep are fed. All but one of these items were sold.",
        "An EU survey set a A$50 million threshold.",
        "We have less time, less staff turnover and your going rate.",
        "She should `x` of it, and they could has `y` been.",
        "The a (b) note and an x-ray, an sql file and an mp.",
        "An Nguyen said it would have been fine. That is a",
        "Your welcome was warm.",
        "The trustee and she are liable. Both you and he have to sign.",
        "An onerous contract and an Euler path.",
        "Thank you for your welcome. Thanks for your welcome to the team.",
    ] {
        clean("grammar", text);
    }
}

#[test]
fn wordy_phrases_get_the_plain_form_longest_first() {
    assert_eq!(
        found(
            "wordy-phrase",
            "Due to the fact that it closed, we made a decision on the end result."
        ),
        [
            (
                1,
                "'due to the fact that': 'because' says the same (advisory)".into(),
                Some("Because".into())
            ),
            (
                36,
                "'made a decision': 'decided' says the same (advisory)".into(),
                Some("decided".into())
            ),
            (
                59,
                "'end result': 'result' says the same (advisory)".into(),
                Some("result".into())
            ),
        ]
    );
    assert_eq!(
        fixes(
            "wordy-phrase",
            "Quote the ABN number in close proximity to the PIN number."
        ),
        ["ABN", "near", "PIN"]
    );
}

#[test]
fn near_misses_are_not_wordy_phrases() {
    for text in [
        "The fact that it closed came up, and the end-result held.",
        "Due to `the` fact that it went, due to the",
        "In order to close the file prior to the meeting, ask.",
        "The prior, to be fair, agreed in close quarters.",
    ] {
        clean("wordy-phrase", text);
    }
    assert_eq!(
        fixes("wordy-phrase", "It sat in close proximity."),
        ["proximity"]
    );
}
