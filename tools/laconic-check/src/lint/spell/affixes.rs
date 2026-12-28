// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Expand the bundled Hunspell rules for the build script and its round-trip test.

use std::collections::{BTreeSet, HashMap};

struct Affix {
    strip: String,
    add: String,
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
        let kept = stem.strip_suffix(self.strip.as_str())?;
        self.fits(&chars[at..])
            .then(|| format!("{kept}{}", self.add))
    }

    fn prefixed(&self, stem: &str) -> Option<String> {
        let chars: Vec<char> = stem.chars().collect();
        let kept = stem.strip_prefix(self.strip.as_str())?;
        (chars.len() >= self.condition.len() && self.fits(&chars[..self.condition.len()]))
            .then(|| format!("{}{kept}", self.add))
    }
}

fn parse_condition(text: &str) -> Vec<(bool, String)> {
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

fn parse_affixes(aff: &str) -> HashMap<char, (bool, bool, Vec<Affix>)> {
    let mut out: HashMap<char, (bool, bool, Vec<Affix>)> = HashMap::new();
    let empty = |s: &str| {
        if s == "0" {
            String::new()
        } else {
            s.to_owned()
        }
    };
    for line in aff.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let (kind, flag) = match fields.as_slice() {
            [kind @ ("PFX" | "SFX"), flag, ..] => (*kind, flag.chars().next().unwrap_or(' ')),
            _ => continue,
        };
        if let [cross, _count] = fields[2..] {
            out.insert(flag, (kind == "PFX", cross == "Y", Vec::new()));
        } else {
            out.entry(flag).and_modify(|(_, _, rules)| {
                rules.push(Affix {
                    strip: empty(fields[2]),
                    add: empty(fields[3]),
                    condition: parse_condition(fields[4]),
                });
            });
        }
    }
    out
}

pub(super) fn expand(aff: &str, dic: &str) -> BTreeSet<String> {
    let rules = parse_affixes(aff);
    let mut words = BTreeSet::new();
    for line in dic.lines().filter(|l| !l.starts_with('#')) {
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
