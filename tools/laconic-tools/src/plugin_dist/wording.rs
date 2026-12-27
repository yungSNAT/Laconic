// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! What the directory edition says differently from `main`. The directory's
//! policy refuses a skill that sends Claude to other software or to a website
//! for its rules, or that changes Claude beyond the session, so the build
//! rewords those sentences of the skills and refuses the phrases in `REFUSED`.

use super::Files;
use serde::de::{Deserializer, Error as _, MapAccess, Visitor};
use std::collections::{BTreeMap, btree_map::Entry};
use std::fmt;

/// For each shipped file, the sentences `main` has in it, each with the
/// directory's wording. The first in `NOTICE.txt` credits a corpus that is not
/// in the directory edition, so its wording there is empty.
pub(super) const WORDING: &str = include_str!("wording.json");

/// The phrases, in lower case, that fail the build when a shipped text file has
/// one in any case. The directory's policy check matches words and reads no
/// context, so harmless uses fail too. The rest name the checker or its
/// settings file, or look a rule up. The same request in other words passes.
const REFUSED: [&str; 25] = [
    "laconic-check",
    "laconic_check",
    "laconic.toml",
    "install",
    "download",
    "marketplace add",
    "git clone",
    "look it up",
    "look up a rule",
    "search stylemanual",
    "check that pdf",
    "claude.md",
    "claude.local.md",
    "agents.md",
    "gemini.md",
    ".mcp.json",
    "settings.json",
    "settings.local.json",
    "sessionstart",
    "sessionend",
    "subagentstop",
    "precompact",
    "pretooluse",
    "posttooluse",
    "userpromptsubmit",
];

/// The package managers and shell commands refused as whole words.
const REFUSED_WORDS: [&str; 24] = [
    "npm", "npx", "pnpm", "yarn", "pip", "pip3", "pipx", "uv", "uvx", "cargo", "brew", "homebrew",
    "winget", "apt", "docker", "bun", "deno", "curl", "wget", "bash", "sudo", "chmod", "pytest",
    "mcp",
];

type Rows = BTreeMap<String, Vec<(String, String)>>;

/// Reading straight into a map would discard the first set of changes for a repeated path.
struct Wording;

impl<'de> Visitor<'de> for Wording {
    type Value = Rows;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a map of plugin paths to wording changes")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Rows, A::Error> {
        let mut rows = Rows::new();
        while let Some(path) = map.next_key::<String>()? {
            match rows.entry(path) {
                Entry::Vacant(entry) => {
                    entry.insert(map.next_value()?);
                }
                Entry::Occupied(entry) => {
                    return Err(A::Error::custom(format!("duplicate path {}", entry.key())));
                }
            }
        }
        Ok(rows)
    }
}

pub(super) fn rows(table: &str) -> Result<Rows, String> {
    let mut decoder = serde_json::Deserializer::from_str(table);
    decoder
        .deserialize_map(Wording)
        .and_then(|rows| decoder.end().map(|()| rows))
        .map_err(|e| format!("wording.json: {e}"))
}

/// Give each file in `table` its directory wording. A sentence that is not
/// there exactly once fails the build, so an edit on `main` cannot ship
/// without its directory wording being read again.
pub(super) fn reword(files: &mut Files, table: &str) -> Result<(), String> {
    for (path, sentences) in rows(table)? {
        let bytes = files
            .get_mut(&path)
            .ok_or_else(|| format!("wording.json names {path}, which the plugin does not ship"))?;
        let mut text = String::from_utf8_lossy(bytes).into_owned();
        for (source, directory) in sentences {
            let copies = text.matches(&source).count();
            if copies != 1 {
                return Err(format!(
                    "{path} has {copies} copies, not 1, of a sentence the directory build rewords: {source}"
                ));
            }
            text = text.replace(&source, &directory);
        }
        *bytes = text.into_bytes();
    }
    Ok(())
}

/// The first phrase of `REFUSED`, word of `REFUSED_WORDS` or `code_shape` in
/// `text`. They cover what the directory's refusals name; its full list is not
/// public.
pub(super) fn refused_word(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    REFUSED
        .into_iter()
        .find(|phrase| lower.contains(phrase))
        .or_else(|| {
            lower
                .split(|c: char| !c.is_alphanumeric())
                .find(|word| REFUSED_WORDS.contains(word))
        })
        .or_else(|| code_shape(text))
        .map(str::to_owned)
}

/// The first shell variable (`$TOKEN`, `${name}`, `$(date)`), long option
/// (`--name`), character code (`&#39;`), browser object (`window.top`) or link
/// other than a plain `[text](target)`. A price such as $1 is none of them.
fn code_shape(text: &str) -> Option<&str> {
    let named = |rest: &str| rest.starts_with(|c: char| c.is_ascii_alphabetic());
    text.char_indices().find_map(|(at, _)| {
        let shape = &text[at..];
        let code = shape
            .strip_prefix('&')
            .and_then(|rest| rest.split_once(';'))
            .filter(|(code, _)| {
                !code.is_empty() && code.bytes().all(|b| b == b'#' || b.is_ascii_alphanumeric())
            });
        let found = code.is_some()
            || shape
                .strip_prefix('$')
                .is_some_and(|rest| rest.starts_with(['{', '_', '(']) || named(rest))
            || shape.strip_prefix("--").is_some_and(named)
            || ["window.", "document."]
                .iter()
                .any(|object| shape.strip_prefix(object).is_some_and(named))
            || shape.starts_with("][")
            || shape
                .strip_prefix("](")
                .and_then(|rest| rest.split(')').next())
                .is_some_and(|target| target.contains(|c: char| c.is_whitespace() || c == '<'));
        found.then(|| {
            shape
                .split(|c: char| c.is_whitespace() || c == '`')
                .next()
                .unwrap_or(shape)
        })
    })
}
