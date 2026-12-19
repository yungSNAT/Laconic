// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `lint` exit statuses, filters and project file, and the exit-status table in README.md.

use std::path::Path;

use laconic_check::mcp::{Json, parse};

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

/// README.md's exit-status table lists exactly the statuses `main.rs` can return.
#[test]
fn the_readme_lists_every_exit_status() {
    let readme =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../README.md")).unwrap();
    let table: Vec<&str> = readme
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
fn profiles_adjust_rule_enablement_and_severity_without_changing_default_lint() {
    let dir = folder(
        "profiles",
        &[
            ("hedge.md", "It could potentially rain.\n"),
            ("number.md", "We ran three tests.\n"),
            ("term.md", "We reviewed the QBR.\n"),
            (
                "bold.md",
                "- **One:** first.\n- **Two:** second.\n- **Three:** third.\n",
            ),
            (
                "doc_rules.md",
                "We track healthcare and health-care.\n\nThe BOM said Bureau of Meteorology (BOM) agrees.\n",
            ),
            ("dashes.md", "Supply rose - slowly. Demand fell - fast.\n"),
        ],
    );
    // Default lint leaves advisory findings passing and opt-in rules off.
    assert_eq!(lint(&dir, &["hedge.md"]).0, 0);
    assert_eq!(lint(&dir, &["term.md"]), (0, String::new(), String::new()));

    // `chat` tightens bold labels, stacked hedges and clause dashes to failing, and relaxes
    // document-wide consistency rules.
    assert_eq!(lint(&dir, &["--profile", "chat", "bold.md"]).0, 1);
    assert_eq!(lint(&dir, &["--profile", "chat", "hedge.md"]).0, 1);
    assert_eq!(lint(&dir, &["--profile", "chat", "dashes.md"]).0, 1);
    assert_eq!(
        lint(&dir, &["--profile=chat", "doc_rules.md"]),
        (0, String::new(), String::new())
    );

    // `docs` relaxes bold labels, technical terms and number words.
    assert_eq!(
        lint(&dir, &["--profile", "docs", "bold.md"]),
        (0, String::new(), String::new())
    );
    assert_eq!(lint(&dir, &["--profile", "docs", "number.md"]).0, 0);
    assert_eq!(
        lint(&dir, &["--profile", "docs", "term.md"]),
        (0, String::new(), String::new())
    );

    // `email`, `report` and `essay` enable `unglossed-term` (advisory) and tighten register rules.
    for profile in ["email", "report", "essay"] {
        let (code, out, err) = lint(&dir, &["--profile", profile, "term.md"]);
        assert_eq!((code, err.as_str()), (0, ""), "{profile}");
        assert!(out.contains("unglossed-term"), "{profile}: {out}");
    }
    assert_eq!(lint(&dir, &["--profile", "email", "hedge.md"]).0, 1);
    assert_eq!(lint(&dir, &["--profile", "report", "doc_rules.md"]).0, 1);
    assert_eq!(lint(&dir, &["--profile", "essay", "dashes.md"]).0, 1);

    // Explicit `--only` enables `unglossed-term` even without a profile, and `--disable` wins.
    let (code, out, _) = lint(&dir, &["--only", "unglossed-term", "term.md"]);
    assert_eq!(code, 0);
    assert!(out.contains("unglossed-term"), "{out}");
    assert_eq!(
        lint(
            &dir,
            &[
                "--profile",
                "report",
                "--disable",
                "unglossed-term",
                "term.md"
            ]
        ),
        (0, String::new(), String::new())
    );

    // Invalid profile exits 2.
    let (code, out, err) = lint(&dir, &["--profile", "memo", "term.md"]);
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(err.contains("unknown profile 'memo'"), "{err}");

    // SARIF respects profile severity promotion (`warning` instead of `note`).
    let (code, out, _) = lint(&dir, &["--sarif", "--profile", "chat", "hedge.md"]);
    assert_eq!(code, 1);
    let log = parse(&out).unwrap();
    let result = at(&log, &["runs", "0", "results", "0"]);
    assert_eq!(string(at(result, &["level"])), "warning");
}

#[test]
fn metrics_reports_per_file_and_overall_summaries_in_text_and_json() {
    let dir = folder(
        "metrics",
        &[
            (
                "a.md",
                "Bring logs, metrics and traces. The implementation improves clarity.\n",
            ),
            ("b.md", "Plain prose stays short.\n"),
        ],
    );
    // Single file plain text: prints file metrics, no redundant overall line.
    let (code, out, err) = lint(&dir, &["--metrics", "a.md"]);
    assert_eq!((code, err.as_str()), (0, ""));
    assert_eq!(out.lines().count(), 1, "{out}");
    assert!(
        out.starts_with("metrics: a.md: words=9 sentences=2 "),
        "{out}"
    );
    assert!(out.contains("triads=1"), "{out}");

    // Multi-file plain text: prints per-file lines plus overall summary.
    let (code, out, err) = lint(&dir, &["--metrics", "a.md", "b.md"]);
    assert_eq!((code, err.as_str()), (0, ""));
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 3, "{out}");
    assert!(lines[0].starts_with("metrics: a.md: "));
    assert!(lines[1].starts_with("metrics: b.md: "));
    assert!(lines[2].starts_with("metrics: overall: words=13 sentences=3 "));

    // JSON output includes `metrics.files` and `metrics.overall`.
    let (code, out, err) = lint(&dir, &["--json", "--metrics", "a.md", "b.md"]);
    assert_eq!((code, err.as_str()), (0, ""));
    let report = parse(&out).unwrap();
    let files = array(at(&report, &["metrics", "files"]));
    assert_eq!(files.len(), 2);
    assert_eq!(string(at(&files[0], &["file"])), "a.md");
    assert_eq!(
        at(&report, &["metrics", "overall", "words"]),
        &Json::Number("13".into())
    );
    assert_eq!(
        at(&report, &["metrics", "overall", "triads"]),
        &Json::Number("1".into())
    );

    // `--sarif` and `--metrics` cannot be combined.
    let (code, out, err) = lint(&dir, &["--sarif", "--metrics", "a.md"]);
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(err.contains("--sarif and --metrics"), "{err}");
}

#[test]
fn format_flag_confidence_scope_protect_and_substance_rules_work_end_to_end() {
    let dir = folder(
        "substance-protect",
        &[
            (
                "laconic.toml",
                "profile = \"report\"\n[protect]\nphrases = [\"deep dive\"]\n",
            ),
            (
                "draft.md",
                "We did a deep dive. It saves thousands of hours and is best-in-class. Studies show TBD.\n",
            ),
            ("chat.md", "Define clean gates and seams before coding.\n"),
        ],
    );
    // `--format json` reads `laconic.toml`, protects 'deep dive', emits severity + confidence + scope.
    let (code, out, err) = lint(&dir, &["--format", "json", "draft.md"]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    let doc = parse(&out).expect("valid JSON");
    assert_eq!(
        string(at(&doc, &["scope"])),
        laconic_check::lint::SCOPE_NOTE
    );
    let items = array(at(&doc, &["findings"]));
    let pairs: Vec<(&str, &str, &str)> = items
        .iter()
        .map(|f| {
            (
                string(at(f, &["rule"])),
                string(at(f, &["severity"])),
                string(at(f, &["confidence"])),
            )
        })
        .collect();
    assert!(
        pairs.contains(&("unanchored-magnitude", "note", "low")),
        "{pairs:?}"
    );
    assert!(
        pairs.contains(&("unattributed-superlative", "note", "medium")),
        "{pairs:?}"
    );
    assert!(
        pairs.contains(&("unnamed-evidence", "note", "medium")),
        "{pairs:?}"
    );
    assert!(
        pairs.contains(&("ai-placeholder", "note", "high")),
        "{pairs:?}"
    );
    assert!(
        !pairs.iter().any(|(r, _, _)| *r == "stock-phrase"),
        "{pairs:?}"
    );

    // `--format sarif` emits separate confidence property and non-authorship scope note.
    let (code, sarif_out, err) = lint(&dir, &["--format=sarif", "draft.md"]);
    assert_eq!((code, err.as_str()), (0, ""), "{sarif_out}");
    let log = parse(&sarif_out).expect("valid SARIF");
    assert_eq!(
        string(at(&log, &["runs", "0", "properties", "scope"])),
        laconic_check::lint::SCOPE_NOTE
    );
    let first = &array(at(&log, &["runs", "0", "results"]))[0];
    string(at(first, &["properties", "confidence"]));
    string(at(first, &["properties", "severity"]));

    // Chat profile tightens `chat-filler` ('gates and seams') to a failing finding without `(advisory)`.
    let (code, out, err) = lint(&dir, &["--profile", "chat", "chat.md"]);
    assert_eq!((code, err.as_str()), (1, ""), "{out}");
    assert!(out.contains("chat-filler"), "{out}");
    assert!(!out.contains("(advisory)"), "{out}");

    // Docs profile relaxes `number-word` to advisory and tags its text message `(advisory)`.
    std::fs::write(dir.join("num.md"), "We ran three tests.\n").unwrap();
    let (code, out, err) = lint(&dir, &["--profile", "docs", "num.md"]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(
        out.contains("number-word") && out.contains("(advisory)"),
        "{out}"
    );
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

/// Invented text: 2 `us-spelling` findings, 1 `latin` and a made-up name the profile must
/// never repeat.
const SAMPLED: &str = "The color is red, e.g. crimson.\n\nThe flavor of Quillmoor is sweet.\n";

/// The words of `SAMPLED` that a profile must not contain.
const SAMPLED_WORDS: &[&str] = &["Quillmoor", "color", "flavor", "crimson", "e.g.", "sweet"];

/// The JSON document without its `profile` member, and that member.
fn split_profile(out: &str) -> (Json, Json) {
    let Json::Object(mut members) = parse(out).unwrap() else {
        panic!("not an object: {out}");
    };
    let index = members.iter().position(|(k, _)| k == "profile").unwrap();
    let profile = members.remove(index).1;
    (Json::Object(members), profile)
}

/// Each rule's count among the findings of an unsampled `--json` run, most first and then by
/// name.
fn expected_counts(out: &str) -> Vec<(String, usize)> {
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for finding in array(at(&parse(out).unwrap(), &["findings"])) {
        *counts
            .entry(string(at(finding, &["rule"])).to_owned())
            .or_default() += 1;
    }
    let mut counts: Vec<(String, usize)> = counts.into_iter().collect();
    counts.sort_by_key(|a| std::cmp::Reverse(a.1));
    counts
}

fn number(value: &Json) -> u128 {
    match value {
        Json::Number(n) => n.parse().unwrap(),
        _ => panic!("not a number: {value:?}"),
    }
}

#[test]
fn sample_reports_counts_by_rule_without_changing_findings_or_exit_status() {
    let dir = folder("sample", &[("sampled.md", SAMPLED)]);
    let (code, json, _) = lint(&dir, &["--json", "sampled.md"]);
    assert_eq!(code, 1);
    let expected = expected_counts(&json);
    assert_eq!(expected[0], ("us-spelling".to_owned(), 2), "{expected:?}");
    assert!(expected.contains(&("latin".to_owned(), 1)), "{expected:?}");

    // Text: standard output and the exit status match byte for byte; the profile is on
    // standard error.
    let plain = lint(&dir, &["sampled.md"]);
    let (code, out, err) = lint(&dir, &["--sample", "sampled.md"]);
    assert_eq!((code, out.as_str()), (plain.0, plain.1.as_str()));
    assert_eq!(plain.2, "");
    let lines: Vec<&str> = err.lines().collect();
    assert_eq!(lines.len(), expected.len() + 2, "{err}");
    assert_eq!(
        lines[0].split_whitespace().collect::<Vec<_>>(),
        ["rule", "findings"]
    );
    // Counts line up under the header's 'findings'.
    let column = lines[0].find("findings").unwrap();
    let rows: Vec<(String, usize)> = lines[1..=expected.len()]
        .iter()
        .map(|line| {
            let (rule, n) = line.split_at(column);
            (rule.trim_end().to_owned(), n.parse().unwrap())
        })
        .collect();
    assert_eq!(rows, expected);
    let time = lines[expected.len() + 1]
        .strip_prefix("lint time: ")
        .and_then(|rest| rest.strip_suffix(" us for all rules (one shared pass)"))
        .unwrap_or_else(|| panic!("{err}"));
    time.parse::<u128>().unwrap();

    // JSON: the document matches apart from the added `profile`, which lists the same counts.
    let (code, sampled, err) = lint(&dir, &["--json", "--sample", "sampled.md"]);
    assert_eq!((code, err.as_str()), (1, ""));
    let (rest, profile) = split_profile(&sampled);
    assert_eq!(rest, parse(&json).unwrap());
    let rows: Vec<(String, usize)> = array(at(&profile, &["rules"]))
        .iter()
        .map(|row| {
            let n = number(at(row, &["findings"])) as usize;
            (string(at(row, &["rule"])).to_owned(), n)
        })
        .collect();
    assert_eq!(rows, expected);
    number(at(&profile, &["elapsed_us"]));

    // Other outputs and exit statuses are unchanged too.
    for args in [&["--sarif"][..], &["--warn"], &["--metrics"]] {
        let plain = lint(&dir, &[args, &["sampled.md"]].concat());
        let sampled = lint(&dir, &[args, &["--sample", "sampled.md"]].concat());
        assert_eq!((sampled.0, &sampled.1), (plain.0, &plain.1), "{args:?}");
    }
}

#[test]
fn sample_profile_holds_rule_names_counts_and_durations_only() {
    let dir = folder("sample-only", &[("sampled.md", SAMPLED)]);
    let (_, _, err) = lint(&dir, &["--sample", "sampled.md"]);
    let (_, json, _) = lint(&dir, &["--json", "sampled.md"]);
    let rules: Vec<String> = expected_counts(&json).into_iter().map(|(r, _)| r).collect();
    // Every line is the header, a rule name and a count, or the time.
    for line in err.lines().skip(1) {
        let words: Vec<&str> = line.split_whitespace().collect();
        let row = matches!(&words[..], [rule, n]
            if rules.iter().any(|r| r == rule) && n.bytes().all(|b| b.is_ascii_digit()));
        assert!(row || line.starts_with("lint time: "), "{line}");
    }
    let (_, sampled, _) = lint(&dir, &["--json", "--sample", "sampled.md"]);
    let (_, profile) = split_profile(&sampled);
    let Json::Object(members) = &profile else {
        panic!("{profile:?}");
    };
    let keys: Vec<&str> = members.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, ["rules", "elapsed_us"]);
    for row in array(at(&profile, &["rules"])) {
        let Json::Object(members) = row else {
            panic!("{row:?}");
        };
        let keys: Vec<&str> = members.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["rule", "findings"]);
    }
    let profile = laconic_check::mcp::to_string(&profile);
    for word in SAMPLED_WORDS {
        assert!(!err.contains(word), "{word} in {err}");
        assert!(!profile.contains(word), "{word} in {profile}");
    }
}
