// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Proofreading rules, which need no dictionary: common misspellings, a repeated word,
//! spacing around punctuation, a short list of grammar slips and wordy phrases. Each list
//! holds forms that are wrong wherever they appear, so a name, an acronym or a rare word is
//! never a candidate.

use super::{Finding, Fix, RuleId, sentence_start, starts_sentence};
pub use lists::{MISSPELLINGS, WORDY_PHRASES};
use std::collections::HashMap;
use std::sync::OnceLock;

mod lists;

/// Words that make a lower-case 'i' before them the pronoun, not an index or a list label.
const AFTER_PRONOUN: &[&str] = &[
    "am", "also", "always", "believe", "can", "cannot", "can't", "could", "did", "didn't", "didnt",
    "do", "don't", "dont", "feel", "get", "got", "had", "have", "hope", "just", "know", "need",
    "never", "really", "said", "saw", "see", "should", "think", "thought", "want", "was", "went",
    "will", "would",
];

/// Words English doubles on purpose ('had had', 'that that', 'very very').
const DOUBLED: &[&str] = &[
    "again", "aye", "blah", "bye", "can", "did", "do", "does", "far", "ha", "had", "hear", "her",
    "hip", "ho", "is", "knock", "la", "long", "many", "more", "much", "na", "never", "no", "now",
    "oh", "really", "so", "that", "there", "tsk", "tut", "very", "was", "well", "will", "win",
    "yada", "yes", "you",
];

/// The verb each pronoun group takes in place of the one that disagrees with it.
const SINGULAR_VERBS: &[(&str, &str)] = &[
    ("are", "is"),
    ("have", "has"),
    ("do", "does"),
    ("were", "was"),
];
const PLURAL_VERBS: &[(&str, &str)] = &[
    ("is", "are"),
    ("has", "have"),
    ("was", "were"),
    ("does", "do"),
];
/// Words a clause opens after, so the pronoun that follows is its subject.
const CLAUSE_OPENERS: &[&str] = &[
    "but", "because", "so", "then", "when", "while", "whilst", "although", "since",
];
/// Modals no noun shares, unlike 'may', 'might', 'will' and 'can' ('the might of', 'a can of').
const MODALS: &[&str] = &["could", "should", "would", "must"];
/// Count nouns that take 'fewer', not 'less'.
const COUNT_NOUNS: &[&str] = &[
    "accounts",
    "bugs",
    "calls",
    "cases",
    "changes",
    "clients",
    "companies",
    "customers",
    "days",
    "emails",
    "employees",
    "entries",
    "errors",
    "features",
    "files",
    "hours",
    "invoices",
    "items",
    "jobs",
    "lines",
    "meetings",
    "mistakes",
    "options",
    "pages",
    "people",
    "problems",
    "questions",
    "steps",
    "students",
    "tests",
    "things",
    "transactions",
    "users",
    "words",
];
/// What makes 'your' or 'their' before 'to' a slip for 'you're' or 'they're'.
const BEFORE_TO: &[&str] = &[
    "going", "able", "supposed", "allowed", "required", "expected", "likely", "unlikely",
];
/// Words that open with a vowel letter and a consonant sound, so they take 'a'.
const CONSONANT_SOUND: &[&str] = &["eu", "ew", "oui"];
/// Words that open with 'u' and a consonant sound.
const YOU_SOUND: &[&str] = &["user", "unit", "union", "unique", "university"];
/// Words that mark a clause as hypothetical, where 'he were' and 'it were' are right.
const HYPOTHETICAL: &[&str] = &[
    "if", "wish", "wishes", "wished", "though", "unless", "whether",
];
/// Words that open with a silent 'h', so they take 'an'.
const SILENT_H: &[&str] = &["hour", "honest", "honour", "honor", "heir"];
/// Words after 'a' that show it is a label ('option a is'), not an article.
const AFTER_LABEL: &[&str] = &[
    "and", "or", "is", "in", "as", "at", "of", "on", "if", "it", "its", "are", "also", "equal",
    "equals",
];

/// True when the `misspelling` rule already reports `word`.
pub(super) fn is_misspelling(word: &str) -> bool {
    misspellings().contains_key(word)
}

fn misspellings() -> &'static HashMap<&'static str, &'static str> {
    static MAP: OnceLock<HashMap<&str, &str>> = OnceLock::new();
    MAP.get_or_init(|| MISSPELLINGS.iter().copied().collect())
}

/// Phrases as their words with the plain form, by first word.
type Phrases = HashMap<&'static str, Vec<(Vec<&'static str>, &'static str)>>;

/// Each wordy phrase as its words, by its first word, longest phrase first.
fn wordy_phrases() -> &'static Phrases {
    static MAP: OnceLock<Phrases> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut map = Phrases::new();
        for &(phrase, plain) in WORDY_PHRASES {
            let words: Vec<&str> = phrase.split(' ').collect();
            map.entry(words[0]).or_default().push((words, plain));
        }
        for phrases in map.values_mut() {
            phrases.sort_by_key(|(words, _)| std::cmp::Reverse(words.len()));
        }
        map
    })
}

/// A word of the masked paragraph: where it starts and ends, and its text in lower case with
/// a straight apostrophe.
struct Word {
    start: usize,
    end: usize,
    text: String,
}

/// The words of `chars`. An apostrophe between 2 letters belongs to its word.
fn words(chars: &[char]) -> Vec<Word> {
    let letter = |k: usize| chars.get(k).is_some_and(|c| c.is_alphabetic());
    let mut out = Vec::new();
    let mut k = 0;
    while k < chars.len() {
        if !letter(k) {
            k += 1;
            continue;
        }
        let start = k;
        while k < chars.len()
            && (letter(k) || (matches!(chars[k], '\'' | '\u{2019}') && letter(k + 1)))
        {
            k += 1;
        }
        let text = chars[start..k]
            .iter()
            .flat_map(|c| c.to_lowercase())
            .map(|c| if c == '\u{2019}' { '\'' } else { c })
            .collect();
        out.push(Word {
            start,
            end: k,
            text,
        });
    }
    out
}

/// Whether `next` follows `word` after exactly one space.
fn follows(chars: &[char], word: &Word, next: &Word) -> bool {
    next.start == word.end + 1 && chars[word.end] == ' '
}

/// Runs the proofreading rules over a joined paragraph: `masked` for the words, and `chars`,
/// the same text before masking, to tell a real space from a blanked span.
pub(super) fn check(masked: &[char], chars: &[char], findings: &mut Vec<Finding>) {
    let words = words(masked);
    let mut push = |rule: RuleId, at: usize, message: String, fix: Option<Fix>| {
        findings.push(Finding {
            line: 0,
            column: at + 1,
            rule: rule.into(),
            message,
            fix,
        });
    };
    check_spelling(masked, &words, &mut push);
    check_repeats(masked, chars, &words, &mut push);
    check_spacing(masked, chars, &mut push);
    check_grammar(masked, &words, &mut push);
    check_wordy(masked, &words, &mut push);
}

type Push<'a> = dyn FnMut(RuleId, usize, String, Option<Fix>) + 'a;

fn check_spelling(masked: &[char], words: &[Word], push: &mut Push) {
    for (n, word) in words.iter().enumerate() {
        let raw = &masked[word.start..word.end];
        // An acronym or a name is not a spelling choice, and a word joined to digits, a
        // hyphen, an underscore, a path or a file extension is an identifier.
        let acronym = raw.len() > 1 && raw.iter().all(|c| c.is_uppercase());
        let name = raw[0].is_uppercase() && !starts_sentence(masked, word.start);
        let joined = |c: &char| c.is_alphanumeric() || matches!(c, '_' | '-' | '/' | '\\' | '@');
        let bare = !(word.start > 0 && joined(&masked[word.start - 1]))
            && !masked.get(word.end).is_some_and(joined)
            && !(masked.get(word.end) == Some(&'.')
                && masked.get(word.end + 1).is_some_and(|c| c.is_alphabetic()));
        if acronym || name || !bare {
            continue;
        }
        let len = word.end - word.start;
        if let Some(right) = misspellings().get(word.text.as_str()) {
            // The fix keeps a curly apostrophe the text uses, so a curly "I'm" is right.
            let right = if raw.contains(&'\u{2019}') {
                right.replace('\'', "\u{2019}")
            } else {
                (*right).to_owned()
            };
            if !raw.iter().copied().eq(right.chars()) {
                push(
                    RuleId::Misspelling,
                    word.start,
                    format!("'{}': write '{right}'", word.text),
                    Fix::cased(masked, word.start, len, &right),
                );
            }
        } else if raw == ['i']
            && words.get(n + 1).is_some_and(|next| {
                follows(masked, word, next) && AFTER_PRONOUN.contains(&next.text.as_str())
            })
        {
            push(
                RuleId::Misspelling,
                word.start,
                "'i': the pronoun is 'I'".into(),
                Fix::of(masked, word.start, 1, "I".into()),
            );
        }
    }
}

fn check_repeats(masked: &[char], chars: &[char], words: &[Word], push: &mut Push) {
    let mut n = 1;
    while n < words.len() {
        let (first, second) = (&words[n - 1], &words[n]);
        n += 1;
        // Two capitals are a name (Wagga Wagga), and a capital after a lower-case word opens
        // one ('a A$50 million threshold'); one letter other than 'a' is a label; a
        // hyphen makes either word part of a compound ('add to to-do lists', 'the check-in
        // in the app').
        let name = masked[second.start].is_uppercase();
        let label = first.end - first.start == 1 && first.text != "a";
        if first.text != second.text
            || !follows(chars, first, second)
            || name
            || label
            || masked.get(second.end) == Some(&'-')
            || (first.start > 0 && masked[first.start - 1] == '-')
            || DOUBLED.contains(&first.text.as_str())
        {
            continue;
        }
        let kept: String = masked[first.start..first.end].iter().collect();
        push(
            RuleId::RepeatedWord,
            second.start,
            format!("'{} {}': repeated word", first.text, second.text),
            Fix::of(masked, first.start, second.end - first.start, kept),
        );
        // A third copy is the same slip.
        n += 1;
    }
}

fn check_spacing(masked: &[char], chars: &[char], push: &mut Push) {
    // Text the mask blanked reads as spaces, so a character counts only where both agree.
    let text = |k: usize| chars[k] == masked[k] && chars[k] != ' ';
    let letter = |k: usize| chars.get(k).is_some_and(|c| c.is_alphabetic()) && text(k);
    // The gap after a list, quote or heading marker is layout.
    let marker = |c: &char| c.is_whitespace() || c.is_ascii_digit() || "-*+>#.)".contains(*c);
    let layout_end = chars.iter().take_while(|c| marker(c)).count();
    #[cfg(test)]
    let mut previous_end = 0;
    let mut k = 1;
    while k < chars.len() {
        if chars[k] == ',' && text(k) && letter(k + 1) && letter(k + 2) {
            // 'late,and', not the coordinates 'x,y', a scope 'fix(api,cli)' or a glob.
            let run = chars[..k]
                .iter()
                .rev()
                .take_while(|c| c.is_alphabetic())
                .count();
            // Disjoint runs bound the total backward scan by the input length.
            #[cfg(test)]
            {
                assert!(k - run >= previous_end, "spacing scanned a word twice");
                previous_end = k;
            }
            let word_before = chars[k - 1] == ' '
                || (run > 1 && letter(k - 1) && (run == k || chars[k - run - 1].is_whitespace()));
            if word_before {
                push(
                    RuleId::Spacing,
                    k,
                    "no space after a comma".into(),
                    Fix::of(chars, k, 1, ", ".into()),
                );
            }
        }
        if chars[k] != ' ' {
            k += 1;
            continue;
        }
        let after = k + chars[k..].iter().take_while(|c| **c == ' ').count();
        let (before, next) = (chars[k - 1], chars.get(after).copied().unwrap_or(' '));
        // After one letter the mark is being named ('a ; or a ,').
        let closes = matches!(next, ',' | ';' | ':' | '!' | '?' | '.')
            && before.is_alphanumeric()
            && k > 1
            && !chars[k - 2].is_whitespace()
            && (matches!(next, ',' | ';')
                || chars.get(after + 1).is_none_or(|c| c.is_whitespace()));
        // Spaces after a colon, a digit or a table pipe are layout.
        let prose = (before.is_alphabetic() || matches!(before, '.' | '!' | '?' | ',' | ';'))
            && next.is_alphabetic();
        if text(k - 1) && after < chars.len() && text(after) {
            if closes {
                push(
                    RuleId::Spacing,
                    k,
                    format!("space before '{next}'"),
                    Fix::of(chars, k, after - k, String::new()),
                );
            } else if after - k > 1 && prose && k > layout_end {
                push(
                    RuleId::Spacing,
                    k,
                    format!("{} spaces between words; write one", after - k),
                    Fix::of(chars, k, after - k, " ".into()),
                );
            }
        }
        k = after;
    }
}

/// The subject pronoun's verb, if `verb` disagrees with it.
fn agreeing(pronoun: &str, verb: &str) -> Option<&'static str> {
    let verbs = match pronoun {
        "he" | "she" | "it" => SINGULAR_VERBS,
        "they" | "we" | "you" => PLURAL_VERBS,
        _ => return None,
    };
    verbs.iter().find(|(wrong, _)| *wrong == verb).map(|v| v.1)
}

/// The article `word` takes, if it is not `article`: 'an' before a vowel sound, 'a' before a
/// consonant sound. `None` when the spelling does not settle the sound.
fn article_for(article: &str, word: &str, lower: bool, upper: bool) -> Option<&'static str> {
    let mut letters = word.chars();
    let (first, second) = (letters.next()?, letters.next()?);
    let vowel = |c: char| "aeiou".contains(c);
    let silent_h = SILENT_H.iter().any(|h| word.starts_with(h));
    // 'a one-off', but 'an onerous contract' and 'an Euler path'.
    let consonant_sound = matches!(word, "one" | "once" | "ones")
        || (CONSONANT_SOUND.iter().any(|c| word.starts_with(c)) && !word.starts_with("euler"));
    match article {
        "a" if silent_h => Some("an"),
        "a" if "aeio".contains(first)
            && !consonant_sound
            && !(lower && AFTER_LABEL.contains(&word)) =>
        {
            Some("an")
        }
        // 'an EU survey' spells its letters out.
        "an" if !upper && (consonant_sound || YOU_SOUND.contains(&word)) => Some("a"),
        // A lower-case consonant then a vowel is a word, not an initialism such as 'an MP'.
        "an" if lower && !vowel(first) && first != 'h' && vowel(second) && word.len() > 2 => {
            Some("a")
        }
        _ => None,
    }
}

fn check_grammar(masked: &[char], words: &[Word], push: &mut Push) {
    let text = |n: usize| words.get(n).map_or("", |w| w.text.as_str());
    // Whether the `len` words from `n` each follow the last after one space.
    let chain = |n: usize, len: usize| {
        (n + 1..n + len).all(|m| m < words.len() && follows(masked, &words[m - 1], &words[m]))
    };
    // Flags the `len` words from `at`, quoting the `context` words from `n` that show the slip.
    let mut advise = |n: usize, context: usize, at: usize, len: usize, new: &str| {
        let (start, end) = (words[at].start, words[at + len - 1].end);
        let quoted: String = masked[words[n].start..words[n + context - 1].end]
            .iter()
            .collect();
        let fix = Fix::cased(masked, start, end - start, new);
        let new = fix.as_ref().map_or(new, |f| f.new.as_str()).to_owned();
        push(
            RuleId::Grammar,
            start,
            format!("'{quoted}': write '{new}' (advisory)"),
            fix,
        );
    };
    for (n, word) in words.iter().enumerate() {
        let (a, b, c) = (word.text.as_str(), text(n + 1), text(n + 2));
        let raw = &masked[word.start..word.end];
        // The pronoun is a subject where a clause opens, and 'were' is right after 'if'.
        let opens_clause = || {
            let sentence = sentence_start(masked, word.start);
            let earlier = || words[..n].iter().rev().take_while(|w| w.start >= sentence);
            let last = earlier().next();
            let opener = last.map_or("", |w| w.text.as_str());
            // ', and they was' opens a clause; 'the trustee and she are' joins 2 subjects.
            let at = last
                .filter(|_| opener == "and")
                .map_or(word.start, |w| w.start);
            let after_break = starts_sentence(masked, at)
                || masked[..at]
                    .iter()
                    .rev()
                    .find(|c| !c.is_whitespace())
                    .is_some_and(|c| matches!(c, ',' | ';'));
            (after_break || CLAUSE_OPENERS.contains(&opener))
                && !earlier().any(|w| HYPOTHETICAL.contains(&w.text.as_str()))
        };
        // 'IT are' names a department.
        let acronym = raw.len() > 1 && raw.iter().all(|c| c.is_uppercase());
        if MODALS.contains(&a) && b == "of" && c != "course" && chain(n, 2) {
            advise(n, 2, n, 2, &format!("{a} have"));
        } else if MODALS.contains(&a) && matches!(b, "has" | "had") && c == "been" && chain(n, 3) {
            advise(n, 3, n, 3, &format!("{a} have been"));
        } else if let Some(verb) =
            agreeing(a, b).filter(|_| !acronym && chain(n, 2) && opens_clause())
        {
            advise(n, 2, n, 2, &format!("{a} {verb}"));
        } else if matches!(a, "a" | "an") && chain(n, 2) {
            let next = &words[n + 1];
            let next = &masked[next.start..next.end];
            let (lower, upper) = (
                next.iter().all(|c| c.is_lowercase()),
                next.iter().all(|c| c.is_uppercase()),
            );
            // A capital 'A' inside a sentence is a label ('Plan A is').
            let article = raw[0].is_lowercase() || starts_sentence(masked, word.start);
            if let Some(right) = article_for(a, b, lower, upper).filter(|_| article) {
                advise(n, 2, n, 1, right);
            }
        } else if matches!(a, "your" | "their") && chain(n, 2) {
            let ends = masked[words[n + 1].end..]
                .iter()
                .find(|c| !c.is_whitespace())
                .is_none_or(|c| matches!(c, '.' | '!' | ',' | ';'));
            if (BEFORE_TO.contains(&b) && c == "to" && chain(n, 3))
                || (a == "your" && b == "welcome" && ends && opens_clause())
            {
                advise(n, 2, n, 1, if a == "your" { "you're" } else { "they're" });
            }
        } else if a == "less" && COUNT_NOUNS.contains(&b) && chain(n, 2) {
            advise(n, 2, n, 1, "fewer");
        } else if matches!(a, "each" | "either" | "neither") && b == "of" && chain(n, 5) {
            let verb = SINGULAR_VERBS.iter().find(|v| v.0 == text(n + 4));
            let determiner = matches!(c, "the" | "these" | "those" | "our" | "your" | "their");
            if let Some(verb) = verb.filter(|_| determiner && text(n + 3).ends_with('s')) {
                advise(n, 5, n + 4, 1, verb.1);
            }
        }
    }
}

fn check_wordy(masked: &[char], words: &[Word], push: &mut Push) {
    let mut n = 0;
    while n < words.len() {
        let matched = wordy_phrases()
            .get(words[n].text.as_str())
            .and_then(|phrases| {
                phrases.iter().find(|(phrase, _)| {
                    phrase.iter().enumerate().all(|(m, part)| {
                        words.get(n + m).is_some_and(|w| w.text == *part)
                            && (m == 0 || follows(masked, &words[n + m - 1], &words[n + m]))
                    })
                })
            });
        let Some((phrase, plain)) = matched else {
            n += 1;
            continue;
        };
        let (start, end) = (words[n].start, words[n + phrase.len() - 1].end);
        push(
            RuleId::WordyPhrase,
            start,
            format!("'{}': '{plain}' says the same (advisory)", phrase.join(" ")),
            Fix::cased(masked, start, end - start, plain),
        );
        n += phrase.len();
    }
}

#[cfg(test)]
mod tests;
