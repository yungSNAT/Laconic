// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Runs `preserve` and `diff` on every pair in `briefs.txt` and in the held-out `heldout.txt`,
//! fabricated accounting briefs each with a meaning edit and a paraphrase, and checks each exit
//! status against the recorded one. It then rebuilds each set's class table and checks that
//! `docs/brief-factcheck.md` shows it, so the published figures cannot drift from what the
//! checker does.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

const CLASSES: [&str; 7] = [
    "modality",
    "scope",
    "amount",
    "date",
    "negation",
    "entity",
    "condition",
];

/// One brief: its fields by name.
type Brief = BTreeMap<String, String>;

fn briefs(text: &str) -> Vec<Brief> {
    // A checkout may turn the line ends into CRLF.
    text.replace("\r\n", "\n")
        .split("\n\n")
        .map(|block| {
            block
                .lines()
                .filter(|line| !line.starts_with('#'))
                .map(|line| {
                    let (key, value) = line.split_once(": ").unwrap();
                    (key.to_string(), value.to_string())
                })
                .collect::<Brief>()
        })
        .filter(|brief| !brief.is_empty())
        .collect()
}

/// `flag` when the command exits 1 on the pair, `pass` when it exits 0.
fn outcome(args: &[&str], dir: &Path, original: &str, edited: &str) -> &'static str {
    let (o, e) = (dir.join("original.md"), dir.join("edited.md"));
    std::fs::write(&o, format!("{original}\n")).unwrap();
    std::fs::write(&e, format!("{edited}\n")).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
        .args(args)
        .arg(o)
        .arg(e)
        .output()
        .unwrap();
    match out.status.code().unwrap() {
        0 => "pass",
        1 => "flag",
        code => panic!("{} exited {code}", args.join(" ")),
    }
}

#[test]
fn every_pair_gives_its_recorded_outcome_and_the_docs_show_the_table() {
    check_set("briefs", include_str!("briefs.txt"), 40);
}

#[test]
fn every_held_out_pair_gives_its_recorded_outcome_and_the_docs_show_its_table() {
    check_set("heldout", include_str!("heldout.txt"), 20);
}

/// Runs every pair of one set, checks each outcome and gap note, and checks that the docs page
/// shows the set's class table.
fn check_set(name: &str, text: &str, count: usize) {
    let dir = std::env::temp_dir().join(format!("laconic-check-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let briefs = briefs(text);
    assert_eq!(briefs.len(), count);
    // Per class: briefs, then catches and unwanted flags for `preserve`, `preserve --strict` and `diff`.
    let mut table: BTreeMap<&str, [usize; 5]> = BTreeMap::new();
    let mut strict_table: BTreeMap<&str, [usize; 3]> = BTreeMap::new();
    for brief in &briefs {
        let (id, class) = (&brief["id"], brief["class"].as_str());
        assert!(CLASSES.contains(&class), "{id}: unknown class {class}");
        let got = [
            outcome(&["preserve"], &dir, &brief["original"], &brief["meaning"]),
            outcome(&["diff"], &dir, &brief["original"], &brief["meaning"]),
            outcome(
                &["preserve"],
                &dir,
                &brief["original"],
                &brief["paraphrase"],
            ),
            outcome(&["diff"], &dir, &brief["original"], &brief["paraphrase"]),
        ];
        assert_eq!(got.join(" "), brief["expect"], "brief {id}");
        // A gap note explains exactly the outcomes short of ideal: a missed edit or a flagged
        // paraphrase.
        let ideal = got == ["flag", "flag", "pass", "pass"];
        assert_eq!(brief.contains_key("gap"), !ideal, "brief {id}: gap note");
        let row = table.entry(class).or_default();
        row[0] += 1;
        for (i, result) in got.iter().enumerate() {
            row[i + 1] += usize::from(*result == "flag");
        }
        let strict_row = strict_table.entry(class).or_default();
        strict_row[0] += 1;
        strict_row[1] += usize::from(
            outcome(
                &["preserve", "--strict"],
                &dir,
                &brief["original"],
                &brief["meaning"],
            ) == "flag",
        );
        strict_row[2] += usize::from(
            outcome(
                &["preserve", "--strict"],
                &dir,
                &brief["original"],
                &brief["paraphrase"],
            ) == "flag",
        );
    }
    let mut total = [0; 5];
    let mut lines = vec![
        "| Class | Briefs | `preserve` catches | `diff` catches | `preserve` unwanted flags | `diff` unwanted flags |".to_string(),
        "| --- | --- | --- | --- | --- | --- |".to_string(),
    ];
    for class in CLASSES {
        let row = table[class];
        total.iter_mut().zip(row).for_each(|(t, n)| *t += n);
        lines.push(row_line(&(class[..1].to_uppercase() + &class[1..]), row));
    }
    lines.push(row_line("Total", total));
    let mut strict_total = [0; 3];
    let mut strict_lines = vec![
        "| Class | Briefs | `preserve --strict` catches | `preserve --strict` unwanted flags |"
            .to_string(),
        "| --- | --- | --- | --- |".to_string(),
    ];
    for class in CLASSES {
        let row = strict_table[class];
        strict_total.iter_mut().zip(row).for_each(|(t, n)| *t += n);
        strict_lines.push(strict_row_line(
            &(class[..1].to_uppercase() + &class[1..]),
            row,
        ));
    }
    strict_lines.push(strict_row_line("Total", strict_total));
    let docs = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/brief-factcheck.md"),
    )
    .unwrap()
    .replace("\r\n", "\n");
    let table = lines.join("\n");
    assert!(
        docs.contains(&table),
        "docs table differs; expected:\n{table}"
    );
    let strict_doc = strict_lines.join("\n");
    assert!(
        docs.contains(&strict_doc),
        "docs strict table differs; expected:\n{strict_doc}"
    );
}

fn row_line(name: &str, row: [usize; 5]) -> String {
    let cells: Vec<String> = row.iter().map(usize::to_string).collect();
    format!("| {name} | {} |", cells.join(" | "))
}

fn strict_row_line(name: &str, row: [usize; 3]) -> String {
    let cells: Vec<String> = row.iter().map(usize::to_string).collect();
    format!("| {name} | {} |", cells.join(" | "))
}
