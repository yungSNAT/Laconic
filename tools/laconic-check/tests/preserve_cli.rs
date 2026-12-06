// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `preserve` exit statuses: a drop fails, an addition fails only with `--strict`.

use std::path::PathBuf;
use std::process::Command;

fn files(name: &str, original: &str, edited: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("laconic-check-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (o, e) = (dir.join("original.md"), dir.join("edited.md"));
    std::fs::write(&o, original).unwrap();
    std::fs::write(&e, edited).unwrap();
    (o, e)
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
            "We paid Kowhai Studio Pty Ltd on 3 May.",
            "We paid Rimu Studio Pty Ltd on 3 May.",
            "changed name: 'Kowhai Studio Pty Ltd' to 'Rimu Studio Pty Ltd'",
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
            "swap",
            "Kowhai Studio Pty Ltd paid Rimu Holdings Pty Ltd for the lease.",
            "Rimu Holdings Pty Ltd paid Kowhai Studio Pty Ltd for the lease.",
            "changed name: 'Kowhai Studio Pty Ltd' and 'Rimu Holdings Pty Ltd' swapped",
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

#[test]
fn a_negation_reworded_in_its_sentence_passes_but_one_moved_fails() {
    let (code, out) = preserve(
        &[],
        &files(
            "negation-reworded",
            "The $900 payment did not have tax withheld from it.",
            "No tax was withheld from the $900 payment.",
        ),
    );
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("meaning word"), "{out}");
    let (code, out) = preserve(
        &[],
        &files(
            "negation-moved",
            "No rent was paid in May. The bond was refunded in June.",
            "Rent was paid in May. The bond was never refunded in June.",
        ),
    );
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("dropped meaning word: 'no' (1 before, 0 after)\n"),
        "{out}"
    );
}

/// Negation rewordings that keep the meaning: both commands pass and list each to check.
const NEGATION_KEPT: &[(&str, &str)] = &[
    (
        "The contractor did not have PAYG withheld from the invoice.",
        "No PAYG was withheld from the contractor's invoice.",
    ),
    (
        "Mr Jolliffe did not claim a deduction for his home office.",
        "Mr Jolliffe made no claim for a home office deduction.",
    ),
    (
        "Ms Ferreira never received the distribution from the trust.",
        "At no time did Ms Ferreira receive the distribution from the trust.",
    ),
    (
        "No GST is payable on the sale of the business.",
        "GST is not payable on the sale of the business.",
    ),
    (
        "There is nothing to report for the September quarter.",
        "There isn't anything to report for the September quarter.",
    ),
    (
        "The company has never lodged a late return.",
        "The company has not ever lodged a late return.",
    ),
    (
        "No interest was charged on the director's loan.",
        "Interest was not charged on the director's loan.",
    ),
    (
        "The fund holds no crypto assets.",
        "The fund does not hold crypto assets.",
    ),
    (
        "No director has signed the minutes.",
        "None of the directors has signed the minutes.",
    ),
    (
        "The client did not receive a refund for 2025-26.",
        "The client received no refund for 2025-26.",
    ),
    (
        "No more than 5 employees were paid late.",
        "Not more than 5 employees were paid late.",
    ),
];

/// Negation rewordings that change the meaning: both commands fail, as 0.7.0 did.
const NEGATION_CHANGED: &[(&str, &str)] = &[
    (
        "No employees were paid late.",
        "Not many employees were paid late.",
    ),
    (
        "No GST is payable on the sale.",
        "GST is not yet payable on the sale.",
    ),
    (
        "The company has never paid a franked dividend.",
        "The company has not paid a franked dividend this year.",
    ),
    (
        "The loan was not repaid by 30 June, and interest was charged.",
        "The loan was repaid by 30 June, and no interest was charged.",
    ),
    (
        "Nothing in the deed permits the trustee to lend.",
        "Not everything in the deed permits the trustee to lend.",
    ),
    (
        "None of the directors signed the minutes.",
        "Not all of the directors signed the minutes.",
    ),
    (
        "The company is not required to lodge a return.",
        "No company is required to lodge a return.",
    ),
    (
        "No tax was withheld from the payment.",
        "Almost none of the tax was withheld from the payment.",
    ),
    (
        "The invoice no longer includes GST.",
        "The invoice does not include GST.",
    ),
    (
        "The trustee did not make a resolution, so the beneficiaries were assessed.",
        "The trustee made a resolution, so none of the beneficiaries were assessed.",
    ),
    (
        "Payment is not necessarily due by 28 July.",
        "No payment is due by 28 July.",
    ),
    (
        "A director has not signed the minutes.",
        "No director has signed the minutes.",
    ),
    // A reworded negation beside another change: a party, an amount, a date, a new agent.
    (
        "The company has never paid the employee.",
        "The company has not ever paid the supplier.",
    ),
    (
        "The company has never paid a million dollars in tax.",
        "The company has not ever paid a billion dollars in tax.",
    ),
    (
        "The company has never lodged a return in the first quarter.",
        "The company has not ever lodged a return in the second quarter.",
    ),
    (
        "No interest was charged on the director's loan.",
        "The lender did not charge interest on the director's loan.",
    ),
    (
        "The company has never paid the employee on time.",
        "The company has not ever paid the employee.",
    ),
    (
        "The company never paid the employee. The supplier was paid.",
        "The company has not ever paid the employee or the supplier. The supplier was paid.",
    ),
    (
        "The company has never paid his invoice.",
        "The company has not ever paid her invoice.",
    ),
];

#[test]
fn a_negation_reworded_passes_with_a_check_line_only_when_it_denies_the_same_thing() {
    let run = |command: &str, name: String, (original, edited): (&str, &str)| {
        let (o, e) = files(&name, original, edited);
        let out = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
            .args([command, o.to_str().unwrap(), e.to_str().unwrap()])
            .output()
            .unwrap();
        (
            out.status.code().unwrap(),
            String::from_utf8(out.stdout).unwrap(),
        )
    };
    for command in ["preserve", "diff"] {
        for (i, &pair) in NEGATION_KEPT.iter().enumerate() {
            let (code, out) = run(command, format!("{command}-kept-{i}"), pair);
            assert_eq!(code, 0, "{command} {pair:?}\n{out}");
            assert!(
                out.contains("\ncheck negation: '"),
                "{command} {pair:?}\n{out}"
            );
        }
        for (i, &pair) in NEGATION_CHANGED.iter().enumerate() {
            let (code, out) = run(command, format!("{command}-changed-{i}"), pair);
            assert_eq!(code, 1, "{command} {pair:?}\n{out}");
            assert!(!out.contains("check negation"), "{command} {pair:?}\n{out}");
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
