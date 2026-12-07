// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Helpers the CLI test files share.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

use laconic_check::mcp::Json;

/// A fresh directory for one test holding `original.md` and `edited.md`.
pub fn files(prefix: &str, name: &str, original: &str, edited: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("{prefix}-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (o, e) = (dir.join("original.md"), dir.join("edited.md"));
    std::fs::write(&o, original).unwrap();
    std::fs::write(&e, edited).unwrap();
    (o, e)
}

/// A fresh directory for one test, holding the given files.
pub fn folder(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("laconic-check-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (file, text) in files {
        std::fs::write(dir.join(file), text).unwrap();
    }
    dir
}

/// Runs `lint` in `dir` and returns its exit status, standard output and standard error.
pub fn lint(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
        .current_dir(dir)
        .arg("lint")
        .args(args)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

pub const TWO: &str = "The color is red.\n\nThe flavor is sweet.\n";

/// The member at `path` of a JSON value: a key in an object or an index in an array.
pub fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(value, |value, key| match value {
        Json::Object(members) => members
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
            .unwrap_or_else(|| panic!("no '{key}' in {value:?}")),
        Json::Array(items) => &items[key.parse::<usize>().unwrap()],
        _ => panic!("'{key}' in a scalar {value:?}"),
    })
}

pub fn string(value: &Json) -> &str {
    match value {
        Json::String(s) if !s.is_empty() => s,
        _ => panic!("not a non-empty string: {value:?}"),
    }
}

pub fn array(value: &Json) -> &[Json] {
    match value {
        Json::Array(items) => items,
        _ => panic!("not an array: {value:?}"),
    }
}
