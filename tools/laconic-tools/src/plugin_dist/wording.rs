// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! What the directory edition says differently from `main`. The directory's
//! policy refuses a skill that sends Claude to other software or to a website
//! for its rules, or that changes Claude beyond the session, so the build
//! rewords those sentences of the skills and refuses the phrases in `REFUSED`.

use super::Files;
use std::collections::BTreeMap;

/// For each shipped file, the sentences `main` has in it, each with the
/// directory's wording. The first in `NOTICE.txt` credits a corpus that is not
/// in the directory edition, so its wording there is empty.
pub(super) const WORDING: &str = include_str!("wording.json");

/// The phrases, in lower case, that fail the build when a shipped text file has
/// one in any case. They name the checker or its settings file, install
/// software or look a rule up. The same request in other words passes.
const REFUSED: [&str; 10] = [
    "laconic-check",
    "laconic_check",
    "laconic.toml",
    "install",
    "marketplace add",
    "npx",
    "look it up",
    "look up a rule",
    "search stylemanual",
    "check that pdf",
];

/// The shipped text that uses 'install' without telling the reader to. Each
/// runs to the end of its sentence, bracket or table row, so that no
/// instruction can follow on from it.
pub(super) const INSTALL_MENTIONS: [&str; 4] = [
    "nothing is fetched and nothing is installed.",
    "('## installation' then 'this section explains how to install the tool').",
    "(dependency install, server start) rather than repeating `success:` labels.",
    "| implement | apply, install, do, start |",
];

/// The rows of a table in the form of `WORDING`, keyed by file.
pub(super) fn rows(table: &str) -> Result<BTreeMap<String, Vec<(String, String)>>, String> {
    serde_json::from_str(table).map_err(|e| format!("wording.json: {e}"))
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

/// The first of `REFUSED` in `text`, apart from `INSTALL_MENTIONS`.
pub(super) fn refused_word(text: &str) -> Option<&'static str> {
    let text = INSTALL_MENTIONS
        .iter()
        .fold(text.to_lowercase(), |text, fine| text.replace(fine, ""));
    REFUSED.into_iter().find(|word| text.contains(word))
}
