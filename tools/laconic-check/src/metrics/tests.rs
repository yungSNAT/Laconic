// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use super::*;

#[test]
fn empty_and_code_only_text_report_zero_metrics() {
    let m = ProseMetrics::measure("```rust\nlet implementation = 1;\n```\n");
    assert_eq!(m.words, 0);
    assert_eq!(m.sentences(), 0);
    assert_eq!(m.mean_word_length(), 0.0);
    assert_eq!(m.long_words, 0);
    assert_eq!(m.long_word_share(), 0.0);
    assert_eq!(m.nominalisations, 0);
    assert_eq!(m.nominalisation_density(), 0.0);
    assert_eq!(m.triads, 0);
    assert_eq!((m.passives, m.intensifiers, m.long_sentences()), (0, 0, 0));
    assert_eq!(m.sentence_length_mean(), 0.0);
    assert_eq!(m.sentence_length_median(), 0.0);
}

#[test]
fn measures_words_long_words_nominalisations_triads_and_sentences() {
    let text = "Bring logs, metrics and traces. The implementation improves reliability, clarity, and performance.\n";
    let m = ProseMetrics::measure(text);
    assert_eq!(m.words, 12);
    assert_eq!(m.sentences(), 2);
    assert_eq!(m.triads, 2);
    // Long words (>=7): metrics(7), implementation(14), improves(8), reliability(11), clarity(7), performance(11) = 6
    assert_eq!(m.long_words, 6);
    assert!((m.long_word_share() - 0.5).abs() < 1e-9);
    // Nominalisations: implementation, reliability, clarity, performance = 4
    assert_eq!(m.nominalisations, 4);
    assert!((m.nominalisation_density() - (4.0 / 12.0)).abs() < 1e-9);
    // Sentence lengths: 5 and 7 -> mean 6.0, median 6.0
    assert!((m.sentence_length_mean() - 6.0).abs() < 1e-9);
    assert!((m.sentence_length_median() - 6.0).abs() < 1e-9);
    let line = m.format_line("sample.md");
    assert!(
        line.starts_with("metrics: sample.md: words=12 sentences=2 "),
        "{line}"
    );
    assert!(line.contains("triads=2"), "{line}");
}

#[test]
fn odd_median_and_merge_compute_exact_overall_distribution() {
    let mut a = ProseMetrics::measure("One two. One two three four.");
    let b = ProseMetrics::measure("One two three four five six.");
    a.merge(&b);
    // Lengths: [2, 4, 6] -> mean 4.0, median 4.0
    assert_eq!(a.sentences(), 3);
    assert_eq!(a.words, 12);
    assert!((a.sentence_length_mean() - 4.0).abs() < 1e-9);
    assert!((a.sentence_length_median() - 4.0).abs() < 1e-9);
}

#[test]
fn triads_skip_four_item_lists_and_subordinate_clauses() {
    assert_eq!(
        ProseMetrics::measure("Fast, reliable, scalable and secure.").triads,
        0
    );
    assert_eq!(
        ProseMetrics::measure("If the build fails, rerun it and report the error.").triads,
        0
    );
    assert_eq!(ProseMetrics::measure("Pick red, blue or green.").triads, 1);
    assert_eq!(ProseMetrics::measure("Pick red, blue, or green.").triads, 1);
    assert_eq!(ProseMetrics::measure("Red and blue.").triads, 0);
    assert_eq!(ProseMetrics::measure("Red, blue, green.").triads, 0);
    assert_eq!(ProseMetrics::measure("   ").triads, 0);
}

#[test]
fn counts_passives_intensifiers_and_long_sentences() {
    let text = "The claim was approved. It is not required. Fees have been paid and he is. \
                The report was being written. It is very, really clear and was indeed red.";
    let m = ProseMetrics::measure(text);
    assert_eq!((m.passives, m.intensifiers), (4, 2));
    assert_eq!(m.long_sentences(), 0);
    let long = format!("{}end. {}end.", "word ".repeat(29), "word ".repeat(28));
    let mut merged = ProseMetrics::measure(&long);
    assert_eq!(merged.long_sentences(), 1);
    merged.merge(&m);
    assert_eq!(
        (
            merged.passives,
            merged.intensifiers,
            merged.long_sentences()
        ),
        (4, 2, 1)
    );
    assert!(
        merged
            .format_line("a.md")
            .contains("passives=4 intensifiers=2 sentence_len=")
    );
    assert!(merged.format_line("a.md").ends_with(" long_sentences=1"));
}

#[test]
fn nominalisation_requires_three_letter_stem() {
    assert!(is_nominalisation("implementation"));
    assert!(is_nominalisation("clarity"));
    assert!(is_nominalisation("performance"));
    assert!(is_nominalisation("readiness"));
    assert!(is_nominalisation("decision"));
    assert!(is_nominalisation("management"));
    assert!(!is_nominalisation("city"));
    assert!(!is_nominalisation("action"));
    assert!(!is_nominalisation("plain"));
}

#[test]
fn json_output_includes_optional_file_name_and_all_fields() {
    let m = ProseMetrics::measure("Clear prose works.");
    let with_file = m.to_json(Some("a.md"));
    let without_file = m.to_json(None);
    let serialized_with = crate::mcp::to_string(&with_file);
    let serialized_without = crate::mcp::to_string(&without_file);
    assert!(serialized_with.contains("\"file\":\"a.md\""));
    assert!(!serialized_without.contains("\"file\":"));
    for key in [
        "\"words\":3",
        "\"sentences\":1",
        "\"mean_word_length\":",
        "\"long_words\":0",
        "\"long_word_share\":0.0000",
        "\"nominalisations\":0",
        "\"nominalisation_density\":0.0000",
        "\"triads\":0",
        "\"passives\":0",
        "\"intensifiers\":0",
        "\"sentence_length_mean\":3.00",
        "\"sentence_length_median\":3.00",
        "\"long_sentences\":0",
    ] {
        assert!(serialized_without.contains(key), "{serialized_without}");
    }
}

#[test]
fn skips_punctuation_only_sentences_and_handles_empty_clause() {
    let m = ProseMetrics::measure("...   It's well-being. `code`");
    assert_eq!(m.words, 2);
    assert_eq!(m.sentences(), 1);
    assert_eq!(m.long_words, 1);
    assert!(!is_triad_clause(""));
    assert!(!is_triad_clause(", a and b"));
    assert!(!is_triad_clause("a, b"));
    assert!(!is_triad_clause("a, b, c"));
}

#[test]
fn counts_sentences_ending_before_closing_quotes_or_brackets() {
    for sample in [
        "He asked, \"Really?\" Then he left.",
        "She shouted, \"Stop!\" He froze.",
        "He asked, \u{201c}Really?\u{201d} Then he left.",
        "He asked, 'Really?' Then he left.",
        "He asked (really?) Then he left.",
        "She called [Wait!] Then ran.",
    ] {
        let m = ProseMetrics::measure(sample);
        assert_eq!(m.sentences(), 2, "{sample:?}");
    }
    assert_eq!(ProseMetrics::measure("Version 1.2 works.").sentences(), 1);
    assert_eq!(
        ProseMetrics::measure("Heading without punctuation").sentences(),
        1
    );
}

#[test]
fn frontmatter_after_a_byte_order_mark_is_not_measured() {
    let m = ProseMetrics::measure("\u{feff}---\ntitle: Annual report\n---\nFine text.\n");
    assert_eq!(m.words, 2);
}
