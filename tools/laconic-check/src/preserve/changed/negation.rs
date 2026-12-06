// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! When 'not' to 'no' is no change: negation words count as one class only when each sentence of
//! the edit denies what its sentence of the original denied, with the same qualifiers, in a
//! clause that shares a word, and with no 'no' moved onto a thing the other text names.

use std::collections::HashSet;

use super::{NEGATORS, Pairing, Sentence, content, meaning_tokens, quote};

/// Words just after a negation that change what it denies: 'not all', 'not yet', 'no longer',
/// 'not everything'. 'never' and 'at no time' carry 'ever'.
const NEGATION_AFTER: &[&str] = &[
    "all",
    "every",
    "everything",
    "everyone",
    "everybody",
    "each",
    "many",
    "much",
    "always",
    "ever",
    "yet",
    "only",
    "quite",
    "necessarily",
    "more",
    "longer",
    "entirely",
    "fully",
    "completely",
    "just",
    "even",
    "enough",
];

/// Words just before a negation that weaken it: 'almost none'.
const NEGATION_BEFORE: &[&str] = &["almost", "nearly", "virtually", "practically"];

/// Words that open another clause, so a negation on one side of them denies something else.
const CLAUSE_WORDS: &[&str] = &[
    "and", "but", "or", "nor", "so", "because", "although", "though", "whilst", "while", "whereas",
    "unless", "which", "who", "that", "whether", "if", "when",
];

/// Words that point at one known thing, so 'the company is not required' and 'no company is
/// required' deny different things.
const DEFINITE: &[&str] = &[
    "the", "this", "that", "these", "those", "its", "his", "her", "their", "our", "your", "my",
];

/// Words that pick out one of several, which before a negation say only that one is denied:
/// 'a director has not signed' against 'no director has signed'.
const INDEFINITE: &[&str] = &["a", "an", "some", "one"];

/// Words a reworded negation may add or drop and still say the same: 'not ever', 'made no
/// claim', 'isn't anything', 'and' to a semicolon; also 'time', 'stage' and 'point' after 'no'
/// or 'any'.
const REWORDING: &[&str] = &[
    "ever", "anything", "anyone", "anybody", "made", "make", "makes", "and",
];

/// Pronouns, which name a party: an edit may drop one for a name ('his home office' to 'a home
/// office') but not add one the original lacks ('his invoice' to 'her invoice').
const PRONOUNS: &[&str] = &[
    "i", "me", "my", "mine", "we", "us", "our", "ours", "you", "your", "yours", "he", "him", "his",
    "she", "her", "hers", "it", "its", "they", "them", "their", "theirs",
];

/// A negation word, the qualifiers beside it, the next word and its clause's content words.
pub(super) struct Negation {
    word: String,
    qualifiers: Vec<String>,
    next: Option<String>,
    clause: HashSet<String>,
}

/// The negations of a sentence, clause by clause.
pub(super) fn negations(sentence: &str) -> Vec<Negation> {
    let mut out = Vec::new();
    for part in sentence.split([',', ';', ':', '(', ')', '\u{2013}', '\u{2014}']) {
        let tokens = meaning_tokens(part);
        for clause in tokens.split(|t| CLAUSE_WORDS.contains(&t.as_str())) {
            let words: Vec<String> = clause
                .iter()
                .filter(|t| !NEGATORS.contains(&t.as_str()))
                .cloned()
                .collect();
            let content: HashSet<String> = content(&words).into_iter().map(str::to_owned).collect();
            for (i, word) in clause.iter().enumerate() {
                if !NEGATORS.contains(&word.as_str()) {
                    continue;
                }
                // 'not any more' qualifies as 'not more' does.
                let after = match clause.get(i + 1).map(String::as_str) {
                    Some("any") => clause.get(i + 2),
                    _ => clause.get(i + 1),
                };
                let mut qualifiers: Vec<String> = [
                    i.checked_sub(1)
                        .and_then(|p| clause.get(p))
                        .filter(|w| NEGATION_BEFORE.contains(&w.as_str())),
                    after.filter(|w| NEGATION_AFTER.contains(&w.as_str())),
                ]
                .into_iter()
                .flatten()
                .cloned()
                .collect();
                let at_no_time = word == "no"
                    && matches!(after.map(String::as_str), Some("time" | "stage" | "point"));
                if word == "never" || at_no_time {
                    qualifiers.push("ever".to_string());
                }
                qualifiers.sort();
                out.push(Negation {
                    word: word.clone(),
                    qualifiers,
                    next: clause.get(i + 1).cloned(),
                    clause: content.clone(),
                });
            }
        }
    }
    out
}

/// 'no' before a word the other text gives with 'the' or another definite word, or with 'a' or
/// another indefinite word before its negation, as in 'the company is not required' or 'a
/// director has not signed' to 'no company is required' or 'no director has signed'.
fn rescoped(n: &Negation, other: &[&Sentence]) -> bool {
    n.word == "no"
        && n.next.as_ref().is_some_and(|next| {
            other.iter().any(|s| {
                let negated = s
                    .meaning
                    .iter()
                    .position(|w| NEGATORS.contains(&w.as_str()))
                    .unwrap_or(s.meaning.len());
                s.meaning.windows(2).enumerate().any(|(i, w)| {
                    w[1] == *next
                        && (DEFINITE.contains(&w[0].as_str())
                            || (i < negated && INDEFINITE.contains(&w[0].as_str())))
                })
            })
        })
}

/// Whether the edit sentences `group` deny what original sentence `o` denies: as many negations,
/// each with the same qualifiers and in a clause that shares a content word, and no 'no' moved
/// onto something the other text names with 'the'.
fn same_negations(o: &Sentence, group: &[&Sentence]) -> bool {
    let edited: Vec<&Negation> = group.iter().flat_map(|e| &e.negations).collect();
    if edited.len() != o.negations.len()
        || o.negations.iter().any(|n| rescoped(n, group))
        || edited.iter().any(|n| rescoped(n, &[o]))
    {
        return false;
    }
    let mut unused = edited;
    o.negations.iter().all(|n| {
        let found = unused.iter().position(|e| {
            e.qualifiers == n.qualifiers && e.clause.intersection(&n.clause).next().is_some()
        });
        found.map(|i| unused.remove(i)).is_some()
    })
}

/// A sentence's content words other than negation words and `REWORDING`, each cut to a crude
/// stem, so 'charged' and 'charge' or "director's" and 'directors' match, and its pronouns.
fn stems(s: &Sentence) -> HashSet<String> {
    let at_no_time = |i: usize| {
        matches!(s.meaning[i].as_str(), "time" | "stage" | "point")
            && i.checked_sub(1)
                .is_some_and(|p| matches!(s.meaning[p].as_str(), "no" | "any"))
    };
    let words: Vec<String> = (0..s.meaning.len())
        .filter(|&i| !at_no_time(i))
        .map(|i| s.meaning[i].clone())
        .collect();
    let pronouns = words
        .iter()
        .filter(|w| PRONOUNS.contains(&w.as_str()))
        .cloned();
    content(&words)
        .into_iter()
        .filter(|w| {
            ![NEGATORS, REWORDING, PRONOUNS]
                .iter()
                .any(|set| set.contains(w))
        })
        .map(|w| {
            let w = w.strip_suffix("'s").unwrap_or(w);
            ["ing", "ed", "es", "s", "e"]
                .iter()
                .find_map(|end| w.strip_suffix(end))
                .unwrap_or(w)
                .to_string()
        })
        .chain(pronouns)
        .collect()
}

/// When each sentence of the original denies what the edit sentences that pair with it deny
/// (`same_negations`) and no new sentence has a negation, 'not' to 'no' is no change: then one
/// item to check for each sentence whose negation words changed. A sentence whose negation words
/// changed must also keep each of its other content words and pronouns (a pronoun may give way to
/// a name) and add none but those of an original sentence merged into it, so the rewording hides
/// no other change, such as another party, amount or date.
/// `None` otherwise, when each negation word counts on its own.
pub(in crate::preserve) fn negation_forms(original: &str, edited: &str) -> Option<Vec<String>> {
    let p = Pairing::new(original, edited);
    let merged: HashSet<String> = (0..p.original.len())
        .filter(|&i| p.group(i).is_empty())
        .flat_map(|i| stems(&p.original[i]))
        .collect();
    let new_ones = p
        .edited
        .iter()
        .zip(&p.pairs)
        .filter(|(_, pair)| pair.is_none());
    if new_ones.flat_map(|(e, _)| &e.negations).next().is_some() {
        return None;
    }
    let mut out = Vec::new();
    for (i, o) in p.original.iter().enumerate() {
        let group = p.group(i);
        if !same_negations(o, &group) {
            return None;
        }
        let forms = |negations: Vec<&Negation>| {
            let mut words: Vec<&str> = negations.iter().map(|n| n.word.as_str()).collect();
            words.sort_unstable();
            words.join("', '")
        };
        let (was, now) = (
            forms(o.negations.iter().collect()),
            forms(group.iter().flat_map(|e| &e.negations).collect()),
        );
        if was == now {
            continue;
        }
        let (own, kept): (HashSet<String>, HashSet<String>) =
            (stems(o), group.iter().flat_map(|e| stems(e)).collect());
        let lost = own
            .iter()
            .any(|w| !kept.contains(w) && !PRONOUNS.contains(&w.as_str()));
        if lost || kept.iter().any(|w| !own.contains(w) && !merged.contains(w)) {
            return None;
        }
        out.extend(
            group
                .iter()
                .find(|e| !e.negations.is_empty())
                .map(|e| format!("'{was}' to '{now}' in {}", quote(&e.text))),
        );
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_negation_keeps_its_qualifiers_next_word_and_clause() {
        let read = |s: &str| {
            negations(s)
                .into_iter()
                .map(|n| {
                    let mut clause: Vec<String> = n.clause.into_iter().collect();
                    clause.sort();
                    (n.word, n.qualifiers.join(" "), n.next, clause.join(" "))
                })
                .collect::<Vec<_>>()
        };
        let one = |w: &str, q: &str, next: Option<&str>, clause: &str| {
            (
                w.to_string(),
                q.to_string(),
                next.map(String::from),
                clause.to_string(),
            )
        };
        assert_eq!(
            read("Almost none of it was paid, and it is not any more."),
            [
                one("none", "almost", Some("of"), "almost paid"),
                one("not", "more", Some("any"), "")
            ]
        );
        assert_eq!(
            read("At no time was rent paid; never again."),
            [
                one("no", "ever", Some("time"), "paid rent time"),
                one("never", "ever", Some("again"), "again")
            ]
        );
        assert_eq!(
            negation_forms(
                "The fee did not include GST.",
                "No GST was included in the fee."
            ),
            Some(vec![
                "'not' to 'no' in \"No GST was included in the fee.\"".to_string()
            ])
        );
        assert_eq!(
            negation_forms("The fee is not refundable.", "No fee is refundable."),
            None
        );
    }
}
