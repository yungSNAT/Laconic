// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `diff` shows the edit hunks and marks each that holds an item `preserve` reports dropped or
//! added; it exits 1 when it marks one or finds an item no single hunk holds.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn files(name: &str, original: &str, edited: &str) -> (PathBuf, PathBuf) {
    let dir =
        std::env::temp_dir().join(format!("laconic-check-diff-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (o, e) = (dir.join("original.md"), dir.join("edited.md"));
    std::fs::write(&o, original).unwrap();
    std::fs::write(&e, edited).unwrap();
    (o, e)
}

fn run(command: &str, name: &str, original: &str, edited: &str) -> (i32, String) {
    let (o, e) = files(name, original, edited);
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

fn diff(name: &str, original: &str, edited: &str) -> (i32, String) {
    run("diff", name, original, edited)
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
        "@@ -1,1 +1,1 @@\n- Refund the fee.\n+ Return the fee.\n1 hunk, 0 marked, 0 unplaced.\n"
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
    assert!(out.ends_with("1 hunk, 1 marked, 0 unplaced.\n"), "{out}");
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
fn a_changed_line_inside_a_fence_marks_its_hunk() {
    let (code, out) = diff(
        "fence",
        "Build it:\n\n```sh\ncargo build --release\n```\n",
        "Build it:\n\n```sh\ncargo build\n```\n",
    );
    assert_eq!(code, 1);
    assert!(out.contains("! @@ -4,1 +4,1 @@ dropped code:"), "{out}");
}

#[test]
fn a_quotation_wrapped_across_lines_marks_the_changed_line() {
    let (code, out) = diff(
        "wrapped",
        "The court said 'the fee is\npayable in full'.\n",
        "The court said 'the fee is\npayable'.\n",
    );
    assert_eq!(code, 1);
    assert!(
        out.contains("! @@ -2,1 +2,1 @@ dropped quotation:"),
        "{out}"
    );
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
    assert!(out.ends_with("2 hunks, 1 marked, 0 unplaced.\n"), "{out}");
}

#[test]
fn a_moved_line_is_a_deletion_and_an_insertion_and_marks_nothing_preserve_keeps() {
    let (code, out) = diff("move", "x 5\ny\n", "y\nx 5\n");
    assert_eq!(code, 0);
    assert!(out.ends_with("2 hunks, 0 marked, 0 unplaced.\n"), "{out}");
}

#[test]
fn unchanged_lines_between_changes_split_the_hunks() {
    let (code, out) = diff("split", "p\nq\nr\ns\nt\n", "P\nq\nr\nS\nt\n");
    assert_eq!(code, 0);
    assert!(out.ends_with("2 hunks, 0 marked, 0 unplaced.\n"), "{out}");
}

#[test]
fn an_item_only_both_hunks_together_drop_is_listed_unplaced() {
    let (code, out) = diff("unplaced", "5\nx\n5\n", "6\nx\n6\n");
    assert_eq!(code, 1);
    assert!(out.contains("\n! dropped number: 5\n"), "{out}");
    assert!(out.ends_with("2 hunks, 2 marked, 1 unplaced.\n"), "{out}");
}

#[test]
fn an_unplaced_item_alone_is_counted_in_the_summary() {
    let (code, out) = diff("unplaced-only", "5\nx\n5\n", "x\n");
    assert_eq!(code, 1);
    assert!(out.ends_with("2 hunks, 0 marked, 1 unplaced.\n"), "{out}");
}

#[test]
fn a_change_of_line_end_alone_still_fails_when_preserve_does() {
    let (code, out) = diff(
        "crlf",
        "```sh\r\ncargo build\r\n```\r\n",
        "```sh\ncargo build\n```\n",
    );
    assert_eq!(code, 1);
    assert!(out.starts_with("! dropped code:"), "{out}");
    assert!(out.contains("\n0 hunks, 0 marked, "), "{out}");
}

#[test]
fn an_item_whose_text_has_a_parenthesis_matches_only_itself() {
    let (code, out) = diff("paren", "`f (x)`\nmid\n`f (y)`\n", "mid\n`f (x)`\n");
    assert_eq!(code, 1);
    assert!(!out.contains("dropped code: f (x)"), "{out}");
    assert!(out.contains("@@ dropped code: f (y)"), "{out}");
    assert!(out.ends_with(", 1 marked, 0 unplaced.\n"), "{out}");
}

#[test]
fn quotations_with_the_same_prefix_mark_only_the_dropped_one() {
    let original = "The first clause says 'fee (inclusive)'.\n\nThe second says 'fee (exclusive)'.\n\nThe final clause stays.\n";
    let edited = "The first clause was removed.\n\nThe second was moved.\n\nThe final clause says 'fee (exclusive)'.\n";
    let (code, out) = diff("quotation-prefix", original, edited);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("dropped quotation: fee (inclusive)"), "{out}");
    assert!(!out.contains("dropped quotation: fee (exclusive)"), "{out}");
    assert!(out.ends_with("3 hunks, 1 marked, 0 unplaced.\n"), "{out}");
}

#[test]
fn an_insertion_after_a_last_line_without_a_line_end_is_read_on_its_own_line() {
    let (code, out) = diff("no-eol", "Pay 5", "Pay 5\n10 days later\n");
    assert_eq!(code, 1);
    assert!(out.contains("! @@ -1,0 +2,1 @@ added number: 10"), "{out}");
    assert!(!out.contains("510"), "{out}");
    assert!(out.ends_with("1 hunk, 1 marked, 0 unplaced.\n"), "{out}");
}

/// The dropped and added items on the marked lines, hunk headers removed.
fn items(output: &str) -> BTreeSet<String> {
    output
        .lines()
        .filter_map(|l| l.strip_prefix("! "))
        .flat_map(|l| {
            let l = l
                .strip_prefix("@@")
                .map_or(l, |r| r.split_once("@@ ").unwrap().1);
            l.split("; ").map(str::to_owned).collect::<Vec<_>>()
        })
        .collect()
}

/// `preserve`'s dropped and added items; an item that spans lines is joined with a backslash and
/// 'n', as `diff` writes it.
fn preserve_items(output: &str) -> BTreeSet<String> {
    let mut items: Vec<String> = Vec::new();
    for line in output.lines().take_while(|l| !l.starts_with("length:")) {
        match items.last_mut() {
            Some(item) if !line.starts_with("dropped ") && !line.starts_with("added ") => {
                item.push_str("\\n");
                item.push_str(line);
            }
            _ => items.push(line.to_owned()),
        }
    }
    items
        .into_iter()
        .filter(|i| i.starts_with("dropped ") || i.starts_with("added "))
        .collect()
}

#[test]
fn diff_and_preserve_report_the_same_items() {
    for (original, edited) in [
        (
            "Build it:\n\n```sh\ncargo build --release\n```\n",
            "Build it:\n\n```sh\ncargo build\n```\n",
        ),
        (
            "The court said 'the fee is\npayable in full'.\n",
            "The court said 'the fee is\npayable'.\n",
        ),
        (
            "Keep.\nThe fee is $47 on 3 May.\nRun `make all`.\n",
            "Keep.\nThe fee is $48.\nRun `make`.\nIt costs 9.\n",
        ),
        ("5\nx\n5\n", "6\nx\n6\n"),
        ("x 5\ny\n", "y\nx 5\n"),
    ] {
        let preserve = preserve_items(&run("preserve", "agree-p", original, edited).1);
        assert_eq!(
            items(&diff("agree-d", original, edited).1),
            preserve,
            "{original:?}"
        );
    }
}

#[test]
fn a_large_file_with_both_ends_changed_is_2_hunks() {
    let body: String = (0..20_000).map(|i| format!("line {i}\n")).collect();
    let (original, edited) = (
        format!("first\n{body}last\n"),
        format!("FIRST\n{body}LAST\n"),
    );
    let (code, out) = diff("large", &original, &edited);
    assert_eq!(code, 0);
    assert!(
        out.ends_with("2 hunks, 0 marked, 0 unplaced.\n"),
        "{}",
        &out[out.len() - 40..]
    );
}

#[test]
fn a_file_changed_beyond_the_edit_limit_is_one_hunk() {
    let lines = |tag: &str| {
        (0..3_000)
            .map(|i| format!("{tag} {}\n", i + if tag == "new" { 5_000 } else { 0 }))
            .collect::<String>()
    };
    let (code, out) = diff("rewrite", &lines("old"), &lines("new"));
    assert_eq!(code, 1);
    assert!(
        out.ends_with("1 hunk, 1 marked, 0 unplaced.\n"),
        "{}",
        &out[out.len() - 40..]
    );
}

#[test]
fn a_dash_reads_one_text_from_standard_input() {
    let (_, e) = files("stdin", "", "It is safe.\n");
    let mut child = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
        .args(["diff", "-"])
        .arg(e)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"It is not safe.\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn bad_arguments_print_diff_usage_and_unreadable_files_exit_2() {
    let bin = env!("CARGO_BIN_EXE_laconic-check");
    for args in [&["diff"][..], &["diff", "-", "-"], &["diff", "only-one"]] {
        let out = Command::new(bin).args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("laconic-check diff <original> <edited>")
        );
    }
    let missing = Command::new(bin)
        .args(["diff", "no-such-a", "no-such-b"])
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(2));
}

#[test]
fn help_describes_diff() {
    let out = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
        .arg("--help")
        .output()
        .unwrap();
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("diff prints the edit hunks"), "{text}");
}

#[test]
fn a_changed_party_marks_its_hunk_and_a_reworded_negation_does_not() {
    let (code, out) = diff(
        "changed-name",
        "We pay Kowhai Studio Pty Ltd today.\nKeep the receipt.\n",
        "We pay Rimu Studio Pty Ltd today.\nKeep the receipt.\n",
    );
    assert_eq!(code, 1);
    assert!(
        out.starts_with(
            "! @@ -1,1 +1,1 @@ changed name: 'Kowhai Studio Pty Ltd' to 'Rimu Studio Pty Ltd'\n"
        ),
        "{out}"
    );
    let (code, out) = diff(
        "reworded-negation",
        "The $900 payment did not have tax withheld from it.\n",
        "No tax was withheld from the $900 payment.\n",
    );
    assert_eq!(
        (code, out.starts_with("@@ -1,1 +1,1 @@\n")),
        (0, true),
        "{out}"
    );
}
