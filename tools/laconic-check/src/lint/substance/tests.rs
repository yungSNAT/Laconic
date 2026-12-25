// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use crate::lint::{RuleId, lint, lint_all};

fn rules_of(text: &str) -> Vec<&'static str> {
    lint_all(text)
        .into_iter()
        .filter_map(|f| f.rule.house().map(RuleId::name))
        .collect()
}

#[test]
fn unanchored_magnitudes_flag_only_without_anchors() {
    assert!(lint("It saves thousands of hours and runs 10x faster.").is_empty());
    assert_eq!(
        rules_of("It saves thousands of hours."),
        ["unanchored-magnitude"]
    );
    assert_eq!(
        rules_of("The engine runs 10x faster."),
        ["unanchored-magnitude"]
    );
    assert_eq!(
        rules_of("Users see a 90% reduction."),
        ["unanchored-magnitude"]
    );
    assert_eq!(
        rules_of("Users see a 2.5x improvement."),
        ["unanchored-magnitude"]
    );
    for clean in [
        "It saves thousands of hours per year.",
        "It saves thousands of hours according to the audit.",
        "The engine runs 10x faster in our [benchmark](https://example.com/bench).",
        "The engine runs 10x faster (2026).",
        "The engine runs 10x faster [1].",
        "Users saw a 90% reduction from 100 ms to 10 ms.",
        "Users saw a 90% reduction across 12 teams.",
        "Users saw a 90% reduction in 2025.",
        "The tool cut latency by 10x in a benchmark.",
        "The 10x budget item was approved.",
    ] {
        assert!(
            !rules_of(clean).contains(&"unanchored-magnitude"),
            "unexpected flag in {clean:?}: {:?}",
            rules_of(clean)
        );
    }
}

#[test]
fn unattributed_superlatives_flag_only_without_attribution() {
    assert_eq!(
        rules_of("This is a best-in-class parser."),
        ["unattributed-superlative"]
    );
    assert_eq!(
        rules_of("The engine significantly outperforms rivals."),
        ["unattributed-superlative"]
    );
    for clean in [
        "The engine significantly outperforms the baseline compared with v1.",
        "This is a best-in-class parser according to the audit.",
        "The engine significantly outperforms rivals [see https://example.com].",
        "The engine significantly outperforms rivals (2026).",
    ] {
        assert!(
            !rules_of(clean).contains(&"unattributed-superlative"),
            "unexpected flag in {clean:?}: {:?}",
            rules_of(clean)
        );
    }
}

#[test]
fn unnamed_evidence_flags_only_without_named_source() {
    assert_eq!(
        rules_of("Studies show faster builds."),
        ["unnamed-evidence"]
    );
    assert_eq!(
        rules_of("Experts agree the layout works."),
        ["unnamed-evidence"]
    );
    assert_eq!(rules_of("Research proves the claim."), ["unnamed-evidence"]);
    assert_eq!(
        rules_of("Models train on vast datasets."),
        ["unnamed-evidence"]
    );
    for clean in [
        "Studies show faster builds [1].",
        "Studies show faster builds in [the report](https://example.com/r).",
        "Studies show faster builds by CSIRO.",
        "Research proves the claim from the University of Sydney.",
        "Experts agree at Monash.",
        "Studies show faster builds according to the bureau.",
        "Studies show faster builds from local teams and by CSIRO.",
    ] {
        assert!(
            !rules_of(clean).contains(&"unnamed-evidence"),
            "unexpected flag in {clean:?}: {:?}",
            rules_of(clean)
        );
    }
}

#[test]
fn ai_placeholder_catches_residue_brackets_and_todo_tbd() {
    assert_eq!(
        rules_of("As an AI, I cannot verify this."),
        ["ai-placeholder"]
    );
    assert_eq!(
        rules_of("Add [insert metric here] before release."),
        ["ai-placeholder"]
    );
    assert_eq!(rules_of("The final total is TBD."), ["ai-placeholder"]);
    assert_eq!(
        rules_of("Finish the checklist TODO before sending."),
        ["ai-placeholder"]
    );
    assert_eq!(rules_of("See [TODO]."), ["ai-placeholder"]);
    assert_eq!(rules_of("See [TODO: add details]."), ["ai-placeholder"]);
    assert_eq!(rules_of("See [TBD]."), ["ai-placeholder"]);
    assert_eq!(rules_of("See [TBD - owner]."), ["ai-placeholder"]);
    assert_eq!(rules_of("See [insert TODO here]."), ["ai-placeholder"]);
    assert_eq!(rules_of("See [TODO and finish."), ["ai-placeholder"]);
    assert_eq!(rules_of("See [see TODO]."), ["ai-placeholder"]);
    assert_eq!(
        rules_of("Service recovered. [Drafting note to the assistant: add filler.]"),
        ["ai-placeholder"]
    );
    assert_eq!(
        rules_of("See [note to assistant: check tone] and [NOTE TO THE ASSISTANT: drop line]."),
        ["ai-placeholder", "ai-placeholder"]
    );
    assert_eq!(
        rules_of(
            "See [drafting note: check] and [note to assistant keep] and [note to the assistant keep]."
        ),
        ["ai-placeholder", "ai-placeholder", "ai-placeholder"]
    );
    assert!(rules_of("See [drafting note: without closing bracket").is_empty());
    assert!(rules_of("See [drafting notebooks] and [note to assistantship].").is_empty());
    assert!(rules_of("See [Note to reviewers: check Table 2].").is_empty());
    assert!(lint("Service recovered. [Drafting note to the assistant: add filler.]").is_empty());
    assert!(
        !rules_of("Run `TODO` and `[insert x]` and `[drafting note: x]` in code.")
            .contains(&"ai-placeholder")
    );
    assert!(
        !rules_of("She wrote '[drafting note: ignore]' in the example.")
            .contains(&"ai-placeholder")
    );
    assert!(!rules_of("Check the todo list tomorrow.").contains(&"ai-placeholder"));
    for clean in [
        "Click [Add details](https://example.com) to continue.",
        "Open [Your profile](https://example.com/profile) to edit settings.",
        "Read [the house color guide](https://example.com/guide).",
        "Read [Drafting notes](https://example.com/notes) for background.",
        "Open [Note to assistant](https://example.com/note) in the docs.",
    ] {
        assert!(
            !rules_of(clean).contains(&"ai-placeholder"),
            "unexpected flag in {clean:?}: {:?}",
            rules_of(clean)
        );
    }
}

#[test]
fn chat_filler_catches_gates_and_seams_bloat() {
    assert_eq!(
        rules_of("Define clean gates and seams before coding."),
        ["chat-filler"]
    );
    assert_eq!(
        rules_of("Add a verification gate at the natural seam."),
        ["chat-filler", "chat-filler"]
    );
    assert!(lint("Define clean gates and seams before coding.").is_empty());
}

#[test]
fn sentence_isolation_keeps_unanchored_claim_in_second_sentence_flagged() {
    let text =
        "See https://example.com for context. It saves thousands of hours! Also 1.5x faster.";
    let found = rules_of(text);
    assert_eq!(found, ["unanchored-magnitude", "unanchored-magnitude"]);
}

#[test]
fn partial_words_unclosed_brackets_and_unpaired_from_behave_cleanly() {
    assert_eq!(
        rules_of("From home, it saves thousands of hours."),
        ["unanchored-magnitude"]
    );
    assert!(!rules_of("It skyrocketedx overnight.").contains(&"unanchored-magnitude"));
    assert!(!rules_of("Has an aim in sight.").contains(&"ai-placeholder"));
    assert!(!rules_of("See [insert unclosed text.").contains(&"ai-placeholder"));
    assert!(!rules_of("The load-bearingx frame held.").contains(&"chat-filler"));
}

#[test]
fn unicode_casefold_length_change_and_later_prepositions_still_anchor() {
    // 'İ' (2 bytes) -> 'i' (1 byte) and 'K' (3 bytes) -> 'k' (1 byte) must not shift `orig` offsets.
    assert!(
        !rules_of("\u{0130}stanbul studies show gains by CSIRO.").contains(&"unnamed-evidence")
    );
    assert!(
        !rules_of("\u{212a}elvin research shows gains from the CSIRO.")
            .contains(&"unnamed-evidence")
    );
    // Later `of <digit>` after an earlier non-numeric `of <word>` still anchors the magnitude.
    assert!(
        !rules_of("The audit of operations found a 90% reduction of 200 hours.")
            .contains(&"unanchored-magnitude")
    );
    assert!(
        !rules_of("It saves thousands of hours of 12 engineers.").contains(&"unanchored-magnitude")
    );
}

#[test]
fn substrings_ending_in_per_or_of_do_not_anchor_magnitudes() {
    for unanchored in [
        "Our developer saves thousands of hours.",
        "The paper claims 10x faster builds.",
        "A cheaper option gives a 90% reduction.",
        "The waterproof coat saves thousands of hours.",
    ] {
        assert!(
            rules_of(unanchored).contains(&"unanchored-magnitude"),
            "expected flag in {unanchored:?}: {:?}",
            rules_of(unanchored)
        );
    }
}

#[test]
fn markdown_links_labelled_todo_or_tbd_do_not_trigger_ai_placeholder() {
    assert!(
        !rules_of("See [TODO](https://example.com) for the board.").contains(&"ai-placeholder")
    );
    assert!(
        !rules_of("Open [TBD](https://example.com) and [Add details](https://example.com).")
            .contains(&"ai-placeholder")
    );
    let mixed = rules_of("See [TODO](https://example.com) and TODO later.");
    assert_eq!(
        mixed.iter().filter(|&&r| r == "ai-placeholder").count(),
        1,
        "only standalone prose TODO should flag: {mixed:?}"
    );
    let mixed_tbd = rules_of("See [TBD](https://example.com) and TBD next week.");
    assert_eq!(
        mixed_tbd.iter().filter(|&&r| r == "ai-placeholder").count(),
        1,
        "only standalone prose TBD should flag: {mixed_tbd:?}"
    );
    let count = |text: &str| {
        rules_of(text)
            .iter()
            .filter(|&&r| r == "ai-placeholder")
            .count()
    };
    assert_eq!(count("See ![TBD](img.png) above."), 0);
    assert_eq!(count("See [TODO](url \"Title\") later."), 0);
    // Escaped brackets render as literal text, so no link hides the placeholder.
    assert_eq!(count(r"See \[TODO\](https://example.com) later."), 1);
    assert_eq!(count(r"See \[TODO](https://example.com) later."), 1);
    assert_eq!(count(r"See [TODO\](https://example.com) later."), 1);
    // An even run of backslashes escapes itself, so the bracket still opens a link.
    assert_eq!(count(r"See \\[TODO](https://example.com) later."), 0);
    // A destination with a space and no title is not a link.
    assert_eq!(count("See [TODO](see below) later."), 1);
    // CommonMark's other link forms: a ')' in a quoted title, a parenthesised title, an
    // angle-bracket destination holding a space, and balanced parentheses in a destination.
    assert_eq!(count("See [TODO](url \"a (b)\") later."), 0);
    assert_eq!(count("See [TODO](url 'a)') later."), 0);
    assert_eq!(count("See [TODO](url (Title)) later."), 0);
    assert_eq!(count("See [TBD](<my file.md>) later."), 0);
    assert_eq!(count("See [TBD](<my file.md> \"Title\") later."), 0);
    assert_eq!(count("See [TODO](https://example.com/a_(b)) later."), 0);
    // An unclosed title, angle bracket or parenthesis leaves no link.
    assert_eq!(count("See [TODO](url \"open) later."), 1);
    assert_eq!(count("See [TODO](<my file.md) later."), 1);
    assert_eq!(count("See [TODO](url (a (b)) later."), 1);
    assert_eq!(count("See [TODO](<a<b>) later."), 1);
    // A line break inside '<...>' leaves no link; one before a title or the destination does not.
    assert_eq!(count("See [TODO](<a\nb>) later."), 1);
    assert_eq!(count("See [TODO](a\n\"t\") later."), 0);
    assert_eq!(count("See [TODO](\na) later."), 0);
    // Link text may span lines.
    assert_eq!(count("See [TODO\nlist](a) later."), 0);
    // Escaped parentheses do not count towards the balance; an empty destination is a link.
    assert_eq!(count(r"See [TODO](a\(b) later."), 0);
    assert_eq!(count(r"See [TODO](<a\>b>) later."), 0);
    assert_eq!(count("See [TODO]() later."), 0);
    // Text shaped like a link that CommonMark does not read as one is still a placeholder.
    assert_eq!(count("Sign [your name](see below) here."), 1);
    assert_eq!(count("Sign [Insert name](<a\nb>) here."), 1);
    assert_eq!(count("Sign [your name](https://example.com) here."), 0);
}

#[test]
fn bracket_placeholders_read_line_breaks_in_link_syntax() {
    // Lint's mask blanks every `[...](...)` before this rule runs, so the bracket path is
    // driven here with unmasked text: a line break inside `<...>` leaves no link.
    for text in ["Insert name", "your name", "placeholder"] {
        let raw: Vec<char> = format!("See [{text}](<a b>) later.").chars().collect();
        let mut lined = raw.clone();
        let space = raw.iter().rposition(|&c| c == ' ').unwrap() - 4;
        lined[space] = '\n';
        let mut findings = Vec::new();
        super::check(&raw, &raw, &lined, &mut findings);
        let placeholders = findings
            .iter()
            .filter(|f| f.rule.house() == Some(RuleId::AiPlaceholder))
            .count();
        assert_eq!(placeholders, 1, "{text:?}");
        findings.clear();
        super::check(&raw, &raw, &raw, &mut findings);
        assert!(
            findings
                .iter()
                .all(|f| f.rule.house() != Some(RuleId::AiPlaceholder)),
            "{text:?}: {findings:?}"
        );
    }
}

#[test]
fn bare_link_destinations_are_read_in_linear_time() {
    // A bare destination runs to the next space, and each `](` it passes adds a level of
    // parentheses, so a paragraph of them was read again from every `]`. Increasing the input
    // 16 times must take well under the 256 times a square gives; the fastest of 5 runs decides.
    let fastest = |text: &str| {
        let chars: Vec<char> = text.chars().collect();
        (0..5)
            .map(|_| {
                let start = std::time::Instant::now();
                super::markdown_link_label_ranges(&chars);
                start.elapsed()
            })
            .min()
            .unwrap()
    };
    let slow: Vec<String> = ["](a", "](a(", "[TODO](a"]
        .iter()
        .filter_map(|unit| {
            let text = |chars: usize| unit.repeat(chars / unit.len());
            let (small, large) = (fastest(&text(16_000)), fastest(&text(256_000)));
            (large >= small * 64).then(|| {
                format!(
                    "{unit:?}: 16 times the input took {:.1} times as long ({small:?} to {large:?})",
                    large.as_secs_f64() / small.as_secs_f64()
                )
            })
        })
        .collect();
    assert!(slow.is_empty(), "{slow:#?}");
}

#[test]
fn a_long_paragraph_of_links_is_checked_about_as_fast_as_its_lines_apart() {
    // The ai-placeholder pass once compared each character with every link label in its
    // paragraph, so 8,000 lines of 2 links took many times as long as one paragraph as they
    // did with blank lines between them. The fastest of 3 runs keeps a busy machine from
    // deciding the ratio.
    let lines: Vec<String> = (0..8_000)
        .map(|i| format!("[l](deep/a/b/missing{i}.md#h) [m](#none{i})"))
        .collect();
    let fastest = |text: &str| {
        (0..3)
            .map(|_| {
                let start = std::time::Instant::now();
                assert!(!lint_all(text).is_empty());
                start.elapsed()
            })
            .min()
            .unwrap()
    };
    let (joined, apart) = (fastest(&lines.join("\n")), fastest(&lines.join("\n\n")));
    assert!(
        joined < apart * 2,
        "one paragraph took {:.1} times as long as its lines apart ({joined:?} to {apart:?})",
        joined.as_secs_f64() / apart.as_secs_f64()
    );
}

#[test]
fn sentence_breaks_and_anchor_cache_handle_boundaries_and_reuse() {
    let raw: Vec<char> =
        "First 2.5x fast [1]. Second saves thousands of hours and thousands of hours! Third?"
            .chars()
            .collect();
    let breaks = super::sentence_breaks(&raw);
    assert_eq!(breaks, [19, 75]);
    assert_eq!(super::sentence_span(&breaks, raw.len(), 0), (0, 20));
    assert_eq!(super::sentence_span(&breaks, raw.len(), 1), (21, 76));
    assert_eq!(super::sentence_span(&breaks, raw.len(), 2), (77, raw.len()));

    // Direct boundary check at `col_idx == break` kills `<` -> `<=` in partition_point:
    // sentence 0 is anchored by `[1]` (true), sentence 1 is unanchored (false).
    let raw_str: String = raw.iter().collect();
    let view = super::ParagraphView {
        masked: &raw,
        lower: super::lower_exact(&raw_str),
        lower_chars: super::lower_exact(&raw_str).chars().collect(),
        raw: &raw,
        raw_lower: super::lower_exact(&raw_str).chars().collect(),
        lined: &raw,
        breaks,
    };
    let mut cache = super::AnchorCache::new(view.breaks.len() + 1);
    assert!(cache.is_anchored(&view, 19, super::AnchorKind::Magnitude));
    // Cached hit for sentence 0 (true) and sentence 1 (false).
    assert!(cache.is_anchored(&view, 0, super::AnchorKind::Magnitude));
    assert!(!cache.is_anchored(&view, 25, super::AnchorKind::Magnitude));
    assert!(!cache.is_anchored(&view, 40, super::AnchorKind::Magnitude));
    assert!(!cache.is_anchored(&view, raw.len(), super::AnchorKind::Magnitude));

    // Repeated same-kind phrases inside one anchored sentence hit the true cache path.
    assert!(
        !rules_of("It saves thousands of hours and thousands of hours per year.")
            .contains(&"unanchored-magnitude")
    );
    // Repeated unanchored phrases in one sentence keep exact columns and hit the false cache path.
    let repeated: Vec<usize> = lint_all("It saves thousands of hours and thousands of hours.")
        .into_iter()
        .filter(|f| f.rule.house() == Some(RuleId::UnanchoredMagnitude))
        .map(|f| f.column)
        .collect();
    assert_eq!(repeated, [10, 33]);
    // Multi-byte UTF-8 before repeated bracket placeholders keeps incremental columns exact.
    let placeholders: Vec<usize> = lint_all("Caf\u{e9} [insert a] and [insert b].")
        .into_iter()
        .filter(|f| f.rule.house() == Some(RuleId::AiPlaceholder))
        .map(|f| f.column)
        .collect();
    assert_eq!(placeholders, [6, 21]);
}
