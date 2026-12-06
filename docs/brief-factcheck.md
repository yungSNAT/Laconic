# Fact checks on accounting briefs

`laconic-check preserve` and `laconic-check diff` compare an original with an edit. This page measures, on 40 fabricated Australian accounting briefs, how often each catches an edit that changes the meaning and how often each flags a paraphrase that changes none. The set and its test are in `tools/laconic-check/tests/`, so anyone can rerun the figures.

## The set

[`briefs.txt`](../tools/laconic-check/tests/briefs.txt) holds 40 short client-advice paragraphs on BAS, GST, FBT, Division 7A, super, trust distributions, depreciation, PAYG instalments and withholding, capital gains and similar work. Every client, person, firm, amount and date is invented, and each ABN fails the ABN checksum. Each brief has 2 edits:

- a meaning edit with exactly 1 change of one class: modality ('may' to 'will', 'must' to 'may'), scope ('all' to 'some', 'each' to 'most'), amount (`$4,780` to `$4,870`), date, negation (removed in 3 briefs, added in 3), entity (a party replaced or 2 parties swapped) or a dropped condition;
- a paraphrase that changes wording and order but no fact, amount, date, party, modality, scope or condition.

The classes and directions were chosen before any run, and no pair was dropped or changed after it, except that 2 invented names were later replaced, as one matched an active registered business name and the other read close to a real body: 'Kestrel Landscaping' became 'Bunyipwood Landscaping' (brief 05) and 'Wattle Flat Bushfire Brigade' became 'Quandong Gully Bushfire Brigade' (brief 32). No outcome changed.

## Method

Each command runs with its default options on each (original, edited) pair. A flag is exit status 1. A catch is a flagged meaning edit; an unwanted flag is a flagged paraphrase. Advisory `check` lines, such as `check name`, never change the exit status and are not counted as catches.

The figures are for `laconic-check` 0.7.0 and for `main` with the changes listed under Unreleased in the changelog:

- **A party replaced or swapped fails.** When a sentence loses a clear name and the matching sentence of the edit has a clear name the original never had, both commands report `changed name` and fail; so do 2 clear names of a sentence given in the other order around the same words. A name is clear when it has a title (Mr, Ms, Mrs, Miss, Mx or Dr) or an entity's ending (Pty, Ltd, Limited, Inc, Proprietary, Trust, Nominees, Holdings, Partners or Super Fund), or when it is a run of 2 or more capitalised words inside a sentence. A run that opens a sentence, follows a colon or sits in bold or italics, and any name on a heading line (one that starts with '#', has no '.', '!' or '?', or has no lower-case letter), stays a `check` line, as every name was in 0.7.0.
  Cost: any capitalised term inside a sentence counts, party or not, so shortening or expanding a body, form or role now fails where 0.7.0 gave a `check` line: 'The Australian Taxation Office issued the notice' to 'The Tax Office issued the notice', 'the Quillfeather Family Trust' to 'the Quillfeather Trust', 'the Chief Financial Officer' to 'the Finance Director' and 2 names joined by words such as 'together with' given in the other order ('Mr Quillfeather, together with Ms Marrowby, signed' reads as a swap). Neither set below has such a paraphrase, so neither table shows this cost. It passes nothing that 0.7.0 failed.
- **A narrowed quantifier fails.** 'each', 'every' or 'all' replaced by 'most', 'some' or 'many' in the matching sentence is reported as `changed quantifier`; with `--loose` it is listed to check instead.
  Cost: it adds failures only, and only where 0.7.0 passed, which by default means a lost 'each', as a lost 'every' or 'all' already failed. A sentence that loses 'each' and gains 'most', 'some' or 'many' for another reason now fails; neither set has one. It passes nothing that 0.7.0 failed. 'each' after a number is a price apiece ('$40 each') and is not counted.
- **A reworded negation passes, with a line to check.** 'not', 'no', 'never', 'none' and 'nothing' count as one class when each sentence of the edit denies what its sentence of the original denied: as many negation words, each in a clause that shares a word with the original's, with the same qualifier beside it ('not all', 'not yet', 'not necessarily', 'no longer', 'almost none'; 'never' and 'at no time' carry 'ever', so 'never' to plain 'not' still fails), and no 'no' put before a word the other text gives with 'the', or with 'a' before its negation ('the company is not required' or 'a director has not signed' to 'no company is required' or 'no director has signed'). A sentence whose negation words changed must also keep every other content word, compared by a crude stem ('charged' and 'charge' match, 'paid' and 'pay' do not), and every pronoun, though a pronoun may give way to a name; it may add none but the words of an original sentence merged into it and those a reworded negation uses ('ever', 'made', 'anything', 'anyone', 'anybody', 'and' given as a semicolon, 'time' after 'no'). So a party, amount or date changed beside a reworded negation fails, as in 0.7.0: 'never paid the employee' to 'not ever paid the supplier', 'a million dollars' to 'a billion dollars', 'the first quarter' to 'the second quarter', 'his invoice' to 'her invoice'. Then 'did not have PAYG withheld' to 'No PAYG was withheld' drops nothing, and each such sentence gets a `check negation` line, which never fails.
  Cost: this is the one rule that passes edits 0.7.0 failed. The rule reads words, not meaning, so a reworded negation that keeps every word but changes what is denied or who did what passes with only the `check negation` line: 'The ATO did not confirm a debt was paid' to 'The ATO confirmed no debt was paid' moves the denial from the confirming to the paying, and 'The employee has never paid the company' to 'The company has not ever paid the employee' swaps the payer. A change in a word the rule does not compare, such as an article, an auxiliary verb or a preposition, is not seen either. The test `a_negation_reworded_passes_with_a_check_line_only_when_it_denies_the_same_thing` holds 11 rewordings that keep the meaning, which pass both commands with that line, and 19 that change it, which fail both as they did in 0.7.0. An earlier form of the rule, which compared only the number of negation words, passed all 19 in `preserve` and 18 in `diff`; the next form, which did not compare the other words, passed the 7 that change another word beside the negation.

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

[`heldout.txt`](../tools/laconic-check/tests/heldout.txt) holds 20 more briefs in the same format, weighted to the weakest classes above: 6 entity, 5 negation, 4 scope and 5 others. Several paraphrases reword a negation ('never' to 'at no time', 'did not claim' to 'made no claim') or shorten a party's name ('Ironbark Lane Pty Ltd' to 'Ironbark Lane'). The set was written and measured with 0.7.0 before any change it might inform, and was committed with those outcomes before any change to either command. It was then measured 4 times, so it is not a single untouched measurement:

1. An earlier form of the changes, which also failed an added negation by default and read more capitalised runs as names, gave 19 `preserve` and 19 `diff` catches, with 5 and 7 unwanted flags.
2. That added-negation rule was removed and the name rule narrowed, because they failed rewrites the fact audit below counts as fully kept; the 40 briefs and the fact audit set those changes, not this set. Measured again, the set gave 16 and 19 catches, with 5 and 7 unwanted flags: 3 fewer `preserve` catches, the 3 added negations.
3. The negation class was then narrowed, as above, after a review found pairs it passed wrongly. Measured a third time, every brief's outcome was unchanged, so the tables below are the same as after step 2.
4. The negation class was then made to compare each sentence's other words, after a second review found a changed party it passed. Measured a fourth time, every brief's outcome was again unchanged; h15's paraphrase no longer gets a `check negation` line.

No brief's text changed after the set was committed.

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

These faults are left for a later change measured on a fresh set. The `check negation` line appears on 3 paraphrases of both sets (19, h07 and h09) and on no meaning edit. h15's paraphrase, which fails for the reasons above, no longer gets it, as it also changes 'all' to 'every one'.

## Fact audit

The changes were measured on both cycles of the fact audit in [evals/README.md](../evals/README.md#fact-audit-agreement), against `laconic-check` 0.7.0 on the same machine on 6 December 2026. 0.7.0 gives the published figures in both cycles. No figure got worse. This is partly in-sample: the name rule's heading, colon and emphasis exceptions were added after the earlier form failed 2026-10 documents the paper counts as fully kept, such as a bold label 'Instant Results' reworded to 'Immediate Results'.

| Cycle and documents | 0.7.0 | `main` |
| --- | --- | --- |
| 2026-10: 105 with a unit altered, failed | 105 | 105 |
| 2026-10: 258 with every unit kept, passed | 23 | 23 |
| 2026-10: 258 with every unit kept, passed with `--loose` | 64 | 64 |
| 2026-11: 82 with a unit altered, failed | 79 | 79 |
| 2026-11: 82 with a unit altered, failed with `--loose` | 76 | 76 |
| 2026-11: 248 with every unit kept, passed | 19 | 19 |
| 2026-11: 248 with every unit kept, passed with `--loose` | 51 | 51 |

The rows for altered numbers, quotations and names are unchanged in both cycles. The earlier negation class, which compared only the number of negation words, passed 1 more kept 2026-11 rewrite in each mode: it turns 'never' into 'not' in one sentence, which the narrowed class fails, as 0.7.0 did, because 'never' carries 'ever'.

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
