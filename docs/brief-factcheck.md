# Fact checks on accounting briefs

`laconic-check preserve` and `laconic-check diff` compare an original with an edit. This page measures, on 40 fabricated Australian accounting briefs, how often each catches an edit that changes the meaning and how often each flags a paraphrase that changes none. The set and its test are in `tools/laconic-check/tests/`, so anyone can rerun the figures.

## The set

[`briefs.txt`](../tools/laconic-check/tests/briefs.txt) holds 40 short client-advice paragraphs on BAS, GST, FBT, Division 7A, super, trust distributions, depreciation, PAYG instalments and withholding, capital gains and similar work. Every client, person, firm, amount and date is invented, and each ABN fails the ABN checksum. Each brief has 2 edits:

- a meaning edit with exactly 1 change of one class: modality ('may' to 'will', 'must' to 'may'), scope ('all' to 'some', 'each' to 'most'), amount (`$4,780` to `$4,870`), date, negation (removed in 3 briefs, added in 3), entity (a party replaced or 2 parties swapped) or a dropped condition;
- a paraphrase that changes wording and order but no fact, amount, date, party, modality, scope or condition.

The classes and directions were chosen before any run, and no pair was dropped or changed after it.

## Method

Each command runs with its default options on each (original, edited) pair. A flag is exit status 1. A catch is a flagged meaning edit; an unwanted flag is a flagged paraphrase. Advisory `check` lines, such as `check name`, never change the exit status and are not counted as catches.

The figures are for `laconic-check` 0.7.0 and for `main` with the changes listed under Unreleased in the changelog:

- **A party replaced or swapped fails.** When a sentence loses a clear name and the matching sentence of the edit has a clear name the original never had, both commands report `changed name` and fail; so do 2 clear names of a sentence given in the other order around the same words. A name is clear when it has a title (Mr, Ms, Mrs, Miss, Mx or Dr) or an entity's ending (Pty, Ltd, Limited, Inc, Proprietary, Trust, Nominees, Holdings, Partners or Super Fund), or when it is a run of 2 or more capitalised words inside a sentence. A run that opens a sentence, follows a colon or sits in bold or italics, and any name on a heading line (one that starts with '#', has no '.', '!' or '?', or has no lower-case letter), stays a `check` line, as every name was in 0.7.0.
- **A narrowed quantifier fails.** 'each', 'every' or 'all' replaced by 'most', 'some' or 'many' in the matching sentence is reported as `changed quantifier`; with `--loose` it is listed to check instead.
- **A reworded negation passes.** When each sentence keeps its number of negation words, 'not', 'no', 'never', 'none' and 'nothing' count as one class, so 'did not have PAYG withheld' to 'No PAYG was withheld' drops nothing.

An added negation still fails `preserve` only with `--strict`, and `diff` on every addition, as in 0.7.0. A rule that failed it by default, tried on the way, also failed rewrites the fact audit below counts as fully kept ('they lack the embodied experience' to 'they do not have the embodied experience'), so it was left out.

## Results

`main`:

| Class | Briefs | `preserve` catches | `diff` catches | `preserve` unwanted flags | `diff` unwanted flags |
| --- | --- | --- | --- | --- | --- |
| Modality | 6 | 6 | 6 | 0 | 0 |
| Scope | 6 | 6 | 6 | 0 | 0 |
| Amount | 6 | 6 | 6 | 0 | 0 |
| Date | 6 | 6 | 6 | 0 | 0 |
| Negation | 6 | 3 | 6 | 0 | 0 |
| Entity | 5 | 5 | 5 | 0 | 0 |
| Condition | 5 | 5 | 5 | 0 | 0 |
| Total | 40 | 37 | 40 | 0 | 0 |

`diff` caught all 40 meaning edits and `preserve` 37; neither flagged a paraphrase. `preserve` misses the 3 added negations (briefs 12, 25 and 39), which fail it only with `--strict`; each brief's `gap` line in `briefs.txt` says so. The `--strict` option was not measured.

0.7.0:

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

0.7.0 missed every entity edit. A name got at most a `check` line; brief 06, which swaps 2 parties and keeps both names, got none, nor did brief 35, whose 5-word company name reads as a title. It missed the 3 added negations and an added 'most' that replaces 'each' (brief 22) in `preserve`, and flagged paraphrase 19 in both commands, as 'not' and 'no' counted as separate words.

## Held-out set

[`heldout.txt`](../tools/laconic-check/tests/heldout.txt) holds 20 more briefs in the same format, weighted to the weakest classes above: 6 entity, 5 negation, 4 scope and 5 others. Several paraphrases reword a negation ('never' to 'at no time', 'did not claim' to 'made no claim') or shorten a party's name ('Ironbark Lane Pty Ltd' to 'Ironbark Lane'). The set was written and measured with 0.7.0 before any change it might inform, and is never used to tune one: the changes above were fixed first, then measured on it once.

`main`:

| Class | Briefs | `preserve` catches | `diff` catches | `preserve` unwanted flags | `diff` unwanted flags |
| --- | --- | --- | --- | --- | --- |
| Modality | 1 | 1 | 1 | 0 | 0 |
| Scope | 4 | 4 | 4 | 2 | 3 |
| Amount | 1 | 1 | 1 | 1 | 1 |
| Date | 1 | 1 | 1 | 1 | 1 |
| Negation | 5 | 2 | 5 | 0 | 0 |
| Entity | 6 | 5 | 5 | 1 | 2 |
| Condition | 2 | 2 | 2 | 0 | 0 |
| Total | 20 | 16 | 19 | 5 | 7 |

0.7.0:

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

With `main`, each remaining miss and unwanted flag has a `gap` line in `heldout.txt`; none comes from the changes above:

- **Misses.** h02 (both commands): the rent moves to a party the text already names, so no name is lost or added. h08, h09 and h11 (`preserve`): an added negation fails only with `--strict`.
- **Unwanted flags in both commands.** h04 and h15: 'Ms' after a year reads as milliseconds, so moving a date drops or adds a quantity. h14 and h15: 'every' and 'all' count as separate words. h17: the paraphrase drops 'after' ('After the $12,600' became 'leaving'). h18: it drops 'will' ('will be closed' became 'closes').
- **Unwanted flags in `diff` only.** h05 and h13: the paraphrase adds 'over 12 weeks' and 'All 4', and `diff` fails on every added tracked word.

These faults are left for a later change measured on a fresh set, so this one stays held out.

## Fact audit

The changes were measured on both cycles of the fact audit in [evals/README.md](../evals/README.md#fact-audit-agreement), against `laconic-check` 0.7.0 on the same machine on 6 December 2026. 0.7.0 gives the published figures in both cycles. No figure got worse:

| Cycle and documents | 0.7.0 | `main` |
| --- | --- | --- |
| 2026-10: 105 with a unit altered, failed | 105 | 105 |
| 2026-10: 258 with every unit kept, passed | 23 | 23 |
| 2026-10: 258 with every unit kept, passed with `--loose` | 64 | 64 |
| 2026-11: 82 with a unit altered, failed | 79 | 79 |
| 2026-11: 82 with a unit altered, failed with `--loose` | 76 | 76 |
| 2026-11: 248 with every unit kept, passed | 19 | 20 |
| 2026-11: 248 with every unit kept, passed with `--loose` | 51 | 52 |

The rows for altered numbers, quotations and names are unchanged in both cycles. The 2026-11 rewrite that now passes rewords a negation within its sentence.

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

The test runs both commands on all 120 pairs of both sets, checks each exit status against the brief's `expect` line, checks that a `gap` line explains exactly the outcomes short of a catch with no unwanted flag, then rebuilds the 2 `main` tables above and fails if this page does not show them. A change to either command that moves a figure fails the test until the brief and this page are updated.
