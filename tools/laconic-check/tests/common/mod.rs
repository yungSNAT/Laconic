// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Helpers the CLI test files share.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use laconic_check::mcp::Json;

/// A fresh directory for one test holding `original.md` and `edited.md`.
pub type FilePair = (PathBuf, PathBuf, TestDir);

pub fn files(name: &str, original: &str, edited: &str) -> FilePair {
    let dir = folder(name, &[("original.md", original), ("edited.md", edited)]);
    (dir.join("original.md"), dir.join("edited.md"), dir)
}

pub struct TestDir(PathBuf);

impl std::ops::Deref for TestDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for TestDir {
    fn as_ref(&self) -> &Path {
        self
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.0) {
            if e.kind() == std::io::ErrorKind::NotFound {
                return;
            }
            let message = format!("cannot remove {}: {e}", self.0.display());
            if !std::thread::panicking() {
                panic!("{message}");
            }
            // Even a closed stderr must not cause a second panic.
            use std::io::Write;
            let _ = writeln!(std::io::stderr(), "{message}");
        }
    }
}

/// Never reuse or remove a directory left by another test or process.
pub fn folder(name: &str, files: &[(&str, &str)]) -> TestDir {
    // Give each attempt a fresh name, even after an earlier test has finished.
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let pid = std::process::id();
    let root = std::env::temp_dir();
    std::fs::create_dir_all(&root).unwrap();
    let dir = loop {
        let index = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = root.join(format!("laconic-check-{pid}-{name}-{index}"));
        #[cfg(unix)]
        let created =
            std::os::unix::fs::DirBuilderExt::mode(&mut std::fs::DirBuilder::new(), 0o700)
                .create(&path);
        #[cfg(not(unix))]
        let created = std::fs::create_dir(&path);
        match created {
            Ok(()) => break TestDir(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("cannot create {}: {e}", path.display()),
        }
    };
    for (file, text) in files {
        std::fs::write(dir.join(file), text).unwrap();
    }
    dir
}

/// Runs a command with default options on a pair in its own folder.
pub fn run(command: &str, name: &str, original: &str, edited: &str) -> (i32, String) {
    let (o, e, _dir) = files(name, original, edited);
    let out = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
        .arg(command)
        .arg(o)
        .arg(e)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
    )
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
