// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Changes an edit makes in place, which fail by default although no protected item is lost: a
//! party replaced by a new name, 2 parties swapped and a universal quantifier narrowed. Each compares a sentence of the original with the sentences of the edit that pair
//! with it. An edit sentence pairs with the original sentence it shares most content words
//! with, when they share at least half of the shorter one's; one that pairs with none is new,
//! and what it adds fails only under `--strict`.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use super::reversal::{QUOTED, content, sentences, words};
use super::{MONTHS, NOT_NAME_WORDS, WEEKDAYS, is_number, meaning_tokens, split_code};

/// Negation words, counted as one class within a sentence: 'did not have tax withheld' and 'no
/// tax was withheld' each have one.
pub(super) const NEGATORS: &[&str] = &["not", "never", "no", "none", "nothing"];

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

/// A negation word, the qualifiers beside it, the next word and its clause's content words.
struct Negation {
    word: String,
    qualifiers: Vec<String>,
    next: Option<String>,
    clause: HashSet<String>,
}

/// The negations of a sentence, clause by clause.
fn negations(sentence: &str) -> Vec<Negation> {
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

/// Universal quantifiers, and the narrower ones that replace them in a narrowed claim.
const UNIVERSAL: &[&str] = &["each", "every", "all"];
const NARROW: &[&str] = &["most", "some", "many"];

/// Words that end a company's name and do not say which company it is: 'Kowhai Pty Ltd' and
/// 'Kowhai' are one party, but 'Kowhai Holdings Pty Ltd' is another.
const COMPANY: &[&str] = &["Pty", "Ltd", "Limited", "Inc", "Proprietary"];

const TITLES: &[&str] = &["Mr", "Ms", "Mrs", "Miss", "Mx", "Dr"];

/// Last words that mark a name as an entity's: 'Kowhai Pty Ltd', 'Ngata Family Trust'; 'Super
/// Fund' counts as 2.
const ENTITY_ENDINGS: &[&str] = &[
    "Pty",
    "Ltd",
    "Limited",
    "Inc",
    "Proprietary",
    "Trust",
    "Nominees",
    "Holdings",
    "Partners",
];

/// Words between 2 names that only join a list, so 'A and B' to 'B and A' is no swap.
const JOINS: &[&str] = &["and", "or", "nor", "but"];

/// A run of 2 or more capitalised words in a sentence, `start..end` in its tokens.
struct Name {
    words: Vec<String>,
    start: usize,
    end: usize,
    /// It starts the sentence, so its first word may be capitalised only for that.
    initial: bool,
    /// It clearly names a party, so replacing it fails: it has a title or an entity's ending,
    /// or it is a run inside a sentence, not after a colon, on a line that is no heading.
    clear: bool,
}

impl Name {
    /// The words that say who it is, without a company ending.
    fn core(&self) -> &[String] {
        let n = self
            .words
            .iter()
            .rposition(|w| !COMPANY.contains(&w.as_str()))
            .map_or(0, |i| i + 1);
        &self.words[..n]
    }

    fn company(&self) -> bool {
        self.core().len() < self.words.len()
    }

    /// Its core and, at the start of a sentence, the core without a first word that is not a
    /// title: 'Before Kauri Lane Pty Ltd pays' names Kauri Lane.
    fn forms(&self) -> Vec<&[String]> {
        let core = self.core();
        let mut forms = vec![core];
        if self.initial && core.len() > 1 && !TITLES.contains(&core[0].as_str()) {
            forms.push(&core[1..]);
        }
        forms
    }

    /// Whether both name one party. 2 cores cut at the start of a sentence are not compared:
    /// 'Ngata Family Trust' and 'Hika Family Trust' would both leave 'Family Trust'.
    fn same(&self, other: &Name) -> bool {
        self.forms().iter().enumerate().any(|(i, a)| {
            other.forms().iter().enumerate().any(|(j, b)| {
                (i == 0 || j == 0) && same_party(a, self.company(), b, other.company())
            })
        })
    }

    fn shown(&self) -> String {
        self.words.join(" ")
    }
}

/// Whether 2 name forms name one party: equal, or a person with and without a given name or
/// title ('Mr Ewan Teague', 'Mr Teague', 'Ewan Teague'), but never 2 different titles.
fn same_party(a: &[String], a_company: bool, b: &[String], b_company: bool) -> bool {
    let title = |n: &[String]| n.first().filter(|w| TITLES.contains(&w.as_str())).cloned();
    let given = |n: &[String]| -> HashSet<String> {
        n.iter()
            .filter(|w| !TITLES.contains(&w.as_str()))
            .cloned()
            .collect()
    };
    let (ta, tb) = (title(a), title(b));
    let person = !a_company
        && !b_company
        && (ta.is_some() || tb.is_some())
        && (ta.is_none() || tb.is_none() || ta == tb)
        && a.last() == b.last();
    let (ga, gb) = (given(a), given(b));
    a == b || (person && (ga.is_subset(&gb) || gb.is_subset(&ga)))
}

/// Whether a line is a heading or label, where no name is clear: it starts with '#', has no
/// '.', '!' or '?', or has no lower-case letter.
fn heading(line: &str) -> bool {
    line.trim_start().starts_with('#')
        || !line.contains(['.', '!', '?'])
        || !line.contains(char::is_lowercase)
}

/// The names in a sentence: runs of capitalised words that are not month or day names or in
/// `NOT_NAME_WORDS`, ended by a possessive or a mark after a word or before one. None is clear
/// in a `heading` line, and a run in a label, after a colon or in emphasis such as a bold
/// '**Easy Setup, Instant Results:**', is clear only by a title or an entity's ending.
fn names(sentence: &str, heading: bool) -> Vec<Name> {
    let tokens: Vec<&str> = sentence.split_whitespace().collect();
    let first = tokens.iter().position(|t| t.contains(char::is_alphabetic));
    let mut out = Vec::new();
    let mut run: Vec<String> = Vec::new();
    let (mut after_colon, mut emphasis) = (false, false);
    let mut close = |run: &mut Vec<String>, end: usize, label: bool| {
        if run.len() >= 2 {
            let start = end - run.len();
            let initial = Some(start) == first;
            let last = run.len() - 1;
            let clear = !heading
                && (TITLES.contains(&run[0].as_str())
                    || ENTITY_ENDINGS.contains(&run[last].as_str())
                    || run[last - 1..] == ["Super", "Fund"]
                    || !(initial || label));
            out.push(Name {
                words: std::mem::take(run),
                start,
                end,
                initial,
                clear,
            });
        }
        run.clear();
    };
    for (i, token) in tokens.iter().enumerate() {
        if token.starts_with(|c: char| !c.is_alphanumeric()) {
            close(&mut run, i, after_colon || emphasis);
        }
        emphasis |= token.starts_with(['*', '_']);
        let word = token.trim_matches(|c: char| !c.is_alphanumeric());
        // A possessive after a mark, as in '[Company Name]'s', leaves the mark out.
        let bare = word
            .strip_suffix('s')
            .and_then(|w| w.strip_suffix(['\'', '\u{2019}']))
            .map(|w| w.trim_end_matches(|c: char| !c.is_alphanumeric()));
        let capital = word.starts_with(char::is_uppercase)
            && !NOT_NAME_WORDS.contains(&word)
            && !WEEKDAYS.contains(&word)
            && !MONTHS
                .iter()
                .any(|(spellings, _)| spellings.contains(&word));
        if capital {
            run.push(bare.unwrap_or(word).to_string());
        } else {
            close(&mut run, i, after_colon || emphasis);
        }
        if bare.is_some() || token.ends_with(|c: char| !c.is_alphanumeric()) {
            close(&mut run, i + 1, after_colon || emphasis);
        }
        let end = token.trim_end_matches(|c: char| !c.is_alphanumeric() && !"*_:".contains(c));
        emphasis &= !end.ends_with(['*', '_']);
        after_colon |= end.trim_end_matches(['*', '_']).ends_with(':');
    }
    close(&mut run, tokens.len(), after_colon || emphasis);
    out
}

struct Sentence {
    text: String,
    /// Lower-case words without their marks, for the words between 2 names.
    tokens: Vec<String>,
    content: HashSet<String>,
    /// Its words as `meaning_tokens` reads them.
    meaning: Vec<String>,
    negations: Vec<Negation>,
    universal: usize,
    narrow: usize,
    names: Vec<Name>,
}

fn parse(text: &str) -> Vec<Sentence> {
    split_code(text)
        .1
        .lines()
        .flat_map(|line| {
            let heading = heading(line);
            sentences(line).into_iter().map(move |text| (heading, text))
        })
        .map(|(heading, text)| {
            let meaning = meaning_tokens(&text);
            // 'each' after a number is a price apiece: '$40 each'.
            let count = |set: &[&str]| {
                meaning
                    .iter()
                    .enumerate()
                    .filter(|(i, w)| {
                        set.contains(&w.as_str())
                            && !(*w == "each"
                                && i.checked_sub(1).is_some_and(|p| is_number(&meaning[p])))
                    })
                    .count()
            };
            Sentence {
                tokens: text
                    .split_whitespace()
                    .map(|t| {
                        t.trim_matches(|c: char| !c.is_alphanumeric())
                            .to_lowercase()
                    })
                    .collect(),
                content: content(&words(&text))
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
                negations: negations(&text),
                universal: count(UNIVERSAL),
                narrow: count(NARROW),
                names: names(&text, heading),
                meaning,
                text,
            }
        })
        .collect()
}

/// The sentences of both texts and, for each edit sentence, the original sentence it pairs with.
struct Pairing {
    original: Vec<Sentence>,
    edited: Vec<Sentence>,
    pairs: Vec<Option<usize>>,
}

impl Pairing {
    /// An edit sentence the original has word for word pairs with it, and a further copy pairs
    /// with none; only the others are compared with every original sentence.
    fn new(original: &str, edited: &str) -> Self {
        let (original, edited) = (parse(original), parse(edited));
        let mut unchanged: HashMap<&str, VecDeque<usize>> = HashMap::new();
        for (i, o) in original.iter().enumerate() {
            unchanged.entry(o.text.trim()).or_default().push_back(i);
        }
        let pairs = edited
            .iter()
            .map(|e| {
                if let Some(copies) = unchanged.get_mut(e.text.trim()) {
                    return copies.pop_front();
                }
                let (shared, i) = original
                    .iter()
                    .enumerate()
                    .map(|(i, o)| (o.content.intersection(&e.content).count(), i))
                    .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)))?;
                let shorter = e.content.len().min(original[i].content.len());
                (shared > 0 && shared * 2 >= shorter).then_some(i)
            })
            .collect();
        Pairing {
            original,
            edited,
            pairs,
        }
    }

    /// The edit sentences that pair with original sentence `i`.
    fn group(&self, i: usize) -> Vec<&Sentence> {
        self.edited
            .iter()
            .zip(&self.pairs)
            .filter(|(_, pair)| **pair == Some(i))
            .map(|(e, _)| e)
            .collect()
    }
}

/// When each sentence of the original denies what the edit sentences that pair with it deny
/// (`same_negations`) and no new sentence has a negation, 'not' to 'no' is no change: then one
/// item to check for each sentence whose negation words changed. `None` otherwise, when each
/// negation word counts on its own.
pub(super) fn negation_forms(original: &str, edited: &str) -> Option<Vec<String>> {
    let p = Pairing::new(original, edited);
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
        if was != now
            && let Some(e) = group.iter().find(|e| !e.negations.is_empty())
        {
            out.push(format!("'{was}' to '{now}' in {}", quote(&e.text)));
        }
    }
    Some(out)
}

/// What the edit changed in place, by kind: a name or a quantifier.
pub fn changed(original: &str, edited: &str) -> BTreeMap<&'static str, Vec<String>> {
    let p = Pairing::new(original, edited);
    let mut out: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    for (i, o) in p.original.iter().enumerate() {
        let group = p.group(i);
        let sum = |f: fn(&Sentence) -> usize| group.iter().map(|e| f(e)).sum::<usize>();
        let mut items = Vec::new();
        if sum(|s| s.universal) < o.universal
            && sum(|s| s.narrow) > o.narrow
            && let Some(e) = group.iter().find(|e| e.narrow > 0)
        {
            items.push(("quantifier", format!("narrowed in {}", quote(&e.text))));
        }
        // Only clear names count as lost or new; any name can show a party kept.
        let lost = o
            .names
            .iter()
            .filter(|n| n.clear)
            .find(|n| !group.iter().any(|e| e.names.iter().any(|m| m.same(n))));
        let new = group
            .iter()
            .flat_map(|e| &e.names)
            .filter(|m| m.clear)
            .find(|m| !p.original.iter().any(|s| s.names.iter().any(|n| n.same(m))));
        if let (Some(lost), Some(new)) = (lost, new) {
            items.push(("name", format!("'{}' to '{}'", lost.shown(), new.shown())));
        }
        for e in &group {
            items.extend(swaps(o, e).into_iter().map(|item| ("name", item)));
        }
        for (kind, item) in items {
            out.entry(kind).or_default().push(item);
        }
    }
    out
}

/// 2 names of an original sentence that an edit sentence gives in the other order with the same
/// words between them, as in 'A paid B' to 'B paid A'.
fn swaps(o: &Sentence, e: &Sentence) -> Vec<String> {
    let mut out = Vec::new();
    let find = |n: &Name| e.names.iter().find(|m| m.same(n));
    let clear: Vec<&Name> = o.names.iter().filter(|n| n.clear).collect();
    for (k, a) in clear.iter().enumerate() {
        for b in &clear[k + 1..] {
            let (Some(ea), Some(eb)) = (find(a), find(b)) else {
                continue;
            };
            let between = &o.tokens[a.end..b.start];
            let says = content(between).iter().any(|w| !JOINS.contains(w));
            if says && eb.end <= ea.start && e.tokens[eb.end..ea.start] == *between {
                out.push(format!("'{}' and '{}' swapped", a.shown(), b.shown()));
            }
        }
    }
    out
}

/// A sentence quoted, cut to `QUOTED` characters.
fn quote(sentence: &str) -> String {
    let trimmed = sentence.trim();
    let mut quoted: String = trimmed.chars().take(QUOTED).collect();
    if trimmed.chars().count() > QUOTED {
        quoted.push_str("...");
    }
    format!("{quoted:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(words: &str, initial: bool) -> Name {
        Name {
            words: words.split(' ').map(String::from).collect(),
            start: 0,
            end: 0,
            initial,
            clear: true,
        }
    }

    #[test]
    fn a_party_keeps_its_name_shortened_but_not_with_another_title_or_word() {
        let same = |a: &str, b: &str| name(a, false).same(&name(b, false));
        assert!(same("Totara Row Pty Ltd", "Totara Row"));
        assert!(same("Mr Wiremu Ngata", "Mr Ngata"));
        assert!(same("Wiremu Ngata", "Mr Ngata"));
        assert!(!same("Mr Ngata", "Ms Ngata"));
        assert!(!same("Mr Tama Ngata", "Mr Hemi Ngata"));
        assert!(!same("Totara Row Pty Ltd", "Totara Row Holdings Pty Ltd"));
        assert!(!same("Wiremu Ngata", "Ngata Holdings"));
        // At a sentence start a first word may be capitalised only for that.
        assert!(name("Before Kauri Lane", true).same(&name("Kauri Lane", false)));
        assert!(!name("Before Kauri Lane", false).same(&name("Kauri Lane", false)));
        assert!(!name("Ngata Family Trust", true).same(&name("Hika Family Trust", true)));
    }

    #[test]
    fn a_name_ends_at_a_mark_or_possessive_and_leaves_out_months_days_and_single_words() {
        let shown = |s: &str| names(s, false).iter().map(Name::shown).collect::<Vec<_>>();
        assert_eq!(
            shown("Halvorsen Bros Partnership (ABN Pending) paid Ms Hika's firm in March Tuesday."),
            ["Halvorsen Bros Partnership", "ABN Pending", "Ms Hika"]
        );
        assert!(names("Rimu sent it.", false).is_empty());
        assert!(names("Halvorsen Bros paid.", false)[0].initial);
        assert_eq!(shown("Thanks to [Company Name]'s team."), ["Company Name"]);
    }

    #[test]
    fn a_name_is_clear_by_its_title_ending_or_place_in_a_sentence() {
        let clear = |s: &str, heading: bool| {
            names(s, heading)
                .iter()
                .map(|n| (n.shown(), n.clear))
                .collect::<Vec<_>>()
        };
        let pair = |s: &str, c: bool| (s.to_string(), c);
        assert_eq!(
            clear(
                "Before Kauri Lane paid Mr Tane Hika and Ngata Family Trust.",
                false
            ),
            [
                pair("Before Kauri Lane", false),
                pair("Mr Tane Hika", true),
                pair("Ngata Family Trust", true)
            ]
        );
        assert_eq!(
            clear("Kowhai Super Fund paid Totara Row.", false),
            [pair("Kowhai Super Fund", true), pair("Totara Row", true)]
        );
        assert_eq!(
            clear("Paid by Mr Tane Hika.", true),
            [pair("Mr Tane Hika", false)]
        );
        // After a colon or in emphasis a run is a label, unless its title or ending says more.
        assert_eq!(
            clear("Benefits: Instant Results and Mr Tane Hika.", false),
            [pair("Instant Results", false), pair("Mr Tane Hika", true)]
        );
        assert_eq!(
            clear("* **Easy Setup, Instant Results:** paid Totara Row.", false),
            [
                pair("Easy Setup", false),
                pair("Instant Results", false),
                pair("Totara Row", false)
            ]
        );
        assert!(!heading("Paid to Kauri Lane."));
        for line in ["## Paid", "Instant Results", "PAID IN FULL."] {
            assert!(heading(line), "{line}");
        }
    }

    #[test]
    fn a_repeated_sentence_pairs_once_so_its_negation_is_an_addition() {
        let (original, edited) = (
            "The fee is not refundable.",
            "The fee is not refundable. The fee is not refundable.",
        );
        assert!(changed(original, edited).is_empty());
        assert!(negation_forms(original, edited).is_none());
        assert!(changed("", "Ms Hika paid.").is_empty());
    }

    #[test]
    fn each_after_a_number_is_a_price_apiece_not_a_quantifier() {
        assert_eq!(parse("The 5 trucks cost $40 each.")[0].universal, 0);
        assert_eq!(parse("Each of the 5 trucks cost $40.")[0].universal, 1);
    }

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

    #[test]
    fn a_long_sentence_is_quoted_in_part() {
        assert_eq!(quote(" Short. "), "\"Short.\"");
        assert_eq!(
            quote(&"word ".repeat(30)),
            format!("{:?}", "word ".repeat(16) + "...")
        );
    }
}
