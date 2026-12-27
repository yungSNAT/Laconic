// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Pre-expands the bundled SCOWL `en_AU` Hunspell dictionary into a compact,
//! sorted, front-coded binary table in `OUT_DIR` so `possible-typo` starts with
//! zero runtime expansion and zero heap allocations.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::Path;

#[path = "src/lint/spell/affixes.rs"]
mod affixes;

const AFF_PATH: &str = "src/lint/spell/en_AU.aff";
const DIC_PATH: &str = "src/lint/spell/en_AU.dic";
const BLOCK_SIZE: usize = 32;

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
    let words = affixes::expand(&aff, &dic);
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
