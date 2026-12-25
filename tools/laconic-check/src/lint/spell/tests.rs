// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use std::collections::{HashMap, HashSet};

use super::*;
use crate::lint::lint_all;

const AFF: &str = include_str!("en_AU.aff");
const DIC: &str = include_str!("en_AU.dic");

fn typos(text: &str) -> Vec<String> {
    lint_all(text)
        .into_iter()
        .filter(|f| f.rule.house().map(|r| r.name()) == Some("possible-typo"))
        .map(|f| format!("{}:{} {}", f.line, f.column, f.message))
        .collect()
}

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

fn reference_dictionary() -> HashSet<String> {
    let mut rules: HashMap<char, (bool, bool, Vec<Affix>)> = HashMap::new();
    let empty = |s: &'static str| if s == "0" { "" } else { s };
    for line in AFF.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let (kind, flag) = match fields.as_slice() {
            [kind @ ("PFX" | "SFX"), flag, ..] => (*kind, flag.chars().next().unwrap_or(' ')),
            _ => continue,
        };
        if let [cross, _count] = fields[2..] {
            rules.insert(flag, (kind == "PFX", cross == "Y", Vec::new()));
        } else {
            rules.entry(flag).and_modify(|(_, _, list)| {
                list.push(Affix {
                    strip: empty(fields[2]),
                    add: empty(fields[3]),
                    condition: condition(fields[4]),
                });
            });
        }
    }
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
}

fn decode_all() -> Vec<String> {
    let (offsets, _) = OFFSETS.as_chunks::<4>();
    let mut out = Vec::new();
    let mut buf = [0u8; MAX_WORD_LEN];
    for (block, entry) in offsets.iter().enumerate() {
        let start = block_offset(entry);
        let end = offsets.get(block + 1).map_or(WORDS.len(), block_offset);
        let mut pos = start;
        while pos < end {
            let prefix = usize::from(WORDS[pos]);
            let suffix_len = usize::from(WORDS[pos + 1]);
            let suffix_start = pos + 2;
            let suffix_end = suffix_start + suffix_len;
            let len = prefix + suffix_len;
            buf[prefix..len].copy_from_slice(&WORDS[suffix_start..suffix_end]);
            out.push(std::str::from_utf8(&buf[..len]).unwrap().to_owned());
            pos = suffix_end;
        }
    }
    out
}

#[test]
fn the_affix_rules_expand_the_entries() {
    for word in [
        "ledger",
        "ledgers",
        "received",
        "organisation",
        "colour",
        "unhappy",
        "rereads",
        "happiness",
        "company's",
    ] {
        assert!(contains(word), "{word}");
    }
    for word in ["ledgrs", "color", "organization", "Sydney"] {
        assert!(!contains(word), "{word}");
    }
}

#[test]
fn compiled_dictionary_matches_hunspell_expansion_and_handles_boundaries() {
    let expected = reference_dictionary();
    let decoded = decode_all();
    assert_eq!(decoded.len(), expected.len());
    for word in &decoded {
        assert!(expected.contains(word), "extra word in table: {word}");
        assert!(contains(word), "lookup missed word: {word}");
    }
    for window in decoded.windows(2) {
        assert!(window[0] < window[1], "table not sorted: {:?}", window);
    }
    assert!(!contains(""));
    assert!(!contains(&"a".repeat(MAX_WORD_LEN + 1)));
    assert!(!contains("0"));
    assert!(!contains("zzzzzzzzzz"));
    // First word of block 0 and block 1 hit the binary-search Ok branch.
    let (offsets, _) = OFFSETS.as_chunks::<4>();
    let first0 = std::str::from_utf8(first_word(block_offset(&offsets[0]))).unwrap();
    let first1 = std::str::from_utf8(first_word(block_offset(&offsets[1]))).unwrap();
    assert!(contains(first0));
    assert!(contains(first1));
    // A word sorting past the last entry of a block exercises the scan-exhaustion return.
    let last = decoded.last().unwrap();
    assert!(!contains(&format!("{last}~")));
    // A word sorting just between two adjacent blocks exercises the Greater branch in scan_block.
    let end_block0 = &decoded[31];
    assert!(!contains(&format!("{end_block0}~")));
}

#[test]
fn conditions_follow_hunspell() {
    let affix = |strip, add, test| Affix {
        strip,
        add,
        condition: condition(test),
    };
    assert_eq!(
        affix("y", "ies", "[^aeiou]y").suffixed("party").as_deref(),
        Some("parties")
    );
    assert_eq!(affix("y", "ies", "[^aeiou]y").suffixed("day"), None);
    assert_eq!(
        affix("", "es", "[sxzh]").suffixed("box").as_deref(),
        Some("boxes")
    );
    assert_eq!(affix("", "s", ".").suffixed("x").as_deref(), Some("xs"));
    assert_eq!(affix("", "able", "ee").suffixed("e"), None);
    assert_eq!(affix("", "re", ".").prefixed("do").as_deref(), Some("redo"));
    assert_eq!(affix("", "re", "ab").prefixed("a"), None);
}

#[test]
fn one_restored_or_swapped_letter_is_a_slip() {
    assert_eq!(correction("ledgrs").as_deref(), Some("ledgers"));
    assert_eq!(correction("amphibius").as_deref(), Some("amphibious"));
    assert_eq!(correction("liabilites").as_deref(), Some("liabilities"));
    assert_eq!(correction("invocie").as_deref(), Some("invoice"));
    assert_eq!(correction("payabel").as_deref(), Some("payable"));
}

#[test]
fn words_names_and_variants_pass() {
    for word in [
        // Words, short words and words with no single fix (including ambiguous 'sligh' -> sleigh/slight).
        "ledgers",
        "teh",
        "wierd",
        "sligh",
        // Not ASCII lower case.
        "Kogarah",
        "Teh",
        "café",
        // Listed misspellings, which `misspelling` reports.
        "recieved",
        "becuase",
        // US forms.
        "color",
        "center",
        "archeological",
        "traveled",
        // Compounds and known words with an ending or beginning added.
        "hotspot",
        "relocations",
        "unturned",
        "witchiest",
    ] {
        assert_eq!(correction(word), None, "{word}");
    }
}

#[test]
fn lint_reports_a_slip_used_once_in_lower_case() {
    assert_eq!(
        typos("The ledgrs were closed.\n"),
        ["1:5 'ledgrs' is not in the dictionary (advisory); did you mean 'ledgers'?"]
    );
    // A spelling used twice is deliberate, and a name or identifier is not a candidate.
    assert!(typos("The ledgrs and more ledgrs.\n").is_empty());
    assert!(typos("Ledgrs opened.\n").is_empty());
    for joined in [
        "ledgrs_v2",
        "ledgrs2",
        "ledgrs's",
        "x/ledgrs",
        "ledgrs.md",
        "`ledgrs`",
    ] {
        assert!(
            typos(&format!("See {joined} here.\n")).is_empty(),
            "{joined}"
        );
    }
    // Default lint leaves the opt-in rule off.
    assert!(crate::lint::lint("The ledgrs were closed.\n").is_empty());
}
