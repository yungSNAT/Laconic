// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `possible-typo`: a lower-case word that is not in the Australian English dictionary but
//! becomes exactly one word in it when a dropped letter is restored or 2 swapped neighbours
//! are put back, the 2 commonest typing slips. The dictionary is SCOWL's en_AU Hunspell list
//! (its lower-case entries), pre-expanded with its affix rules by `build.rs` into a static
//! sorted table so the first lookup needs no dictionary expansion.

use std::cmp::Ordering;

const WORDS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/en_AU.words"));
const OFFSETS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/en_AU.offsets"));
include!(concat!(env!("OUT_DIR"), "/en_AU_meta.rs"));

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

fn block_offset(entry: &[u8; 4]) -> usize {
    u32::from_le_bytes(*entry) as usize
}

fn first_word(block_start: usize) -> &'static [u8] {
    let len = usize::from(WORDS[block_start + 1]);
    &WORDS[block_start + 2..block_start + 2 + len]
}

/// True when `word` is in the pre-expanded `en_AU` dictionary.
fn contains(word: &str) -> bool {
    let target = word.as_bytes();
    let (offsets, _) = OFFSETS.as_chunks::<4>();
    match offsets.binary_search_by(|entry| first_word(block_offset(entry)).cmp(target)) {
        Ok(_) => true,
        Err(0) => false,
        Err(idx) => {
            let start = block_offset(&offsets[idx - 1]);
            let end = offsets.get(idx).map_or(WORDS.len(), block_offset);
            scan_block(start, end, target)
        }
    }
}

fn scan_block(start: usize, end: usize, target: &[u8]) -> bool {
    let mut buf = [0u8; MAX_WORD_LEN];
    let mut pos = start;
    while pos < end {
        let prefix = usize::from(WORDS[pos]);
        let suffix_len = usize::from(WORDS[pos + 1]);
        let suffix_start = pos + 2;
        let suffix_end = suffix_start + suffix_len;
        let len = prefix + suffix_len;
        buf[prefix..len].copy_from_slice(&WORDS[suffix_start..suffix_end]);
        match buf[..len].cmp(target) {
            Ordering::Equal => return true,
            Ordering::Greater => return false,
            Ordering::Less => pos = suffix_end,
        }
    }
    false
}

/// True when `word` is a US form whose Australian form the dictionary holds: '-or' for
/// '-our', '-er' for '-re', '-ize' and '-yze', '-og' for '-ogue', a single 'l' before an
/// ending, '-ense' for '-ence', and 'e' for 'ae' or 'oe' ('archeology', 'fetal').
fn us_form(word: &str) -> bool {
    let swapped = |at: usize, from: &str, to: &str| {
        contains(&format!("{}{to}{}", &word[..at], &word[at + from.len()..]))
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
                .is_some_and(|stem| contains(&format!("{stem}{au}")))
        })
        || word.char_indices().skip(1).any(|(at, c)| {
            c == 'e'
                && !word[..at].ends_with(['a', 'e', 'o'])
                && (swapped(at, "e", "ae") || swapped(at, "e", "oe"))
        })
}

/// True when `word` is a known word with an ending or a beginning added, or 2 known words
/// joined ('hotspot', 'waveforms').
fn derived(word: &str) -> bool {
    SUFFIXES.iter().any(|ending| {
        word.strip_suffix(ending)
            .filter(|stem| stem.len() >= 3)
            .is_some_and(|stem| {
                let b = stem.as_bytes();
                let doubled = b.len() > 3 && b[b.len() - 1] == b[b.len() - 2];
                contains(stem)
                    || (doubled && contains(&stem[..stem.len() - 1]))
                    || (ending.starts_with(['a', 'e', 'y']) && contains(&format!("{stem}e")))
                    || (ending.starts_with('i') && contains(&format!("{stem}y")))
            })
    }) || PREFIXES
        .iter()
        .any(|start| word.strip_prefix(start).is_some_and(contains))
        || (3..word.len().saturating_sub(2))
            .any(|at| contains(&word[..at]) && contains(&word[at..]))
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
    // Restoring or swapping a letter can never shorten a word. Bound the search
    // before trying every possible insertion in a long token.
    if !(MIN_LEN..=MAX_WORD_LEN).contains(&word.len())
        || !word.bytes().all(|b| b.is_ascii_lowercase())
    {
        return None;
    }
    if contains(word)
        || super::au_form(word).is_some()
        || super::proof::is_misspelling(word)
        || us_form(word)
        || derived(word)
    {
        return None;
    }
    let mut found: Option<String> = None;
    for candidate in neighbours(word).filter(|c| contains(c)) {
        match &found {
            Some(first) if *first != candidate => return None,
            _ => found = Some(candidate),
        }
    }
    found
}

#[cfg(test)]
mod affixes;
#[cfg(test)]
mod tests;
