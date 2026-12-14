// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `possible-typo`: a lower-case word that is not in the Australian English dictionary but
//! becomes exactly one word in it when a dropped letter is restored or 2 swapped neighbours
//! are put back, the 2 commonest typing slips. The dictionary is SCOWL's en_AU Hunspell list
//! (its lower-case entries), expanded with its affix rules on first use.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

const AFF: &str = include_str!("spell/en_AU.aff");
const DIC: &str = include_str!("spell/en_AU.dic");
/// Shorter words have too many neighbours to guess from: 'teh' could be 'the', 'tea' or 'ten'.
const MIN_LEN: usize = 5;
/// Endings that make a word from a known one, which a size 60 dictionary may not list
/// ('relocations', 'gamers', 'witchiest').
const SUFFIXES: &[&str] = &[
    "s", "es", "ed", "d", "ing", "er", "ers", "r", "rs", "ly", "ness", "ism", "ist", "ists", "al",
    "ic", "y", "less", "est", "iest", "ier", "able", "ation", "ations", "ity", "ize", "ise",
    "ised", "ized",
];
/// Beginnings that make a word from a known one ('unturned', 'microbrewery').
const PREFIXES: &[&str] = &[
    "un", "re", "pre", "non", "over", "under", "out", "super", "multi", "anti", "co", "de", "mis",
    "sub", "inter", "self", "post", "mega", "micro", "mini", "eco", "bio", "cyber", "e",
];

/// One affix rule: what it strips from the stem, what it adds and the letters the stem must
/// have where it attaches, each a set of letters (or, negated, the letters it excludes).
struct Affix {
    strip: &'static str,
    add: &'static str,
    condition: Vec<(bool, String)>,
}

impl Affix {
    fn fits(&self, letters: &[char]) -> bool {
        letters.len() == self.condition.len()
            && self
                .condition
                .iter()
                .zip(letters)
                .all(|((negated, set), c)| set.contains(*c) != *negated)
    }

    fn suffixed(&self, stem: &str) -> Option<String> {
        let chars: Vec<char> = stem.chars().collect();
        let at = chars.len().checked_sub(self.condition.len())?;
        let kept = stem.strip_suffix(self.strip)?;
        self.fits(&chars[at..])
            .then(|| format!("{kept}{}", self.add))
    }

    fn prefixed(&self, stem: &str) -> Option<String> {
        let chars: Vec<char> = stem.chars().collect();
        let kept = stem.strip_prefix(self.strip)?;
        (chars.len() >= self.condition.len() && self.fits(&chars[..self.condition.len()]))
            .then(|| format!("{}{kept}", self.add))
    }
}

/// A Hunspell condition such as `[^aeiou]y` as letter sets; `.` is any letter.
fn condition(text: &str) -> Vec<(bool, String)> {
    let mut out = Vec::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        out.push(match c {
            '.' => (true, String::new()),
            '[' => {
                let mut set: String = chars.by_ref().take_while(|&d| d != ']').collect();
                let negated = set.starts_with('^');
                if negated {
                    set.remove(0);
                }
                (negated, set)
            }
            _ => (false, c.to_string()),
        });
    }
    out
}

/// Each affix flag's rules, whether it is a prefix and whether it combines with the other kind.
fn affixes() -> HashMap<char, (bool, bool, Vec<Affix>)> {
    let mut out: HashMap<char, (bool, bool, Vec<Affix>)> = HashMap::new();
    for line in AFF.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let (kind, flag) = match fields.as_slice() {
            [kind @ ("PFX" | "SFX"), flag, ..] => (*kind, flag.chars().next().unwrap_or(' ')),
            _ => continue,
        };
        let empty = |s: &'static str| if s == "0" { "" } else { s };
        match fields[2..] {
            [cross, _count] => {
                out.insert(flag, (kind == "PFX", cross == "Y", Vec::new()));
            }
            [strip, add, test, ..] => {
                if let Some((_, _, rules)) = out.get_mut(&flag) {
                    rules.push(Affix {
                        strip: empty(strip),
                        add: empty(add),
                        condition: condition(test),
                    });
                }
            }
            _ => {}
        }
    }
    out
}

/// Every form of every lower-case dictionary entry.
fn dictionary() -> &'static HashSet<String> {
    static WORDS: OnceLock<HashSet<String>> = OnceLock::new();
    WORDS.get_or_init(|| {
        let rules = affixes();
        let mut words = HashSet::new();
        for line in DIC.lines().filter(|l| !l.starts_with('#')) {
            let (stem, flags) = line.split_once('/').unwrap_or((line, ""));
            let groups: Vec<_> = flags.chars().filter_map(|f| rules.get(&f)).collect();
            let mut crossing = Vec::new();
            for (_, cross, affixes) in groups.iter().filter(|g| !g.0) {
                for word in affixes.iter().filter_map(|a| a.suffixed(stem)) {
                    if *cross {
                        crossing.push(word.clone());
                    }
                    words.insert(word);
                }
            }
            for (_, cross, affixes) in groups.iter().filter(|g| g.0) {
                for affix in affixes {
                    let bases = std::iter::once(stem)
                        .chain(crossing.iter().map(String::as_str).filter(|_| *cross));
                    words.extend(bases.filter_map(|base| affix.prefixed(base)));
                }
            }
            words.insert(stem.to_owned());
        }
        words
    })
}

/// True when `word` is a US form whose Australian form the dictionary holds: '-or' for
/// '-our', '-er' for '-re', '-ize' and '-yze', '-og' for '-ogue', a single 'l' before an
/// ending, '-ense' for '-ence', and 'e' for 'ae' or 'oe' ('archeology', 'fetal').
fn us_form(word: &str, known: &HashSet<String>) -> bool {
    let swapped = |at: usize, from: &str, to: &str| {
        known.contains(&format!("{}{to}{}", &word[..at], &word[at + from.len()..]))
    };
    let after = |at: usize, n: usize| &word[at + n..];
    word.match_indices("or")
        .any(|(at, _)| swapped(at, "or", "our"))
        || word.match_indices("er").any(|(at, _)| {
            matches!(after(at, 2), "" | "s" | "ed" | "ing") && swapped(at, "er", "re")
        })
        || [("iz", "is"), ("yz", "ys")].iter().any(|(us, au)| {
            word.match_indices(us)
                .any(|(at, _)| after(at, 2).starts_with(['e', 'i']) && swapped(at, us, au))
        })
        || [
            ("og", "ogue"),
            ("eled", "elled"),
            ("eling", "elling"),
            ("eler", "eller"),
            ("elers", "ellers"),
            ("ense", "ence"),
        ]
        .iter()
        .any(|(us, au)| {
            word.strip_suffix(us)
                .is_some_and(|stem| known.contains(&format!("{stem}{au}")))
        })
        || word.char_indices().skip(1).any(|(at, c)| {
            c == 'e'
                && !word[..at].ends_with(['a', 'e', 'o'])
                && (swapped(at, "e", "ae") || swapped(at, "e", "oe"))
        })
}

/// True when `word` is a known word with an ending or a beginning added, or 2 known words
/// joined ('hotspot', 'waveforms').
fn derived(word: &str, known: &HashSet<String>) -> bool {
    let has = |w: &str| known.contains(w);
    SUFFIXES.iter().any(|ending| {
        word.strip_suffix(ending)
            .filter(|stem| stem.len() >= 3)
            .is_some_and(|stem| {
                let b = stem.as_bytes();
                let doubled = b.len() > 3 && b[b.len() - 1] == b[b.len() - 2];
                has(stem)
                    || (doubled && has(&stem[..stem.len() - 1]))
                    || (ending.starts_with(['a', 'e', 'y']) && has(&format!("{stem}e")))
                    || (ending.starts_with('i') && has(&format!("{stem}y")))
            })
    }) || PREFIXES
        .iter()
        .any(|start| word.strip_prefix(start).is_some_and(has))
        || (3..word.len().saturating_sub(2)).any(|at| has(&word[..at]) && has(&word[at..]))
}

/// The words `word` becomes with one letter restored or one pair of neighbours swapped back.
fn neighbours(word: &str) -> impl Iterator<Item = String> + '_ {
    let restored = (0..=word.len())
        .flat_map(move |at| ('a'..='z').map(move |c| format!("{}{c}{}", &word[..at], &word[at..])));
    let bytes = word.as_bytes();
    let swapped = (1..word.len())
        .filter(move |&at| bytes[at - 1] != bytes[at])
        .map(move |at| {
            let mut out = bytes.to_vec();
            out.swap(at - 1, at);
            String::from_utf8(out).unwrap_or_default()
        });
    restored.chain(swapped)
}

/// The one dictionary word that `word`, a lower-case ASCII word used once, is a slip for, if
/// it is not itself a word, a US form, a derived form or a listed misspelling.
pub(super) fn correction(word: &str) -> Option<String> {
    if word.len() < MIN_LEN || !word.bytes().all(|b| b.is_ascii_lowercase()) {
        return None;
    }
    let known = dictionary();
    if known.contains(word)
        || super::au_form(word).is_some()
        || super::proof::is_misspelling(word)
        || us_form(word, known)
        || derived(word, known)
    {
        return None;
    }
    let mut found: Option<String> = None;
    for candidate in neighbours(word).filter(|c| known.contains(c)) {
        match &found {
            Some(first) if *first != candidate => return None,
            _ => found = Some(candidate),
        }
    }
    found
}

#[cfg(test)]
mod tests;
