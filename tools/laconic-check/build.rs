// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Pre-expands the bundled SCOWL `en_AU` Hunspell dictionary into a compact,
//! sorted, front-coded binary table in `OUT_DIR` so `possible-typo` starts with
//! zero runtime expansion and zero heap allocations.

use std::collections::{BTreeSet, HashMap};
use std::env;
use std::fs;
use std::path::Path;

const AFF_PATH: &str = "src/lint/spell/en_AU.aff";
const DIC_PATH: &str = "src/lint/spell/en_AU.dic";
const BLOCK_SIZE: usize = 32;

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

fn expand(aff: &str, dic: &str) -> BTreeSet<String> {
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

fn encode_front_coded(words: &BTreeSet<String>) -> Result<(Vec<u8>, Vec<u8>, usize), String> {
    if words.is_empty() {
        return Err("expanded dictionary is empty".into());
    }
    let mut data = Vec::new();
    let mut offsets = Vec::new();
    let mut max_len = 0usize;
    let mut prev: &[u8] = &[];
    for (idx, word) in words.iter().enumerate() {
        let bytes = word.as_bytes();
        if bytes.is_empty() || !bytes.is_ascii() || bytes.len() > usize::from(u8::MAX) {
            return Err(format!("invalid dictionary word {word:?}"));
        }
        max_len = max_len.max(bytes.len());
        let prefix = if idx.is_multiple_of(BLOCK_SIZE) {
            let offset = u32::try_from(data.len()).map_err(|_| "dictionary exceeds u32 offsets")?;
            offsets.extend_from_slice(&offset.to_le_bytes());
            0
        } else {
            prev.iter()
                .zip(bytes.iter())
                .take_while(|(a, b)| a == b)
                .count()
        };
        let suffix = &bytes[prefix..];
        let prefix_u8 = u8::try_from(prefix).map_err(|_| "prefix length overflow")?;
        let suffix_u8 = u8::try_from(suffix.len()).map_err(|_| "suffix length overflow")?;
        data.push(prefix_u8);
        data.push(suffix_u8);
        data.extend_from_slice(suffix);
        prev = bytes;
    }
    Ok((data, offsets, max_len))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed={AFF_PATH}");
    println!("cargo::rerun-if-changed={DIC_PATH}");
    let aff = fs::read_to_string(AFF_PATH)?;
    let dic = fs::read_to_string(DIC_PATH)?;
    let words = expand(&aff, &dic);
    let (data, offsets, max_len) = encode_front_coded(&words)?;
    let out_dir = env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?;
    let out_path = Path::new(&out_dir);
    fs::write(out_path.join("en_AU.words"), data)?;
    fs::write(out_path.join("en_AU.offsets"), offsets)?;
    fs::write(
        out_path.join("en_AU_meta.rs"),
        format!("const MAX_WORD_LEN: usize = {max_len};\n"),
    )?;
    Ok(())
}
