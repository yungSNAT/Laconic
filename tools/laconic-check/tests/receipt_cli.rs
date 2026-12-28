// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Receipt formats, filenames and shell completion for the diff command.

mod common;

use std::process::Command;

use common::{files, folder};

fn diff_with(extra: &[&str], name: &str, original: &str, edited: &str) -> (i32, String, String) {
    let (o, e, _dir) = files(name, original, edited);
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
}

#[test]
fn receipt_json_distinguishes_deleted_unchanged_and_unplaced_items() {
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
    let dir = folder(
        "diff-rcpt-named",
        &[
            ("markdown", "Fee is $1.\n"),
            ("json", "Fee is $1.\n"),
            ("edited.md", "Fee is $1.\n"),
            ("--receipt", "Fee is $1.\n"),
            ("has`tick.md", "Fee is $1.\n"),
        ],
    );
    let bin = env!("CARGO_BIN_EXE_laconic-check");
    let receipt = |args: &[&str]| {
        let out = Command::new(bin)
            .current_dir(&dir)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{args:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    for (args, expected) in [
        (
            &["diff", "--receipt", "markdown", "edited.md"][..],
            "- Original: `markdown`\n",
        ),
        (
            &["diff", "--receipt", "json", "--", "edited.md"][..],
            "- Original: `json`\n",
        ),
        (
            &["diff", "edited.md", "--receipt", "json", "has`tick.md"][..],
            "\"edited\":\"has`tick.md\"",
        ),
        (
            &["diff", "edited.md", "--receipt", "json"][..],
            "- Edited: `json`\n",
        ),
    ] {
        let stdout = receipt(args);
        assert!(stdout.contains(expected), "{args:?}: {stdout}");
    }
    let stdout = receipt(&["diff", "--receipt", "--", "--receipt", "has`tick.md"]);
    assert!(stdout.contains("- Original: `--receipt`\n"), "{stdout}");
    assert!(stdout.contains("- Edited: `` has`tick.md ``\n"), "{stdout}");
}

#[cfg(unix)]
#[test]
fn bash_diff_completion_handles_receipt_forms_and_double_dash() {
    use std::io::Write;
    use std::process::Stdio;

    let bin = env!("CARGO_BIN_EXE_laconic-check");
    let script_out = Command::new(bin)
        .args(["completions", "bash"])
        .output()
        .unwrap();
    assert_eq!(script_out.status.code(), Some(0));
    let script = String::from_utf8(script_out.stdout).unwrap();

    let dir = folder("diff-bash-comp", &[("sample.md", "Keep.\n")]);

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
    assert!(
        out.status.success(),
        "bash failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_receipt_completions(&stdout);
}

#[cfg(unix)]
fn assert_receipt_completions(stdout: &str) {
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
