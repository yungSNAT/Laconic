// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `lint` exit statuses, filters and project file, and the exit-status table in README.md.

use std::path::Path;

mod common;

use common::*;

#[test]
fn fails_only_on_more_failing_findings_than_allowed() {
    let dir = folder(
        "count",
        &[
            ("two.md", TWO),
            ("clean.md", "The colour is red.\n"),
            ("advisory.md", "It could potentially rain.\n"),
        ],
    );
    assert_eq!(lint(&dir, &["clean.md"]).0, 0);
    assert_eq!(lint(&dir, &["advisory.md"]).0, 0);
    assert_eq!(lint(&dir, &["two.md"]).0, 1);
    assert_eq!(lint(&dir, &["--max-findings", "1", "two.md"]).0, 1);
    assert_eq!(lint(&dir, &["--max-findings=2", "two.md"]).0, 0);
    assert_eq!(lint(&dir, &["--warn", "two.md"]).0, 0);
}

#[test]
fn filters_drop_findings_before_they_are_counted() {
    let dir = folder(
        "filters",
        &[("mixed.md", "The color is red, e.g. crimson.\n")],
    );
    let (code, out, _) = lint(&dir, &["--disable", "us-spelling", "mixed.md"]);
    assert_eq!(
        (code, out.as_str()),
        (
            1,
            "mixed.md:1:19: latin: Latin abbreviation; write 'for example' or 'that is'\n"
        )
    );
    let (code, out, _) = lint(&dir, &["--only", "us-spelling", "mixed.md"]);
    assert_eq!(code, 1);
    assert!(out.starts_with("mixed.md:1:5: us-spelling: "), "{out}");
    assert_eq!(
        lint(
            &dir,
            &[
                "--only",
                "us-spelling",
                "--disable",
                "us-spelling",
                "mixed.md"
            ]
        )
        .0,
        0
    );
}

#[test]
fn reads_the_project_file_in_the_current_directory() {
    let with = folder(
        "project",
        &[
            ("two.md", TWO),
            (".laconic-check", "# house rules\ndisable = us-spelling\n"),
        ],
    );
    assert_eq!(lint(&with, &["two.md"]), (0, String::new(), String::new()));
    assert_eq!(lint(&with, &["--config", "two.md", "two.md"]).0, 2);
    let without = folder("no-project", &[("two.md", TWO)]);
    assert_eq!(lint(&without, &["two.md"]).0, 1);
}

#[test]
fn accepted_words_in_the_project_file_are_not_flagged() {
    let dir = folder(
        "accept",
        &[
            ("two.md", TWO),
            (".laconic-check", "accept = color\naccept = flavor\n"),
        ],
    );
    assert_eq!(lint(&dir, &["two.md"]), (0, String::new(), String::new()));
    std::fs::write(dir.join("capital.md"), "Color is red.\n").unwrap();
    let (code, out, _) = lint(&dir, &["capital.md"]);
    assert_eq!(code, 1);
    assert!(out.starts_with("capital.md:1:1: us-spelling: "), "{out}");
}

#[test]
fn usage_settings_and_read_errors_exit_2() {
    let dir = folder(
        "errors",
        &[("two.md", TWO), (".laconic-check", "severity = high\n")],
    );
    for args in [
        &[][..],
        &["--disable", "us-spellings", "two.md"],
        &["--colour", "two.md"],
        &["missing.md"],
        &["two.md"],
    ] {
        let (code, out, err) = lint(&dir, args);
        assert_eq!((code, out.as_str()), (2, ""), "{args:?}");
        assert!(!err.is_empty(), "{args:?}");
    }
}

#[test]
fn an_unreadable_file_is_reported_and_the_rest_are_still_linted() {
    let dir = folder("unreadable", &[("two.md", TWO)]);
    let (code, out, err) = lint(&dir, &["missing.md", "two.md", "--warn"]);
    assert_eq!(code, 2);
    assert_eq!(out.lines().count(), 2, "{out}");
    assert!(out.starts_with("two.md:1:5: us-spelling: "), "{out}");
    assert!(err.starts_with("missing.md: "), "{err}");
    let (code, out, _) = lint(&dir, &["--json", "two.md", "missing.md"]);
    assert_eq!(code, 2);
    assert!(
        out.ends_with("],\"failing\":2,\"suppressed\":0}\n"),
        "{out}"
    );
}

#[test]
fn json_reports_every_finding_and_the_counts() {
    let quiet = "<!-- laconic-check-disable-next-line us-spelling -->\nThe flavor is sweet.\n";
    let dir = folder("json", &[("two.md", TWO), ("quiet.md", quiet)]);
    let (code, out, _) = lint(&dir, &["--json", "two.md", "quiet.md", "two.md"]);
    assert_eq!(code, 1);
    let finding = |line: usize, column: usize, message: &str| {
        format!(
            r#"{{"file":"two.md","line":{line},"column":{column},"rule":"us-spelling","advisory":false,"severity":"warning","confidence":"high","message":"{message}","url":"https://github.com/yungSNAT/Laconic/blob/main/docs/rules.md#us-spelling"}}"#
        )
    };
    let color = finding(1, 5, "'color': Australian form is 'colour'");
    let flavor = finding(3, 5, "'flavor': Australian form is 'flavour'");
    let scope = laconic_check::lint::SCOPE_NOTE;
    assert_eq!(
        out,
        format!(
            r#"{{"scope":"{scope}","findings":[{color},{flavor},{color},{flavor}],"failing":4,"suppressed":1}}"#
        ) + "\n"
    );
    let clean = folder("json-clean", &[("clean.md", "Fine.\n")]);
    assert_eq!(
        lint(&clean, &["--json", "clean.md"]),
        (
            0,
            format!(r#"{{"scope":"{scope}","findings":[],"failing":0,"suppressed":0}}"#) + "\n",
            String::new()
        )
    );
}

#[test]
fn a_commit_message_is_linted_without_its_comments_or_diff() {
    let dir = folder(
        "commit-msg",
        &[(
            "COMMIT_EDITMSG",
            "fix: stop the flavor\n\n# Changes to be committed: color\n\
             # ------------------------ >8 ------------------------\n+color\n",
        )],
    );
    let (code, out, _) = lint(&dir, &["--commit-msg", "COMMIT_EDITMSG"]);
    assert_eq!(code, 1);
    assert_eq!(out.lines().count(), 1, "{out}");
    assert!(
        out.starts_with("COMMIT_EDITMSG:1:15: us-spelling: "),
        "{out}"
    );
}

/// docs/checker.md's exit-status table lists exactly the statuses `main.rs` can return.
#[test]
fn the_readme_lists_every_exit_status() {
    let checker = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/checker.md"
    ))
    .unwrap();
    let table: Vec<&str> = checker
        .lines()
        .skip_while(|line| !line.starts_with("| Exit status |"))
        .skip(2)
        .take_while(|line| line.starts_with('|'))
        .map(|row| row.split('|').nth(1).unwrap().trim())
        .collect();
    let main = include_str!("../src/main.rs");
    let mut codes: Vec<&str> = main
        .split("ExitCode::from(")
        .skip(1)
        .map(|rest| rest.split(')').next().unwrap())
        .collect();
    if main.contains("ExitCode::SUCCESS") {
        codes.push("0");
    }
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(table, codes);
}

/// Golden outputs: `tests/golden/<case>.out` holds `lint`'s exact output on
/// `tests/golden/input.md` for each case, so any change to either format fails here. To
/// update them after a deliberate change, run `LACONIC_WRITE_GOLDEN=1 cargo test golden`.
#[test]
fn golden_outputs_are_unchanged() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let mut changed = Vec::new();
    for (case, args, status) in [
        ("text", &[][..], 1),
        ("json", &["--json"], 1),
        (
            "only",
            &["--json", "--only", "us-spelling,stacked-hedge"],
            1,
        ),
    ] {
        let args: Vec<&str> = args.iter().copied().chain(["input.md"]).collect();
        let (code, out, err) = lint(&dir, &args);
        assert_eq!((code, err.as_str()), (status, ""), "{case}");
        let path = dir.join(format!("{case}.out"));
        if std::env::var_os("LACONIC_WRITE_GOLDEN").is_some() {
            std::fs::write(&path, &out).unwrap();
        } else if std::fs::read_to_string(&path)
            .map(|s| s.replace("\r\n", "\n"))
            .ok()
            != Some(out)
        {
            changed.push(case);
        }
    }
    assert!(changed.is_empty(), "golden outputs differ: {changed:?}");
}

#[test]
fn broken_link_checks_relative_targets_from_the_current_folder_when_enabled() {
    let dir = folder(
        "links",
        &[
            ("guide.md", "# Use it\n\nSee [there](#use-it).\n"),
            (
                "index.md",
                "See [the guide](guide.md#use-it), [gone](missing.md) and [no](guide.md#nope).\n",
            ),
        ],
    );
    let only = [
        "--only",
        "broken-link,broken-anchor",
        "index.md",
        "guide.md",
    ];
    let (code, out, err) = lint(&dir, &only);
    assert_eq!((code, err.as_str()), (1, ""));
    let rules: Vec<&str> = out
        .lines()
        .map(|l| l.split(": ").nth(1).unwrap_or(""))
        .collect();
    assert_eq!(rules, ["broken-link", "broken-link"], "{out}");
    assert!(out.contains("index.md:1:"), "{out}");
    // Off by default: the default rule set reports neither.
    let (_, out, _) = lint(&dir, &["index.md"]);
    assert!(!out.contains("broken-link"), "{out}");
}

#[test]
fn broken_anchor_checks_attribute_tags_between_tilde_markers_in_html_blocks() {
    let dir = folder(
        "tilde-attrs",
        &[
            (
                "div.md",
                "<div>\n~~~\n<a href=\"#missing\">bad</a>\n~~~\n</div>\n",
            ),
            (
                "span.md",
                "<span>\n~~~\n<img src=\"#missing\">\n~~~\n</span>\n",
            ),
            (
                "valid-div.md",
                "<div id=\"ok\">\n~~~\n<a href=\"#ok\">ok</a>\n~~~\n</div>\n",
            ),
            (
                "valid-span.md",
                "<span id=\"ok\">\n~~~\n<a href=\"#ok\">ok</a>\n~~~\n</span>\n",
            ),
            ("fenced.md", "~~~\n<img src=\"#missing\">\n~~~\n"),
        ],
    );
    for file in ["div.md", "span.md"] {
        let (code, out, err) = lint(&dir, &["--only", "broken-anchor", file]);
        assert_eq!((code, err.as_str()), (1, ""), "{file}: {out}");
        assert_eq!(out.lines().count(), 1, "{file}: {out}");
        assert!(
            out.contains(&format!("{file}:3:")) && out.contains("broken-anchor"),
            "{file}: {out}"
        );
    }
    for file in ["valid-div.md", "valid-span.md", "fenced.md"] {
        let (code, out, err) = lint(&dir, &["--only", "broken-anchor", file]);
        assert_eq!(
            (code, out.as_str(), err.as_str()),
            (0, "", ""),
            "{file}: {out}"
        );
    }
}

#[test]
fn prints_findings_before_waiting_for_standard_input() {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    use std::sync::mpsc;
    use std::time::Duration;

    let dir = folder("stdin-order", &[("note.md", "The color is red.\n")]);
    let mut child = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
        .current_dir(&dir)
        .args(["lint", "--only", "us-spelling", "note.md", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let (send, receive) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let _ = send.send(BufReader::new(stdout).lines().next());
    });
    // Keep stdin open until we see the first result. Waiting then closes it even on timeout.
    let first = receive.recv_timeout(Duration::from_secs(10));
    let status = child.wait().unwrap();
    reader.join().unwrap();
    std::fs::remove_file(dir.join("note.md")).unwrap();
    assert!(dir.read_dir().unwrap().next().is_none());
    drop(dir);
    let line = first
        .expect("no finding before stdin closed")
        .unwrap()
        .unwrap();
    assert!(line.starts_with("note.md:1:5: us-spelling: "), "{line}");
    assert_eq!(status.code(), Some(1));
}

#[test]
fn broken_pipe_does_not_panic_and_keeps_exit_status() {
    use std::io::Read;
    use std::process::{Command, Stdio};

    let many = "The color is red.\n".repeat(20_000);
    let dir = folder("broken-pipe", &[("many.md", &many)]);
    for (args, expected_code, expected_err) in [
        (&["many.md"][..], 1, None),
        (&["--warn", "many.md"], 0, None),
        (&["--json", "many.md"], 1, None),
        (&["--warn", "many.md", "missing.md"], 2, Some("missing.md")),
    ] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
            .current_dir(&dir)
            .arg("lint")
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdout = child.stdout.take().unwrap();
        let mut buf = [0u8; 64];
        assert!(stdout.read(&mut buf).unwrap() > 0, "{args:?}");
        drop(stdout);
        let mut stderr = String::new();
        child
            .stderr
            .take()
            .unwrap()
            .read_to_string(&mut stderr)
            .unwrap();
        let code = child.wait().unwrap().code().unwrap();
        assert_eq!(code, expected_code, "{args:?}: stderr={stderr}");
        assert!(!stderr.contains("panicked"), "{args:?}: stderr={stderr}");
        match expected_err {
            Some(needle) => assert!(stderr.contains(needle), "{args:?}: stderr={stderr}"),
            None => assert!(stderr.is_empty(), "{args:?}: stderr={stderr}"),
        }
    }
}

#[test]
fn bom_disable_directive_reports_no_fix() {
    let no_fix =
        laconic_check::lint::lint("\u{feff}<!-- laconic-check-disable-next-line -->\nFine text.\n");
    assert_eq!(no_fix.len(), 1, "{no_fix:?}");
    assert_eq!((no_fix[0].line, no_fix[0].column), (1, 2));
    assert!(no_fix[0].fix.is_none());
}
