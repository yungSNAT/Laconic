// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `diff` shows the edit hunks and marks each that touches a number, quotation, negation or code;
//! it exits 1 when it marks one.

use std::path::PathBuf;
use std::process::Command;

fn files(name: &str, original: &str, edited: &str) -> (PathBuf, PathBuf) {
    let dir =
        std::env::temp_dir().join(format!("laconic-check-diff-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (o, e) = (dir.join("original.md"), dir.join("edited.md"));
    std::fs::write(&o, original).unwrap();
    std::fs::write(&e, edited).unwrap();
    (o, e)
}

fn diff(name: &str, original: &str, edited: &str) -> (i32, String) {
    let (o, e) = files(name, original, edited);
    let out = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
        .arg("diff")
        .arg(o)
        .arg(e)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
    )
}

#[test]
fn identical_texts_have_no_hunks() {
    let (code, out) = diff("same", "Refund the fee.\n", "Refund the fee.\n");
    assert_eq!(code, 0);
    assert_eq!(out, "No changes.\n");
}

#[test]
fn a_plain_rewording_is_shown_and_not_marked() {
    let (code, out) = diff("plain", "Refund the fee.\n", "Return the fee.\n");
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "@@ -1,1 +1,1 @@\n- Refund the fee.\n+ Return the fee.\n1 hunk, 0 marked.\n"
    );
}

#[test]
fn a_changed_number_marks_its_hunk() {
    let (code, out) = diff(
        "number",
        "Keep.\nThe fee is $47.\nKeep.\n",
        "Keep.\nThe fee is $48.\nKeep.\n",
    );
    assert_eq!(code, 1);
    assert!(
        out.contains("! @@ -2,1 +2,1 @@ dropped number: $47; added number: $48\n"),
        "{out}"
    );
    assert!(out.ends_with("1 hunk, 1 marked.\n"), "{out}");
}

#[test]
fn a_dropped_negation_marks_its_hunk() {
    let (code, out) = diff("negation", "It is not safe.\n", "It is safe.\n");
    assert_eq!(code, 1);
    assert!(
        out.contains("dropped meaning word: 'not' (1 before, 0 after)"),
        "{out}"
    );
}

#[test]
fn a_changed_quotation_marks_its_hunk() {
    let (code, out) = diff("quote", "He said 'stop now'.\n", "He said 'wait'.\n");
    assert_eq!(code, 1);
    assert!(out.contains("dropped quotation:"), "{out}");
}

#[test]
fn a_changed_code_span_marks_its_hunk() {
    let (code, out) = diff("code", "Run `make all`.\n", "Run `make`.\n");
    assert_eq!(code, 1);
    assert!(out.contains("dropped code: make all"), "{out}");
}

#[test]
fn an_inserted_figure_and_a_deleted_line_are_separate_hunks() {
    let (code, out) = diff("ins-del", "a\nb\nc\n", "a\nc\nIt costs 9.\n");
    assert_eq!(code, 1);
    assert!(out.contains("@@ -2,1 +1,0 @@\n- b\n"), "{out}");
    assert!(
        out.contains("! @@ -3,0 +3,1 @@ added number: 9\n+ It costs 9.\n"),
        "{out}"
    );
    assert!(out.ends_with("2 hunks, 1 marked.\n"), "{out}");
}

#[test]
fn a_moved_line_is_a_deletion_and_an_insertion() {
    let (code, out) = diff("move", "x\ny\n", "y\nx\n");
    assert_eq!(code, 0);
    assert!(out.ends_with("2 hunks, 0 marked.\n"), "{out}");
}

#[test]
fn unchanged_lines_between_changes_split_the_hunks() {
    let (code, out) = diff(
        "split",
        "p
q
r
s
t
",
        "P
q
r
S
t
",
    );
    assert_eq!(code, 0);
    assert!(
        out.ends_with(
            "2 hunks, 0 marked.
"
        ),
        "{out}"
    );
}

#[test]
fn bad_arguments_and_unreadable_files_exit_2() {
    let bin = env!("CARGO_BIN_EXE_laconic-check");
    for args in [&["diff"][..], &["diff", "-", "-"], &["diff", "only-one"]] {
        assert_eq!(
            Command::new(bin).args(args).output().unwrap().status.code(),
            Some(2)
        );
    }
    let missing = Command::new(bin)
        .args(["diff", "no-such-a", "no-such-b"])
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(2));
}
