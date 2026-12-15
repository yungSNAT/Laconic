// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `diff` shows the edit hunks and marks each that holds an item `preserve` reports dropped or
//! added; it exits 1 when it marks one or finds an item no single hunk holds.

mod common;

use std::collections::BTreeSet;
use std::io::Write;
use std::process::{Command, Stdio};

fn run(command: &str, name: &str, original: &str, edited: &str) -> (i32, String) {
    let (o, e) = common::files("laconic-check-diff", name, original, edited);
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
    let (_, e) = common::files("laconic-check-diff", "stdin", "", "It is safe.\n");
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
            String::from_utf8_lossy(&out.stderr)
                .contains("laconic-check diff [--receipt[=markdown|json]] <original> <edited>")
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
fn a_changed_party_marks_its_hunk() {
    let (code, out) = diff(
        "changed-name",
        "We pay Pindlewick Studio Pty Ltd today.\nKeep the receipt.\n",
        "We pay Rimu Studio Pty Ltd today.\nKeep the receipt.\n",
    );
    assert_eq!(code, 1);
    assert!(
        out.starts_with(
            "! @@ -1,1 +1,1 @@ changed name: 'Pindlewick Studio Pty Ltd' to 'Rimu Studio Pty Ltd'\n"
        ),
        "{out}"
    );
}

fn diff_with(extra: &[&str], name: &str, original: &str, edited: &str) -> (i32, String, String) {
    let (o, e) = common::files("laconic-check-diff-rcpt", name, original, edited);
    let out = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
        .arg("diff")
        .args(extra)
        .arg(o)
        .arg(e)
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

#[test]
fn receipt_markdown_clean_edit_exits_0() {
    let (code, out, err) = diff_with(
        &["--receipt"],
        "rcpt-clean",
        "Refund the fee.\n",
        "Return the fee.\n",
    );
    assert_eq!(code, 0, "{err}");
    assert!(out.starts_with("# Preservation receipt\n"), "{out}");
    assert!(
        out.contains("- Summary: 1 hunk, 0 marked, 0 unplaced\n"),
        "{out}"
    );
    assert!(out.ends_with("\nNo protected items changed.\n"), "{out}");
}

#[test]
fn receipt_markdown_lists_placed_multiline_and_unplaced_items() {
    let (code, out, _) = diff_with(
        &["--receipt=markdown"],
        "rcpt-md",
        "5\nkeep\n5\nmid\nalpha\nbeta `a|b`\nend\n",
        "keep\nmid\nalpha2\nbeta2 `c`\nend\nIt costs 9.\n",
    );
    assert_eq!(code, 1);
    assert!(
        out.contains("- Summary: 4 hunks, 2 marked, 1 unplaced\n"),
        "{out}"
    );
    assert!(
        out.contains(
            "| Change | Kind | Item | Original | Edited |\n| --- | --- | --- | --- | --- |\n"
        ),
        "{out}"
    );
    let dropped_pos = out
        .find("| dropped | code | `a\\|b` | L5-L6 | L3-L4 |\n")
        .unwrap();
    let added_code_pos = out
        .find("| added | code | `c` | L5-L6 | L3-L4 |\n")
        .unwrap();
    let added_num_pos = out.find("| added | number | `9` | - | L6 |\n").unwrap();
    let unplaced_pos = out.find("| dropped | number | `5` | - | - |\n").unwrap();
    assert!(
        dropped_pos < added_code_pos
            && added_code_pos < added_num_pos
            && added_num_pos < unplaced_pos,
        "{out}"
    );
    let (_, out2, _) = diff_with(
        &["--receipt=markdown"],
        "rcpt-md",
        "5\nkeep\n5\nmid\nalpha\nbeta `a|b`\nend\n",
        "keep\nmid\nalpha2\nbeta2 `c`\nend\nIt costs 9.\n",
    );
    assert_eq!(out, out2);
}

#[test]
fn receipt_markdown_escapes_syntax_backticks_and_line_endings_distinctly() {
    let (code, out, _) = diff_with(
        &["--receipt", "markdown"],
        "rcpt-single",
        "Fee is $47.\nkeep\nRun ``a`b`` and `a\\|b` and `**bold**` and `<tag>` and `[x](y)`.\n```sh\r\nrun a\r\n```\r\n",
        "Fee is $48.\nkeep\nRun `c`.\n```sh\nrun a\n```\n",
    );
    assert_eq!(code, 1);
    assert!(
        out.contains("| dropped | number | `$47` | L1 | L1 |\n"),
        "{out}"
    );
    assert!(
        out.contains("| added | number | `$48` | L1 | L1 |\n"),
        "{out}"
    );
    assert!(out.contains("| dropped | code | `` a`b `` |"), "{out}");
    assert!(out.contains("| dropped | code | `a\\\\\\|b` |"), "{out}");
    assert!(out.contains("| dropped | code | `**bold**` |"), "{out}");
    assert!(out.contains("| dropped | code | `<tag>` |"), "{out}");
    assert!(out.contains("| dropped | code | `[x](y)` |"), "{out}");
    assert!(out.contains("\\r\\nrun a\\r\\n"), "{out}");
    assert!(out.contains("\\nrun a\\n"), "{out}");
}

#[test]
fn receipt_json_contains_structured_summary_spans_and_report_order() {
    let (code, out, _) = diff_with(
        &["--receipt=json"],
        "rcpt-json",
        "5\nx\n5\nmid\nFee is $47.\nend\n",
        "x\nmid\nFee is $48.\nend\nIt costs 9.\n",
    );
    assert_eq!(code, 1);
    assert!(out.ends_with('\n'), "{out}");
    assert!(
        out.contains("\"summary\":{\"hunks\":4,\"marked\":2,\"unplaced\":1}"),
        "{out}"
    );
    let dropped_pos = out
        .find("{\"change\":\"dropped\",\"kind\":\"number\",\"item\":\"$47\",\"original_lines\":[5,5],\"edited_lines\":[3,3],\"unplaced\":false}")
        .unwrap();
    let added_pos = out
        .find("{\"change\":\"added\",\"kind\":\"number\",\"item\":\"9\",\"original_lines\":null,\"edited_lines\":[5,5],\"unplaced\":false}")
        .unwrap();
    let unplaced_pos = out
        .find("{\"change\":\"dropped\",\"kind\":\"number\",\"item\":\"5\",\"original_lines\":null,\"edited_lines\":null,\"unplaced\":true}")
        .unwrap();
    assert!(dropped_pos < added_pos && added_pos < unplaced_pos, "{out}");

    let (del_code, del_out, _) = diff_with(
        &["--receipt=json"],
        "rcpt-del",
        "Keep.\nDrop $3.\n",
        "Keep.\n",
    );
    assert_eq!(del_code, 1);
    assert!(
        del_out.contains("{\"change\":\"dropped\",\"kind\":\"number\",\"item\":\"$3\",\"original_lines\":[2,2],\"edited_lines\":null,\"unplaced\":false}"),
        "{del_out}"
    );
    let (same_code, same_out, _) =
        diff_with(&["--receipt=json"], "rcpt-same", "Keep $1.\n", "Keep $1.\n");
    assert_eq!(same_code, 0);
    assert!(
        same_out.contains("\"summary\":{\"hunks\":0,\"marked\":0,\"unplaced\":0},\"items\":[]"),
        "{same_out}"
    );

    let (u_code, u_out, _) = diff_with(
        &["--receipt=json"],
        "rcpt-unplaced-only",
        "5\nx\n5\n",
        "x\n",
    );
    assert_eq!(u_code, 1);
    assert!(
        u_out.contains("\"summary\":{\"hunks\":2,\"marked\":0,\"unplaced\":1}"),
        "{u_out}"
    );
    let (crlf_code, crlf_out, _) = diff_with(
        &["--receipt=json"],
        "rcpt-crlf-only",
        "```sh\r\ncargo build\r\n```\r\n",
        "```sh\ncargo build\n```\n",
    );
    assert_eq!(crlf_code, 1);
    assert!(
        crlf_out.contains("\"summary\":{\"hunks\":0,\"marked\":0,\"unplaced\":2}"),
        "{crlf_out}"
    );
}

#[test]
fn receipt_space_json_double_dash_and_unknown_or_empty_format() {
    let (code, out, _) = diff_with(
        &["--receipt", "json", "--"],
        "rcpt-space-json",
        "Fee is $1.\n",
        "Fee is $2.\n",
    );
    assert_eq!(code, 1);
    assert!(out.contains("\"item\":\"$1\""), "{out}");
    assert!(out.contains("\"item\":\"$2\""), "{out}");

    let (code2, out2, _) = diff_with(
        &["--receipt", "markdown", "--receipt=json"],
        "rcpt-repeat",
        "Fee is $1.\n",
        "Fee is $2.\n",
    );
    assert_eq!(code2, 1);
    assert!(out2.contains("\"item\":\"$1\""), "{out2}");

    let (code3, out3, _) = diff_with(
        &["--receipt", "markdown", "--receipt"],
        "rcpt-repeat2",
        "Fee is $1.\n",
        "Fee is $2.\n",
    );
    assert_eq!(code3, 1);
    assert!(out3.contains("# Preservation receipt\n"), "{out3}");

    for bad in ["--receipt=xml", "--receipt="] {
        let (code, out, err) = diff_with(&[bad], "rcpt-bad", "Fee is $1.\n", "Fee is $2.\n");
        assert_eq!(code, 2, "{bad}");
        assert!(out.is_empty(), "{bad}");
        assert!(err.contains("unknown receipt format"), "{bad}: {err}");
    }
}

#[test]
fn receipt_does_not_consume_literal_format_filenames_or_post_double_dash_names() {
    let dir = std::env::temp_dir().join("laconic-check-diff-rcpt-named");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (name, body) in [
        ("markdown", "Fee is $1.\n"),
        ("json", "Fee is $1.\n"),
        ("edited.md", "Fee is $1.\n"),
        ("--receipt", "Fee is $1.\n"),
        ("has`tick.md", "Fee is $1.\n"),
    ] {
        std::fs::write(dir.join(name), body).unwrap();
    }
    let bin = env!("CARGO_BIN_EXE_laconic-check");

    let out = Command::new(bin)
        .current_dir(&dir)
        .args(["diff", "--receipt", "markdown", "edited.md"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("- Original: `markdown`\n")
    );

    let out = Command::new(bin)
        .current_dir(&dir)
        .args(["diff", "--receipt", "json", "--", "edited.md"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("- Original: `json`\n")
    );

    let out = Command::new(bin)
        .current_dir(&dir)
        .args(["diff", "edited.md", "--receipt", "json", "has`tick.md"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("\"edited\":\"has`tick.md\"")
    );

    let out = Command::new(bin)
        .current_dir(&dir)
        .args(["diff", "edited.md", "--receipt", "json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("- Edited: `json`\n")
    );

    let out = Command::new(bin)
        .current_dir(&dir)
        .args(["diff", "--receipt", "--", "--receipt", "has`tick.md"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("- Original: `--receipt`\n"), "{stdout}");
    assert!(stdout.contains("- Edited: `` has`tick.md ``\n"), "{stdout}");

    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn bash_diff_completion_handles_receipt_forms_and_double_dash() {
    let bin = env!("CARGO_BIN_EXE_laconic-check");
    let script_out = Command::new(bin)
        .args(["completions", "bash"])
        .output()
        .unwrap();
    assert_eq!(script_out.status.code(), Some(0));
    let script = String::from_utf8(script_out.stdout).unwrap();

    let dir = std::env::temp_dir().join("laconic-check-diff-bash-comp");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("sample.md"), "Keep.\n").unwrap();

    let harness = format!(
        "{script}\n\
         COMP_WORDS=(laconic-check diff --receipt \"=\"); COMP_CWORD=3; _laconic_check; echo \"split_empty=${{COMPREPLY[*]}}\"\n\
         COMP_WORDS=(laconic-check diff --receipt \"=\" \"j\"); COMP_CWORD=4; _laconic_check; echo \"split_j=${{COMPREPLY[*]}}\"\n\
         COMP_WORDS=(laconic-check diff --receipt=); COMP_CWORD=2; _laconic_check; echo \"unsplit_empty=${{COMPREPLY[*]}}\"\n\
         COMP_WORDS=(laconic-check diff --receipt=j); COMP_CWORD=2; _laconic_check; echo \"unsplit_j=${{COMPREPLY[*]}}\"\n\
         COMP_WORDS=(laconic-check diff --receipt \"\"); COMP_CWORD=3; _laconic_check; echo \"space_empty=${{COMPREPLY[*]}}\"\n\
         COMP_WORDS=(laconic-check diff -- --receipt \"=\" \"j\"); COMP_CWORD=5; _laconic_check; echo \"after_dd_eq=${{COMPREPLY[*]}}\"\n\
         COMP_WORDS=(laconic-check diff -- \"\"); COMP_CWORD=3; _laconic_check; echo \"after_dd_files=${{COMPREPLY[*]}}\"\n"
    );

    let mut child = Command::new("bash")
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(harness.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        out.status.success(),
        "bash failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("split_empty=markdown json\n"), "{stdout}");
    assert!(stdout.contains("split_j=json\n"), "{stdout}");
    assert!(
        stdout.contains("unsplit_empty=--receipt=markdown --receipt=json\n"),
        "{stdout}"
    );
    assert!(stdout.contains("unsplit_j=--receipt=json\n"), "{stdout}");
    let space_line = stdout
        .lines()
        .find(|l| l.starts_with("space_empty="))
        .unwrap();
    assert!(
        space_line.contains("markdown")
            && space_line.contains("json")
            && space_line.contains("sample.md"),
        "{space_line}"
    );
    assert!(stdout.contains("after_dd_eq=\n"), "{stdout}");
    assert!(stdout.contains("after_dd_files=sample.md\n"), "{stdout}");
}
