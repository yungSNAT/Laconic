# Fact checks on accounting briefs

`laconic-check preserve` and `laconic-check diff` compare an original with an edit. This page measures, on 40 fabricated Australian accounting briefs, how often each catches an edit that changes the meaning and how often each flags a paraphrase that changes none. The set and its test are in `tools/laconic-check/tests/`, so anyone can rerun the figures.

## The set

[`briefs.txt`](../tools/laconic-check/tests/briefs.txt) holds 40 short client-advice paragraphs on BAS, GST, FBT, Division 7A, super, trust distributions, depreciation, PAYG instalments and withholding, capital gains and similar work. Every client, person, firm, amount and date is invented, and each ABN fails the ABN checksum. Each brief has 2 edits:

- a meaning edit with exactly 1 change of one class: modality ('may' to 'will', 'must' to 'may'), scope ('all' to 'some', 'each' to 'most'), amount (`$4,780` to `$4,870`), date, negation (removed in 3 briefs, added in 3), entity (a party replaced or 2 parties swapped) or a dropped condition;
- a paraphrase that changes wording and order but no fact, amount, date, party, modality, scope or condition.

The classes and directions were chosen before any run, and no pair was dropped or changed after it.

## Method

Each command runs with its default options on each (original, edited) pair. A flag is exit status 1. A catch is a flagged meaning edit; an unwanted flag is a flagged paraphrase. Advisory `check` lines, such as `check name`, never change the exit status and are not counted as catches.

The figures are for `laconic-check` 0.7.0.

## Results

| Class | Briefs | `preserve` catches | `diff` catches | `preserve` unwanted flags | `diff` unwanted flags |
| --- | --- | --- | --- | --- | --- |
| Modality | 6 | 6 | 6 | 0 | 0 |
| Scope | 6 | 5 | 6 | 0 | 0 |
| Amount | 6 | 6 | 6 | 0 | 0 |
| Date | 6 | 6 | 6 | 0 | 0 |
| Negation | 6 | 3 | 6 | 1 | 1 |
| Entity | 5 | 0 | 0 | 0 | 0 |
| Condition | 5 | 5 | 5 | 0 | 0 |
| Total | 40 | 31 | 35 | 1 | 1 |

`diff` caught 35 of 40 meaning edits and `preserve` 31; each flagged 1 of 40 paraphrases. Each brief's `gap` line in `briefs.txt` explains its miss or unwanted flag:

- **Entity, both commands, 5 misses.** A name is advisory: `preserve` lists a lost or added name as `check name` or `check added name` and never fails on it. Three briefs got such a line. Brief 06 swaps 2 parties and keeps both names, so neither text loses one; brief 35 changes a 5-word company name, and a run of more than 3 capitalised words reads as a title, so neither got a line.
- **Negation and scope, `preserve` only, 4 misses.** An added negation (briefs 12, 25 and 39) and an added 'most' that replaces 'each' (brief 22) are additions, which fail `preserve` only with `--strict`; 'each' itself is not a tracked word. `diff` fails on every addition and caught all 4. The `--strict` option was not measured.
- **Paraphrase 19, both commands.** 'did not have PAYG withheld' became 'No PAYG was withheld'. 'Not' and 'no' count as separate words, so the paraphrase drops one and adds the other.

## Held-out set

[`heldout.txt`](../tools/laconic-check/tests/heldout.txt) holds 20 more briefs in the same format, weighted to the weakest classes above: 6 entity, 5 negation, 4 scope and 5 others. Several paraphrases reword a negation ('never' to 'at no time', 'did not claim' to 'made no claim') or shorten a party's name ('Ironbark Lane Pty Ltd' to 'Ironbark Lane'). The set was written and measured before any change it might inform and is never used to tune one.

| Class | Briefs | `preserve` catches | `diff` catches | `preserve` unwanted flags | `diff` unwanted flags |
| --- | --- | --- | --- | --- | --- |
| Modality | 1 | 1 | 1 | 0 | 0 |
| Scope | 4 | 3 | 4 | 2 | 3 |
| Amount | 1 | 1 | 1 | 1 | 1 |
| Date | 1 | 1 | 1 | 1 | 1 |
| Negation | 5 | 2 | 5 | 2 | 2 |
| Entity | 6 | 1 | 1 | 1 | 2 |
| Condition | 2 | 2 | 2 | 0 | 0 |
| Total | 20 | 11 | 15 | 7 | 9 |

Each brief's `gap` line in `heldout.txt` explains its miss or unwanted flag.

The checks do not read meaning. A clean result rules out these losses only; it does not prove the edit kept the meaning.

## Law in the set

Rates, thresholds and due dates of law appear only where they were checked on 6 December 2026:

- GST registration threshold of $75,000: [Registering for GST](https://www.ato.gov.au/businesses-and-organisations/gst-excise-and-indirect-taxes/gst/registering-for-gst).
- Quarterly BAS due 28 October for the September quarter and 28 February for the December quarter, with possible extra time when lodging through a registered agent: [Due dates for lodging and paying your BAS](https://www.ato.gov.au/businesses-and-organisations/preparing-lodging-and-paying/business-activity-statements-bas/due-dates-for-lodging-and-paying-your-bas).
- Super guarantee of 12% for 2026-27: [Super guarantee](https://www.ato.gov.au/tax-rates-and-codes/key-superannuation-rates-and-thresholds/super-guarantee).
- FBT rate of 47% and the FBT year ending 31 March: [Fringe benefits tax rates and thresholds](https://www.ato.gov.au/tax-rates-and-codes/fringe-benefits-tax-rates-and-thresholds).

Every other figure is the invented client's.

## Rerun

```bash
cargo test --manifest-path tools/laconic-check/Cargo.toml --test briefs
```

The test runs both commands on all 80 pairs, checks each exit status against the brief's `expect` line, checks that a `gap` line explains exactly the outcomes short of a catch with no unwanted flag, then rebuilds the table above and fails if this page does not show it. A change to either command that moves a figure fails the test until the brief and this page are updated.
