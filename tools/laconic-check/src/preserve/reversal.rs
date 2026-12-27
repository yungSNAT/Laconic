// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! A possible reversal: a sentence of the original negates a claim ('is not cast') and a
//! sentence of the edit states it without a negation ('is cast'). Dropping the negated half of
//! a staged contrast ('not a tool, a system' to 'a system') loses the negated word too, so it
//! is not reported, and nor is a sentence the edit drops. It is advice and never fails.

use std::collections::{HashMap, HashSet};

/// Words that never name what a negation negates and never count as a sentence's content.
pub(super) const SKIP: &[&str] = &[
    "a", "an", "the", "be", "been", "being", "is", "are", "was", "were", "am", "do", "does", "did",
    "have", "has", "had", "to", "so", "very", "always", "really", "quite", "too", "yet", "even",
    "all", "any", "just", "only", "merely", "simply", "also", "it", "this", "that", "these",
    "those", "there", "their", "they", "them", "we", "you", "your", "our", "i", "he", "she", "his",
    "her", "its", "as", "at", "in", "on", "of", "for", "by", "with", "from", "will", "would",
    "can", "could", "should", "may", "might", "must", "shall", "more",
];

/// After a negation, these add rather than negate: 'not just an app'.
const ADDITIVE: &[&str] = &["just", "only", "merely", "simply"];

/// A sentence of the edit with one of these negates or contrasts in its own words.
const EDIT_NEGATIONS: &[&str] = &[
    "not", "never", "cannot", "no", "none", "nor", "without", "dont", "cant", "wont", "doesnt",
    "didnt", "isnt",
];
const CONTRASTS: &[[&str; 2]] = &[["rather", "than"], ["instead", "of"]];

/// The longest stretch of an edit sentence a report quotes, in characters.
pub(super) const QUOTED: usize = 80;

/// Sentences: lines, split again after '.', '!' or '?' and a space.
pub(super) fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let mut current = String::new();
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            current.push(c);
            if matches!(c, '.' | '!' | '?') && chars.peek().is_some_and(|n| n.is_whitespace()) {
                out.push(std::mem::take(&mut current));
            }
        }
        out.push(current);
    }
    out.retain(|s| !s.trim().is_empty());
    out
}

/// A sentence's words, lower case, each a letter then letters, apostrophes or hyphens.
pub(super) fn words(sentence: &str) -> Vec<String> {
    let lower = sentence.to_lowercase().replace('\u{2019}', "'");
    let mut out = Vec::new();
    let mut current = String::new();
    for c in lower.chars() {
        if c.is_alphabetic() || (!current.is_empty() && matches!(c, '\'' | '-')) {
            current.push(c);
        } else if !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn negation(word: &str) -> bool {
    matches!(word, "not" | "never" | "cannot" | "no" | "none") || word.ends_with("n't")
}

/// The content word right after each negation that negates: the first of the next 4 words
/// that is not in SKIP and not itself a negation.
fn negated(words: &[String]) -> Vec<&str> {
    let mut out = Vec::new();
    for (i, word) in words.iter().enumerate() {
        let additive = words
            .get(i + 1)
            .is_some_and(|next| ADDITIVE.contains(&next.as_str()));
        if !negation(word) || additive {
            continue;
        }
        if let Some(target) = words[i + 1..]
            .iter()
            .take(4)
            .find(|w| !SKIP.contains(&w.as_str()) && !negation(w))
        {
            out.push(target.as_str());
        }
    }
    out
}

/// Words that carry a sentence's content: not in SKIP and over 2 characters.
pub(super) fn content(words: &[String]) -> HashSet<&str> {
    words
        .iter()
        .map(String::as_str)
        .filter(|w| !SKIP.contains(w) && w.chars().count() > 2)
        .collect()
}

fn negates(words: &[String]) -> bool {
    words
        .iter()
        .any(|w| EDIT_NEGATIONS.contains(&w.as_str()) || w.ends_with("n't"))
        || words
            .windows(2)
            .any(|pair| CONTRASTS.iter().any(|c| pair[0] == c[0] && pair[1] == c[1]))
}

/// Each sentence of `edited` that states without a negation a word a sentence of `original`
/// negates, where the 2 sentences share at least half of the original's content words.
pub fn reversals(original: &str, edited: &str) -> Vec<String> {
    let edits: Vec<(String, Vec<String>)> = sentences(edited)
        .into_iter()
        .map(|s| {
            let w = words(&s);
            (s, w)
        })
        .filter(|(_, w)| !negates(w))
        .collect();
    let edits: Vec<(&str, HashSet<&str>)> = edits
        .iter()
        .map(|(s, w)| (s.as_str(), content(w)))
        .collect();
    let mut by_word: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, (_, has)) in edits.iter().enumerate() {
        for &word in has {
            by_word.entry(word).or_default().push(i);
        }
    }
    let mut counts = vec![0usize; edits.len()];
    let mut candidates: Vec<usize> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    for sentence in sentences(original) {
        let words = words(&sentence);
        let targets = negated(&words);
        let shared = content(&words);
        if targets.is_empty() || shared.is_empty() {
            continue;
        }
        candidates.clear();
        for word in &shared {
            if let Some(indices) = by_word.get(word) {
                for &idx in indices {
                    if counts[idx] == 0 {
                        candidates.push(idx);
                    }
                    counts[idx] += 1;
                }
            }
        }
        let needed = shared.len();
        candidates.sort_unstable();
        for &idx in &candidates {
            let overlap = counts[idx];
            counts[idx] = 0;
            if overlap * 2 < needed {
                continue;
            }
            let (edit, has) = &edits[idx];
            for target in targets.iter().filter(|t| has.contains(*t)) {
                let trimmed = edit.trim();
                let quoted: String = trimmed.chars().take(QUOTED).collect();
                let more = if trimmed.chars().count() > QUOTED {
                    "..."
                } else {
                    ""
                };
                // Debug quoting escapes any quotation mark or control character inside.
                let item = format!("'{target}' is no longer negated in {:?}", quoted + more);
                if seen.insert(item.clone()) {
                    out.push(item);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_negation_with_nothing_after_it_negates_nothing() {
        assert!(negated(&["not".to_owned()]).is_empty());
        assert_eq!(negated(&["not".to_owned(), "cast".to_owned()]), ["cast"]);
    }

    #[test]
    fn half_the_original_content_is_enough_to_report_a_reversal() {
        let original = "The pump is not loud today.";
        assert_eq!(
            reversals(original, "Loud. The pump is loud."),
            ["'loud' is no longer negated in \"The pump is loud.\""]
        );
    }

    #[test]
    fn three_of_six_content_words_are_enough_but_two_are_not() {
        assert_eq!(
            reversals(
                "The red pump is not loud during testing.",
                "The pump is loud. The red pump is loud."
            ),
            ["'loud' is no longer negated in \"The red pump is loud.\""]
        );
    }

    #[test]
    fn a_reversal_repeated_across_sentences_is_reported_once() {
        assert_eq!(
            reversals(
                "We do not sell the house. We do not sell the house.",
                "We sell the house."
            ),
            ["'sell' is no longer negated in \"We sell the house.\""]
        );
    }

    #[test]
    fn reports_a_claim_the_edit_states_without_its_negation() {
        assert_eq!(
            reversals(
                "Every surface is milled, not cast. It ships today.",
                "Every surface is milled and cast. It ships today."
            ),
            ["'cast' is no longer negated in \"Every surface is milled and cast.\""]
        );
        // 'no' and 'none' negate too, and 'no more' negates the word after 'more'.
        for (original, edited, target) in [
            ("No straps are included.", "Straps are included.", "straps"),
            ("None of the straps fit.", "The straps fit.", "straps"),
            ("There are no more seats.", "There are more seats.", "seats"),
        ] {
            let found = reversals(original, edited);
            assert_eq!(found.len(), 1, "{original} -> {edited}");
            assert!(found[0].starts_with(&format!("'{target}'")), "{found:?}");
        }
        // Curly apostrophes, and a contraction the edit expands away.
        assert_eq!(
            reversals(
                "Don\u{2019}t water the fern daily.",
                "Water the fern daily."
            )
            .len(),
            1
        );
    }

    #[test]
    fn a_staged_contrast_an_addition_a_restated_negation_or_a_deletion_is_not_a_reversal() {
        for (original, edited) in [
            ("It's not a tool, it's a system.", "It's a system."),
            (
                "Resonance isn't just another EQ app.",
                "Resonance is another EQ app.",
            ),
            ("Straps are not included.", "No straps are included."),
            (
                "Straps are not included.",
                "Straps are excluded rather than included.",
            ),
            ("Straps are not included. It fits.", "It fits."),
            (
                "You don't need a coach.",
                "A coach would help others entirely.",
            ),
        ] {
            assert!(
                reversals(original, edited).is_empty(),
                "{original} -> {edited}"
            );
        }
    }

    #[test]
    fn quotes_exactly_the_limit_without_an_ellipsis() {
        let padding = "é".repeat(QUOTED - "The pump is loud .".len());
        let exact = format!("The pump is loud {padding}.");
        assert_eq!(
            reversals("The pump is not loud.", &exact),
            [format!("'loud' is no longer negated in {exact:?}")]
        );
    }

    #[test]
    fn quotes_a_long_sentence_in_part() {
        let long = format!("The pump is {} loud.", "very ".repeat(30));
        let found = reversals("The pump is not loud.", &long);
        assert_eq!(found.len(), 1);
        assert!(found[0].ends_with("...\""), "{}", found[0]);
    }

    #[test]
    fn escapes_quotation_marks_in_the_sentence_it_quotes() {
        assert_eq!(
            reversals("Do not mark the cache stale.", "Mark the cache \"stale\"."),
            [r#"'mark' is no longer negated in "Mark the cache \"stale\".""#]
        );
    }

    fn naive_reversals(original: &str, edited: &str) -> Vec<String> {
        let edits: Vec<(String, Vec<String>)> = sentences(edited)
            .into_iter()
            .map(|s| {
                let w = words(&s);
                (s, w)
            })
            .filter(|(_, w)| !negates(w))
            .collect();
        let edits: Vec<(&str, HashSet<&str>)> = edits
            .iter()
            .map(|(s, w)| (s.as_str(), content(w)))
            .collect();
        let mut out = Vec::new();
        for sentence in sentences(original) {
            let words = words(&sentence);
            let targets = negated(&words);
            let shared = content(&words);
            if targets.is_empty() || shared.is_empty() {
                continue;
            }
            for (edit, has) in &edits {
                if shared.intersection(has).count() * 2 < shared.len() {
                    continue;
                }
                for target in targets.iter().filter(|t| has.contains(*t)) {
                    let quoted: String = edit.trim().chars().take(QUOTED).collect();
                    let more = if edit.trim().chars().count() > QUOTED {
                        "..."
                    } else {
                        ""
                    };
                    let item = format!("'{target}' is no longer negated in {:?}", quoted + more);
                    if !out.contains(&item) {
                        out.push(item);
                    }
                }
            }
        }
        out
    }

    #[test]
    fn indexed_reversals_match_naive_order_and_edge_cases() {
        let cases = [
            ("", ""),
            ("The pump is not loud.", ""),
            ("The pump is not loud.", "The pump is not silent."),
            (
                "The valve is not sealed and not painted. The motor is not grounded.",
                "The motor is grounded and painted. The valve is sealed and painted. The valve is sealed and painted. The valve is merely warm.",
            ),
            // Duplicate words and a short negated target (<= 2 chars) outside `content`.
            (
                "Do not go home tonight tonight. Do not ship broken valves valves.",
                "Ship broken valves tonight. Go home tonight tonight. Ship broken valves valves.",
            ),
            // Unicode words and overlap right below/at the 50% threshold.
            (
                "The caf\u{00e9} does not serve hot soup daily.",
                "The caf\u{00e9} serves soup. The caf\u{00e9} serves hot soup daily. Another unrelated sentence.",
            ),
            // Non-negated original sentence (empty targets) and long (> QUOTED) edit sentence.
            (
                "All clear here. The pump is not loud.",
                "The pump is very very very very very very very very very very very very very very very loud.",
            ),
        ];
        for (original, edited) in cases {
            assert_eq!(
                reversals(original, edited),
                naive_reversals(original, edited),
                "mismatch for:\norig={original}\nedit={edited}"
            );
        }
    }
}
