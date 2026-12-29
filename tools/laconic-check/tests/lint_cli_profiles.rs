// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Lint profiles, output formats, metrics and statistics.

use std::path::Path;

use laconic_check::mcp::{Json, parse};

mod common;

use common::*;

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

    assert_profile_overrides(&dir);
}

fn assert_profile_overrides(dir: &Path) {
    // Explicit `--only` enables `unglossed-term` even without a profile, and `--disable` wins.
    let (code, out, _) = lint(dir, &["--only", "unglossed-term", "term.md"]);
    assert_eq!(code, 0);
    assert!(out.contains("unglossed-term"), "{out}");
    assert_eq!(
        lint(
            dir,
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
    let (code, out, err) = lint(dir, &["--profile", "memo", "term.md"]);
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(err.contains("unknown profile 'memo'"), "{err}");

    // SARIF respects profile severity promotion (`warning` instead of `note`).
    let (code, out, _) = lint(dir, &["--sarif", "--profile", "chat", "hedge.md"]);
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
    assert_json_findings(&dir);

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

fn assert_json_findings(dir: &Path) {
    // `--format json` reads `laconic.toml`, protects 'deep dive', emits severity + confidence + scope.
    let (code, out, err) = lint(dir, &["--format", "json", "draft.md"]);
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
}

/// Invented text: 2 `us-spelling` findings, 1 `latin`, 1 advisory `stacked-hedge` and a
/// made-up name the statistics must never repeat.
const COUNTED: &str =
    "The color is red, e.g. crimson.\n\nThe flavor of Quillmoor could potentially be sweet.\n";

#[test]
fn statistics_count_findings_by_rule_without_changing_output_or_exit_status() {
    let dir = folder("statistics", &[("counted.md", COUNTED)]);
    // Most first, a tie in alphabetical order and the advisory finding counted.
    let table = "rule           findings\nus-spelling    2\nlatin          1\nstacked-hedge  1\n";
    for args in [&["--sarif"][..], &["--warn"], &["--metrics"], &[]] {
        let (code, out, err) = lint(&dir, &[args, &["counted.md"]].concat());
        assert_eq!(err, "", "{args:?}");
        let counted = lint(&dir, &[args, &["--statistics", "counted.md"]].concat());
        assert_eq!(counted, (code, out, table.to_owned()), "{args:?}");
    }
    let (code, plain, _) = lint(&dir, &["--json", "counted.md"]);
    let (counted_code, counted, err) = lint(&dir, &["--json", "--statistics", "counted.md"]);
    assert_eq!((counted_code, err.as_str()), (code, ""));
    let Json::Object(mut members) = parse(&counted).unwrap() else {
        panic!("not an object: {counted}");
    };
    let (key, statistics) = members.pop().unwrap();
    assert_eq!(
        (key.as_str(), Json::Object(members)),
        ("statistics", parse(&plain).unwrap())
    );
    assert_eq!(
        laconic_check::mcp::to_string(&statistics),
        r#"[{"rule":"us-spelling","findings":2},{"rule":"latin","findings":1},{"rule":"stacked-hedge","findings":1}]"#
    );
}

#[test]
fn statistics_sum_across_files_and_count_only_kept_findings() {
    let dir = folder(
        "statistics-files",
        &[
            ("counted.md", COUNTED),
            ("more.md", "The color is blue.\n"),
            ("clean.md", "The colour is red.\n"),
        ],
    );
    let (_, _, err) = lint(&dir, &["--statistics", "counted.md", "more.md"]);
    assert_eq!(
        err,
        "rule           findings\nus-spelling    3\nlatin          1\nstacked-hedge  1\n"
    );
    let (_, _, err) = lint(
        &dir,
        &["--disable", "us-spelling", "--statistics", "counted.md"],
    );
    assert_eq!(
        err,
        "rule           findings\nlatin          1\nstacked-hedge  1\n"
    );
    // A clean file prints the header alone, or an empty array under `--json`.
    assert_eq!(
        lint(&dir, &["--statistics", "clean.md"]),
        (0, String::new(), "rule  findings\n".to_owned())
    );
    let (_, out, _) = lint(&dir, &["--json", "--statistics", "clean.md"]);
    assert_eq!(
        at(&parse(&out).unwrap(), &["statistics"]),
        &Json::Array(Vec::new())
    );
    // Each entry holds a rule name and a count only, so no text from the file can appear.
    let (_, out, _) = lint(&dir, &["--json", "--statistics", "counted.md", "more.md"]);
    for row in array(at(&parse(&out).unwrap(), &["statistics"])) {
        let Json::Object(members) = row else {
            panic!("not an object: {row:?}");
        };
        let keys: Vec<&str> = members.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["rule", "findings"]);
    }
}

#[test]
fn sample_profiles_rules_without_changing_output_or_exit_status() {
    let dir = folder(
        "sample",
        &[
            ("counted.md", COUNTED),
            ("more.md", "The color is blue.\n"),
            ("clean.md", "The colour is red.\n"),
            ("numbers.md", "1 \u{2014} 2\n"),
        ],
    );
    let files = ["counted.md", "more.md", "clean.md"];
    // Most hits first, a tie in alphabetical order, 2 examples at most and the advisory
    // finding counted; the rate is per 1,000 of the 23 words in all 3 files.
    let table = "\
sample: files 3, words 23
rule            hits  files  per 1,000 words  examples
us-spelling        3      2           130.43  counted.md:1: The color is red, e.g. crimson.
                                              counted.md:3: The flavor of Quillmoor could potentially be sweet.
latin              1      1            43.48  counted.md:1: The color is red, e.g. crimson.
stacked-hedge      1      1            43.48  counted.md:3: The flavor of Quillmoor could potentially be sweet.
";
    for args in [&["--sarif"][..], &["--warn"], &["--metrics"], &[]] {
        let (code, out, err) = lint(&dir, &[args, &files].concat());
        assert_eq!(err, "", "{args:?}");
        let sampled = lint(&dir, &[args, &["--sample"], &files].concat());
        assert_eq!(sampled, (code, out, table.to_owned()), "{args:?}");
    }
    // Text without words has no rate.
    assert_eq!(
        lint(&dir, &["--sample", "numbers.md"]).2,
        "sample: files 1, words 0\nrule      hits  files  per 1,000 words  examples\n\
         em-dash      1      1                -  numbers.md:1: 1 \u{2014} 2\n"
    );
    assert_sample_json(&dir);
}

fn assert_sample_json(dir: &Path) {
    let (code, plain, _) = lint(dir, &["--json", "counted.md", "numbers.md"]);
    let (sampled_code, sampled, err) =
        lint(dir, &["--json", "--sample", "counted.md", "numbers.md"]);
    assert_eq!((sampled_code, err.as_str()), (code, ""));
    let Json::Object(mut members) = parse(&sampled).unwrap() else {
        panic!("not an object: {sampled}");
    };
    let (key, sample) = members.pop().unwrap();
    assert_eq!(
        (key.as_str(), Json::Object(members)),
        ("sample", parse(&plain).unwrap())
    );
    assert_eq!(
        laconic_check::mcp::to_string(&sample),
        concat!(
            r#"{"schema":1,"files":2,"words":15,"rules":["#,
            r#"{"rule":"us-spelling","hits":2,"files":1,"per_1000_words":133.33,"examples":["#,
            r#"{"file":"counted.md","line":1,"text":"The color is red, e.g. crimson."},"#,
            r#"{"file":"counted.md","line":3,"text":"The flavor of Quillmoor could potentially be sweet."}]},"#,
            r#"{"rule":"em-dash","hits":1,"files":1,"per_1000_words":66.67,"examples":["#,
            r#"{"file":"numbers.md","line":1,"text":"1 — 2"}]},"#,
            r#"{"rule":"latin","hits":1,"files":1,"per_1000_words":66.67,"examples":["#,
            r#"{"file":"counted.md","line":1,"text":"The color is red, e.g. crimson."}]},"#,
            r#"{"rule":"stacked-hedge","hits":1,"files":1,"per_1000_words":66.67,"examples":["#,
            r#"{"file":"counted.md","line":3,"text":"The flavor of Quillmoor could potentially be sweet."}]}]}"#
        )
    );
}

/// A line with 2 hits of a rule gives 1 example, and the same line number in another file
/// gives its own.
#[test]
fn sample_examples_are_distinct_lines_by_file() {
    let dir = folder(
        "sample-lines",
        &[
            ("twice.md", "The color and flavor.\n"),
            ("once.md", "The color.\n"),
        ],
    );
    let (_, out, _) = lint(&dir, &["--json", "--sample", "twice.md", "once.md"]);
    let json = parse(&out).unwrap();
    let rules = array(at(&json, &["sample", "rules"]));
    let row = rules
        .iter()
        .find(|row| string(at(row, &["rule"])) == "us-spelling")
        .unwrap();
    assert_eq!(
        laconic_check::mcp::to_string(at(row, &["examples"])),
        concat!(
            r#"[{"file":"twice.md","line":1,"text":"The color and flavor."},"#,
            r#"{"file":"once.md","line":1,"text":"The color."}]"#
        )
    );
}

/// Whatever the filters, each rule with a kept finding is profiled with every finding and file.
#[test]
fn sample_counts_every_kept_finding_of_every_rule() {
    let dir = folder(
        "sample-every",
        &[
            ("counted.md", COUNTED),
            ("more.md", "The color is blue \u{2014} \"very\" blue.\n"),
            ("project.cfg", "[rules]\nquill: Quillmoor = Quillwood\n"),
        ],
    );
    for args in [
        &[][..],
        &["--profile", "report"],
        &["--disable", "us-spelling"],
        &["--config", "project.cfg"],
    ] {
        let (_, out, _) = lint(
            &dir,
            &[args, &["--json", "--sample", "counted.md", "more.md"]].concat(),
        );
        let json = parse(&out).unwrap();
        let mut found = std::collections::BTreeMap::new();
        for f in array(at(&json, &["findings"])) {
            let entry = found
                .entry(string(at(f, &["rule"])).to_owned())
                .or_insert((0, std::collections::BTreeSet::new()));
            entry.0 += 1;
            entry.1.insert(string(at(f, &["file"])).to_owned());
        }
        let profiled: std::collections::BTreeMap<_, _> = array(at(&json, &["sample", "rules"]))
            .iter()
            .map(|row| {
                let count = |key| match at(row, &[key]) {
                    Json::Number(n) => n.parse::<usize>().unwrap(),
                    other => panic!("not a number: {other:?}"),
                };
                let rule = string(at(row, &["rule"])).to_owned();
                (rule, (count("hits"), count("files")))
            })
            .collect();
        let found: std::collections::BTreeMap<_, _> = found
            .into_iter()
            .map(|(rule, (hits, files))| (rule, (hits, files.len())))
            .collect();
        assert!(!found.is_empty(), "{args:?}");
        assert!(args.first() != Some(&"--config") || found.contains_key("project/quill"));
        assert_eq!(profiled, found, "{args:?}");
    }
}
