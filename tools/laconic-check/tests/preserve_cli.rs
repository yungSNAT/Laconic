// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `preserve` exit statuses: a drop fails, an addition fails only with `--strict`.

mod common;

use std::path::PathBuf;
use std::process::Command;

fn files(name: &str, original: &str, edited: &str) -> (PathBuf, PathBuf) {
    common::files("laconic-check", name, original, edited)
}

fn preserve(args: &[&str], (o, e): &(PathBuf, PathBuf)) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
        .arg("preserve")
        .args(args)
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
fn an_invented_figure_is_advisory_unless_strict() {
    let pair = files(
        "added",
        "Refund the fee.",
        "You must refund the $1,200 fee.",
    );
    let (code, out) = preserve(&[], &pair);
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "No tracked items dropped; meaning not checked.\nadded meaning word: 'must' (0 before, 1 after)\nadded number: $1,200\nlength: 3 to 6 words (200% of the original)\n"
    );
    assert_eq!(preserve(&["--strict"], &pair).0, 1);
}

#[test]
fn a_dropped_figure_fails_with_or_without_strict() {
    let pair = files("dropped", "Refund the $1,200 fee.", "Refund the fee.");
    let (code, out) = preserve(&[], &pair);
    assert_eq!(
        (code, out.as_str()),
        (
            1,
            "dropped number: $1,200\nlength: 4 to 3 words (75% of the original)\n"
        )
    );
    assert_eq!(preserve(&["--strict"], &pair).0, 1);
}

#[test]
fn a_faithful_edit_passes_strict() {
    let pair = files(
        "same",
        "Due on 15 April; it must not run.",
        "It must not run. Due on 15 April.",
    );
    assert_eq!(
        preserve(&["--strict"], &pair),
        (
            0,
            "No tracked items dropped; meaning not checked.\nlength: 8 to 8 words (100% of the original)\n"
                .into()
        )
    );
}

#[test]
fn loose_lists_a_lost_hedge_or_frequency_word_to_check_and_passes() {
    let pair = files("hedge", "It will often pass.", "It passes.");
    assert_eq!(preserve(&[], &pair).0, 1);
    assert_eq!(
        preserve(&["--loose", "--strict"], &pair),
        (
            0,
            "No tracked items dropped; meaning not checked.\ncheck meaning word: 'will' (1 before, 0 after)\ncheck meaning word: 'often' (1 before, 0 after)\nlength: 4 to 2 words (50% of the original)\n".into()
        )
    );
    // An added one can be an invented claim, and a swap adds one, so --strict fails on both.
    let swap = files("swap", "It often passes.", "It always passes.");
    assert_eq!(preserve(&["--loose"], &swap).0, 0);
    assert_eq!(preserve(&["--loose", "--strict"], &swap).0, 1);
}

#[test]
fn facts_fails_only_on_literal_facts_in_any_option_order() {
    let reworded = files(
        "facts-reworded",
        "You must not pay the $1,200 fee before 3 May.",
        "Hold the $1,200 fee until 3 May.",
    );
    assert_eq!(preserve(&[], &reworded).0, 1);
    assert_eq!(preserve(&["--loose"], &reworded).0, 1);
    let wanted = "No tracked items dropped; meaning not checked.\ncheck meaning word: 'not' (1 before, 0 after)\ncheck meaning word: 'must' (1 before, 0 after)\ncheck meaning word: 'before' (1 before, 0 after)\ncheck added meaning word: 'until' (0 before, 1 after)\nlength: 10 to 7 words (70% of the original)\n";
    for args in [
        &["--facts"][..],
        &["--facts", "--strict"],
        &["--facts", "--loose"],
        &["--loose", "--facts"],
        &["--facts", "--"],
    ] {
        assert_eq!(preserve(args, &reworded), (0, wanted.into()), "{args:?}");
    }
    let changed = files(
        "facts-changed",
        "Pay the $1,200 fee.",
        "Pay the $1,300 fee.",
    );
    assert_eq!(preserve(&["--facts"], &changed).0, 1);
    // An invented figure passes until --strict, as it does without --facts.
    let invented = files(
        "facts-invented",
        "Refund the fee.",
        "Refund the $1,200 fee.",
    );
    assert_eq!(preserve(&["--facts"], &invented).0, 0);
    assert_eq!(preserve(&["--facts", "--strict"], &invented).0, 1);
}

#[test]
fn an_option_after_the_separator_is_a_file() {
    let pair = files("separator", "Pay $5.", "Pay $5.");
    for option in ["--strict", "--loose", "--facts"] {
        // A third file is a usage error.
        assert_eq!(preserve(&["--", option], &pair).0, 2, "{option}");
    }
}

#[test]
fn a_dropped_name_is_advisory_even_with_strict() {
    let pair = files(
        "name",
        "Priya Nair approved the plan.",
        "The plan was approved.",
    );
    assert_eq!(
        preserve(&["--strict"], &pair),
        (
            0,
            "No tracked items dropped; meaning not checked.\ncheck name: Priya Nair\nlength: 5 to 4 words (80% of the original)\n".into()
        )
    );
}

#[test]
fn a_possible_reversal_is_advisory_even_with_strict() {
    // The edit keeps 1 'not', so only the reversal check sees the change.
    let pair = files(
        "reversal",
        "Do not delete the cache. Keep the logs.",
        "Delete the cache. Do not keep the logs.",
    );
    let (status, out) = preserve(&["--strict"], &pair);
    assert_eq!(status, 0, "{out}");
    assert!(
        out.contains("check reversal: 'delete' is no longer negated in \"Delete the cache.\"\n"),
        "{out}"
    );
}

#[test]
fn an_added_name_is_listed_and_passes_strict() {
    let pair = files(
        "added-name",
        "The plan was approved.",
        "The plan was approved by Jane Smith.",
    );
    assert_eq!(
        preserve(&["--strict"], &pair),
        (
            0,
            "No tracked items dropped; meaning not checked.\ncheck added name: Jane Smith\nlength: 4 to 7 words (175% of the original)\n".into()
        )
    );
}

#[test]
fn a_bracketed_percentage_or_a_temperature_in_degrees_fails_when_changed() {
    for (name, original, edited, expected) in [
        (
            "percent",
            "Margin was (5%).",
            "Margin was -5%.",
            "dropped number: 5%\nadded number: -5%\nlength: 3 to 3 words (100% of the original)\n",
        ),
        (
            "degrees",
            "Store below 25 degrees Celsius.",
            "Store below 25 degrees Fahrenheit.",
            "dropped quantity: 25 °C\nadded quantity: 25 °F\nlength: 5 to 5 words (100% of the original)\n",
        ),
    ] {
        assert_eq!(
            preserve(&[], &files(name, original, edited)),
            (1, expected.into()),
            "{original}"
        );
    }
}

#[test]
fn a_bracketed_aside_keeps_its_value_when_unbracketed() {
    let pair = files(
        "aside",
        "Turnout was high (62%) this year.",
        "Turnout was high at 62% this year.",
    );
    assert_eq!(
        preserve(&[], &pair),
        (
            0,
            "No tracked items dropped; meaning not checked.\nlength: 6 to 7 words (117% of the original)\n".into()
        )
    );
}

#[test]
fn a_missing_file_argument_is_a_usage_error() {
    let out = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
        .args(["preserve", "--strict", "only-one.md"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn strict_may_come_before_between_or_after_the_files() {
    let (o, e) = files("positions", "Refund the fee.", "Refund the $1,200 fee.");
    let bin = env!("CARGO_BIN_EXE_laconic-check");
    for args in [
        vec![
            "preserve",
            "--strict",
            o.to_str().unwrap(),
            e.to_str().unwrap(),
        ],
        vec![
            "preserve",
            o.to_str().unwrap(),
            "--strict",
            e.to_str().unwrap(),
        ],
        vec![
            "preserve",
            o.to_str().unwrap(),
            e.to_str().unwrap(),
            "--strict",
        ],
    ] {
        assert_eq!(
            Command::new(bin).args(&args).status().unwrap().code(),
            Some(1),
            "{args:?}"
        );
    }
    let extra = Command::new(bin)
        .args([
            "preserve",
            o.to_str().unwrap(),
            e.to_str().unwrap(),
            "third.md",
        ])
        .status()
        .unwrap();
    assert_eq!(extra.code(), Some(2));
}

#[test]
fn a_file_named_strict_is_read_after_the_option_terminator() {
    let dir = std::env::temp_dir().join(format!("laconic-check-{}-terminator", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("--strict"), "Refund the fee.").unwrap();
    std::fs::write(dir.join("edited.md"), "Refund the $1,200 fee.").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
        .current_dir(&dir)
        .args(["preserve", "--", "--strict", "edited.md"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("added number: $1,200")
    );
}

#[test]
fn mixed_drops_and_additions_report_both_and_fail() {
    let pair = files(
        "mixed",
        "It may run on 3 hosts.",
        "It must run on 4 hosts. It may.",
    );
    let (code, out) = preserve(&[], &pair);
    assert_eq!(code, 1);
    assert_eq!(
        out,
        "dropped number: 3\nadded meaning word: 'must' (0 before, 1 after)\nadded number: 4\nlength: 6 to 8 words (133% of the original)\n"
    );
}

#[test]
fn a_repeated_value_is_not_new_but_a_repeated_meaning_word_is() {
    let pair = files(
        "repeat",
        "Pay 5 now; it must clear.",
        "Pay 5 now and 5 later; it must clear and must post.",
    );
    let (code, out) = preserve(&["--strict"], &pair);
    assert_eq!(code, 1);
    assert_eq!(
        out,
        "No tracked items dropped; meaning not checked.\nadded meaning word: 'must' (1 before, 2 after)\nlength: 6 to 12 words (200% of the original)\n"
    );
}

#[test]
fn standard_input_serves_one_side_only() {
    use std::io::Write;
    let (o, _) = files("stdin", "Refund the fee.", "");
    let bin = env!("CARGO_BIN_EXE_laconic-check");
    let mut child = Command::new(bin)
        .args(["preserve", o.to_str().unwrap(), "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"Refund the $1,200 fee.")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("added number: $1,200")
    );
    // Closed standard input, so a regression fails here instead of waiting.
    let both = Command::new(bin)
        .args(["preserve", "-", "-"])
        .stdin(std::process::Stdio::null())
        .status()
        .unwrap();
    assert_eq!(both.code(), Some(2));
}

/// `preserve` with default flags: its exit code and whether its output has `line`.
fn changed(name: &str, original: &str, edited: &str, line: &str) -> (i32, bool) {
    let (code, out) = preserve(&[], &files(name, original, edited));
    (code, out.lines().any(|l| l == line))
}

#[test]
fn a_clear_party_replaced_or_swapped_fails() {
    for (name, original, edited, line) in [
        (
            "entity",
            "We paid Pindlewick Studio Pty Ltd on 3 May.",
            "We paid Rimu Studio Pty Ltd on 3 May.",
            "changed name: 'Pindlewick Studio Pty Ltd' to 'Rimu Studio Pty Ltd'",
        ),
        (
            "trust",
            "Ngata Family Trust owns the units.",
            "Hika Family Trust owns the units.",
            "changed name: 'Ngata Family Trust' to 'Hika Family Trust'",
        ),
        (
            "person",
            "The invoice went to Mr Tane Hika last week.",
            "The invoice went to Ms Aroha Hika last week.",
            "changed name: 'Mr Tane Hika' to 'Ms Aroha Hika'",
        ),
        (
            "inside",
            "The refund went to Kauri Lane last week.",
            "The refund went to Totara Row last week.",
            "changed name: 'Kauri Lane' to 'Totara Row'",
        ),
        (
            "party-swap",
            "Pindlewick Studio Pty Ltd paid Zibberlong Holdings Pty Ltd for the lease.",
            "Zibberlong Holdings Pty Ltd paid Pindlewick Studio Pty Ltd for the lease.",
            "changed name: 'Pindlewick Studio Pty Ltd' and 'Zibberlong Holdings Pty Ltd' swapped",
        ),
    ] {
        assert_eq!(changed(name, original, edited, line), (1, true), "{name}");
    }
}

#[test]
fn a_name_in_a_heading_label_or_sentence_opening_is_only_listed() {
    for (name, original, edited) in [
        (
            "heading",
            "## Instant Results\n\nIt works.",
            "## Immediate Results\n\nIt works.",
        ),
        (
            "no-stop",
            "Paid to Kauri Lane on time\n",
            "Paid to Totara Row on time\n",
        ),
        ("capitals", "KAURI LANE PAID.", "TOTARA ROW PAID."),
        ("title-label", "Pay Mr Smith $30", "Pay Mr Jones $30"),
        (
            "opening",
            "Dear Hiring Manager, thank you.",
            "Dear Hiring Committee, thank you.",
        ),
        (
            "colon",
            "Benefits: Instant Results today.",
            "Benefits: Immediate Results today.",
        ),
        (
            "bold-label",
            "* **Easy Setup, Instant Results:** It works.",
            "* **Quick Setup, Immediate Results:** It works.",
        ),
        (
            "list-order",
            "We paid Kauri Lane Pty Ltd and Totara Row Pty Ltd.",
            "We paid Totara Row Pty Ltd and Kauri Lane Pty Ltd.",
        ),
    ] {
        let (code, out) = preserve(&[], &files(name, original, edited));
        assert_eq!(code, 0, "{name}: {out}");
        assert!(!out.contains("changed name"), "{name}: {out}");
    }
}

#[test]
fn a_narrowed_quantifier_fails_but_each_meaning_apiece_does_not_count() {
    assert_eq!(
        changed(
            "each-most",
            "Each of the 5 trucks passed the inspection.",
            "Most of the 5 trucks passed the inspection.",
            "changed quantifier: narrowed in \"Most of the 5 trucks passed the inspection.\"",
        ),
        (1, true)
    );
    // '$40 each' is a price apiece; the edit keeps the meaning.
    let apiece = files(
        "each-apiece",
        "The 5 trucks cost $40 each to inspect.",
        "Each of the 5 trucks costs $40 to inspect.",
    );
    assert_eq!(preserve(&[], &apiece).0, 0);
}

/// Negation rewordings that also change another word, one 'original => edit' pair a line: a
/// party, an amount, a date, a new agent, a dropped 'on time', a word from another sentence and
/// a pronoun changed or dropped. Each negation word counts on its own, so both commands fail.
const NEGATION_CHANGED: &str = "\
The company has never paid the employee. => The company has not ever paid the supplier.
The company has never paid a million dollars in tax. => The company has not ever paid a billion dollars in tax.
The company has never lodged a return in the first quarter. => The company has not ever lodged a return in the second quarter.
No interest was charged on the director's loan. => The lender did not charge interest on the director's loan.
The company has never paid the employee on time. => The company has not ever paid the employee.
The company never paid the employee. The supplier was paid. => The company has not ever paid the employee or the supplier. The supplier was paid.
The company has never paid his invoice. => The company has not ever paid her invoice.
The company has never paid his invoice. => The company has not ever paid an invoice.";

/// `command` with default options on a pair in its own folder: its exit code and output.
fn run(command: &str, name: &str, original: &str, edited: &str) -> (i32, String) {
    let (o, e) = files(&format!("{command}-{name}"), original, edited);
    let out = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
        .args([command, o.to_str().unwrap(), e.to_str().unwrap()])
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
    )
}

#[test]
fn a_reworded_negation_that_changes_another_word_fails() {
    for command in ["preserve", "diff"] {
        for (i, line) in NEGATION_CHANGED.lines().enumerate() {
            let (original, edited) = line.split_once(" => ").unwrap();
            let (code, out) = run(command, &format!("changed-{i}"), original, edited);
            assert_eq!(code, 1, "{command} {line}\n{out}");
        }
    }
}

/// A name inside a sentence given an inline link, a reference link, a footnote mark or a link
/// on part of it, one 'original => edit' pair a line. The party is the same.
const MARKED_NAMES: &str = "\
The notice came from the Australian Taxation Office on 3 May. => The notice came from the [Australian Taxation Office](https://www.ato.gov.au) on 3 May.
We paid Kauri Lane on 3 May. => We paid [Kauri Lane][1] on 3 May.
We paid Kauri Lane on 3 May. => We paid Kauri Lane[^1] on 3 May.
We paid Kauri Lane on 3 May. => We paid [Kauri](https://example.com) Lane on 3 May.";

#[test]
fn a_link_or_footnote_mark_on_a_name_changes_no_party() {
    for command in ["preserve", "diff"] {
        for (i, line) in MARKED_NAMES.lines().enumerate() {
            let (original, edited) = line.split_once(" => ").unwrap();
            let (code, out) = run(command, &format!("marked-{i}"), original, edited);
            assert!(!out.contains("changed name"), "{command} {line}\n{out}");
            // `diff` fails on the added link target or number, as in 0.7.0.
            assert!(command == "diff" || code == 0, "{command} {line}\n{out}");
        }
        for (tag, original, edited, expected) in [
            (
                "marked-party",
                "We paid [Kauri Lane](https://example.com/pay) on 3 May.",
                "We paid [Totara Row](https://example.com/pay) on 3 May.",
                "changed name: 'Kauri Lane' to 'Totara Row'",
            ),
            (
                "plain-to-linked-party",
                "We paid Kauri Lane on 3 May.",
                "We paid [Totara Row](https://example.com/pay) on 3 May.",
                "changed name: 'Kauri Lane' to 'Totara Row'",
            ),
            (
                "qualified-party",
                "We paid Kauri Lane(NSW) on 3 May.",
                "We paid Kauri Lane(Vic) on 3 May.",
                "changed name: 'Kauri Lane(NSW)' to 'Kauri Lane(Vic)'",
            ),
            (
                "slash-party",
                "We paid Kauri/Totara Row on 3 May.",
                "We paid Kauri/Rimu Row on 3 May.",
                "changed name: 'Kauri/Totara Row' to 'Kauri/Rimu Row'",
            ),
            (
                "tagged-party",
                "We paid Kauri <span>Lane</span> on 3 May.",
                "We paid Totara <span>Row</span> on 3 May.",
                "changed name: 'Kauri Lane' to 'Totara Row'",
            ),
            (
                "short-sentence",
                "We paid Kauri Lane on 3 May.",
                "We paid Totara Row on 3 May.",
                "changed name: 'Kauri Lane' to 'Totara Row'",
            ),
            (
                "opening-title",
                "Pay Mr Smith $30 each month.",
                "Pay Mr Jones $30 each month.",
                "changed name: 'Mr Smith' to 'Mr Jones'",
            ),
            (
                "split-link-party",
                "We paid [Kauri](https://a.example) Lane on 3 May.",
                "We paid [Totara](https://b.example) Row on 3 May.",
                "changed name: 'Kauri Lane' to 'Totara Row'",
            ),
        ] {
            let (code, out) = run(command, tag, original, edited);
            assert_eq!(code, 1, "{command} {tag}\n{out}");
            assert!(out.contains(expected), "{command} {tag}\n{out}");
        }
    }
}

#[test]
fn an_added_negation_fails_only_with_strict() {
    let pair = files(
        "negation-added",
        "The objection was accepted.",
        "The objection was not accepted.",
    );
    assert_eq!(preserve(&[], &pair).0, 0);
    assert_eq!(preserve(&["--strict"], &pair).0, 1);
}
