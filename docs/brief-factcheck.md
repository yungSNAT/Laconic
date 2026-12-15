# Fact checks on accounting briefs

`laconic-check preserve` and `laconic-check diff` compare an original with an edit. This page measures, on 40 fabricated Australian accounting briefs, how often each catches an edit that changes the meaning and how often each flags a paraphrase that changes none. The set and its test are in `tools/laconic-check/tests/`, so anyone can rerun the figures.

## The set

[`briefs.txt`](../tools/laconic-check/tests/briefs.txt) holds 40 short client-advice paragraphs on BAS, GST, FBT, Division 7A, super, trust distributions, depreciation, PAYG instalments and withholding, capital gains and similar work. Every client, person and firm is invented, as is every amount and date except the rates, thresholds and due dates of law listed under [Law in the set](#law-in-the-set), and each ABN fails the ABN checksum. Each brief has 2 edits:

- a meaning edit with exactly 1 change of one class: modality ('may' to 'will', 'must' to 'may'), scope ('all' to 'some', 'each' to 'most'), amount (`$4,780` to `$4,870`), date, negation (removed in 3 briefs, added in 3), entity (a party replaced or 2 parties swapped) or a dropped condition;
- a paraphrase that changes wording and order but no fact, amount, date, party, modality, scope or condition.

The classes and directions were chosen before any run, and no pair was dropped or changed after it, except that invented names were later replaced. First 2: one matched an active registered business name and the other read close to a real body, so 'Kestrel Landscaping' became 'Bunyipwood Landscaping' (brief 05) and 'Wattle Flat Bushfire Brigade' became 'Quandong Gully Bushfire Brigade' (brief 32). Then a search of the sets' business and trust names on ABN Lookup on 7 December 2026 found 2 more here that matched active registered names: 'Varga Holdings Pty Ltd' became 'Zelborne Holdings Pty Ltd' (brief 06, with 'Imogen Varga' renamed to match) and 'Thornbury Lane Pty Ltd' became 'Glimmerquay Lane Pty Ltd' (brief 27). No active name on ABN Lookup contained either new invented word that day. No outcome changed.

## Method

Each command runs with its default options on each (original, edited) pair. A flag is exit status 1. A catch is a flagged meaning edit; an unwanted flag is a flagged paraphrase. Advisory `check` lines, such as `check name`, never change the exit status and are not counted as catches.

The figures are for `laconic-check` 0.7.0 and for `main` with the changes listed under `laconic-check` 0.8.0 in the changelog:

- **A party replaced or swapped fails.** When a sentence loses a clear name and the matching sentence of the edit has a clear name the original never had, both commands report `changed name` and fail; so do 2 clear names of a sentence given in the other order around the same words. A name is clear when it has a title (Mr, Ms, Mrs, Miss, Mx or Dr) or an entity's ending (Pty, Ltd, Limited, Inc, Proprietary, Trust, Nominees, Holdings, Partners or Super Fund), or when it is a run of 2 or more capitalised words inside a sentence. A word such as '(NSW)' attached to the final word counts as part of the name, even at the start of a sentence. Changing, adding or dropping that qualifier can change the party. A plural '(s)', a number in parentheses and an aside after a footnote do not identify a party. A space before the parentheses keeps the aside separate. Without a title or entity ending, names after a colon or in emphasis stay advisory. Names on heading lines (those starting with '#', lacking '.', '!' or '?' or containing no lower-case letters) are always advisory. A link, reference link, footnote mark or tag after a name is not part of it, so linking a name changes no party.
  Cost: any capitalised term inside a sentence counts, party or not, so shortening or expanding a body, form or role now fails where 0.7.0 gave a `check` line: 'The Australian Taxation Office issued the notice' to 'The Tax Office issued the notice', 'the Quillfeather Family Trust' to 'the Quillfeather Trust', 'the Chief Financial Officer' to 'the Finance Director' and 2 names joined by words such as 'together with' given in the other order ('Mr Quillfeather, together with Ms Marrowby, signed' reads as a swap). Neither set below has such a paraphrase, so neither table shows this cost. It passes nothing that 0.7.0 failed.
- **A narrowed quantifier fails.** 'each', 'every' or 'all' replaced by 'most', 'some' or 'many' in the matching sentence is reported as `changed quantifier`; with `--loose` it is listed to check instead.
  Cost: it adds failures only, and only where 0.7.0 passed, which by default means a lost 'each', as a lost 'every' or 'all' already failed. A sentence that loses 'each' and gains 'most', 'some' or 'many' for another reason now fails; neither set has one. It passes nothing that 0.7.0 failed. 'each' after a number is a price apiece ('$40 each') and is not counted.

**A negation rule was tried and withdrawn.** Earlier revisions of this change counted 'not', 'no', 'never', 'none' and 'nothing' as one class when a sentence was only reworded, so 'did not have PAYG withheld' to 'No PAYG was withheld' passed with a `check negation` line. 2 reviews each found a rewording it passed that hid another change in the sentence, first a changed party ('never paid the employee' to 'not ever paid the supplier'), then a dropped pronoun ('never paid his invoice' to 'not ever paid an invoice'). A guard against the second, measured but never adopted, flagged paraphrase 19 again, giving back the rule's gain on the 40 briefs, 1 unwanted flag in each command. So each negation word counts on its own, as in 0.7.0: a reworded negation fails both commands, and paraphrases 19, h07 and h09 are flagged again. The test `a_reworded_negation_that_changes_another_word_fails` keeps the 2 pairs the reviews found and 6 more that change another word beside a reworded negation (an amount, a date, an added agent, a dropped 'on time', a word from another sentence, 'his' to 'her'); each fails both commands.

An added negation still fails `preserve` only with `--strict`, and `diff` on every addition, as in 0.7.0. A rule that failed it by default, tried on the way, also failed rewrites the fact audit below counts as fully kept ('they lack the embodied experience' to 'they do not have the embodied experience'), so it was left out.

## Results

`main`:

| Class | Briefs | `preserve` catches | `diff` catches | `preserve` unwanted flags | `diff` unwanted flags |
| --- | --- | --- | --- | --- | --- |
| Modality | 6 | 6 | 6 | 0 | 0 |
| Scope | 6 | 6 | 6 | 0 | 0 |
| Amount | 6 | 6 | 6 | 0 | 0 |
| Date | 6 | 6 | 6 | 0 | 0 |
| Negation | 6 | 3 | 6 | 1 | 1 |
| Entity | 5 | 5 | 5 | 0 | 0 |
| Condition | 5 | 5 | 5 | 0 | 0 |
| Total | 40 | 37 | 40 | 1 | 1 |

`diff` caught all 40 meaning edits and `preserve` 37; both flagged 1 paraphrase, 19, as 0.7.0 did, as 'not' and 'no' count as separate words. `preserve` misses the 3 added negations (briefs 12, 25 and 39), which fail it only with `--strict`; each brief's `gap` line in `briefs.txt` says so. Measured on `main`, `preserve --strict` catches all 40 meaning edits (including briefs 12, 25 and 39) with 1 unwanted flag (paraphrase 19), matching `diff`:

| Class | Briefs | `preserve --strict` catches | `preserve --strict` unwanted flags |
| --- | --- | --- | --- |
| Modality | 6 | 6 | 0 |
| Scope | 6 | 6 | 0 |
| Amount | 6 | 6 | 0 |
| Date | 6 | 6 | 0 |
| Negation | 6 | 6 | 1 |
| Entity | 5 | 5 | 0 |
| Condition | 5 | 5 | 0 |
| Total | 40 | 40 | 1 |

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

[`heldout.txt`](../tools/laconic-check/tests/heldout.txt) holds 20 more briefs in the same format, weighted to the weakest classes above: 6 entity, 5 negation, 4 scope and 5 others. Several paraphrases reword a negation ('never' to 'at no time', 'did not claim' to 'made no claim') or shorten a party's name ('Ironbark Lane Pty Ltd' to 'Ironbark Lane'). The set was written and measured with 0.7.0 before any change it might inform, and was committed with those outcomes before any change to either command. It was then measured 7 times, so it is not a single untouched measurement:

1. An earlier form of the changes, which also failed an added negation by default and read more capitalised runs as names, gave 19 `preserve` and 19 `diff` catches, with 5 and 7 unwanted flags.
2. That added-negation rule was removed and the name rule narrowed, because they failed rewrites the fact audit below counts as fully kept; the 40 briefs and the fact audit set those changes, not this set. Measured again, the set gave 16 and 19 catches, with 5 and 7 unwanted flags: 3 fewer `preserve` catches, the 3 added negations.
3. The negation rule withdrawn above was then narrowed after a review found pairs it passed wrongly. Measured a third time, every brief's outcome was unchanged.
4. It was then made to compare each sentence's other words, after a second review found a changed party it passed. Measured a fourth time, every brief's outcome was again unchanged; h15's paraphrase no longer got a `check negation` line.
5. A third review then found a dropped pronoun it passed. A guard against it, measured a fifth time and never adopted, left every brief's outcome in this set unchanged.
6. The rule was then withdrawn. Measured a sixth time, the catches were unchanged at 16 and 19, and the paraphrases of h07 and h09, which reword a negation, were flagged in both commands again: 7 and 9 unwanted flags, 2 more in each command than after steps 2 to 5 and the same as 0.7.0.
7. A name was then cut at a link or footnote mark that follows it, and invented names in 3 briefs here were replaced (below). Measured a seventh time, every brief's outcome was unchanged.

No brief's text changed after the set was committed, except 3 invented names, replaced on 7 December 2026 after a search on ABN Lookup found each matched an active registered name: 'Tallowwood' became 'Quindarrow' (h02, both its companies), 'Lyrebird Unit Trust' became 'Ostrevane Unit Trust' (h04) and 'Banksia Park Trust' became 'Wendaquil Park Trust' (h07). Each keeps its word count and ending, and no active name on ABN Lookup contained a new invented word that day.

`main`:

| Class | Briefs | `preserve` catches | `diff` catches | `preserve` unwanted flags | `diff` unwanted flags |
| --- | --- | --- | --- | --- | --- |
| Modality | 1 | 1 | 1 | 0 | 0 |
| Scope | 4 | 4 | 4 | 2 | 3 |
| Amount | 1 | 1 | 1 | 1 | 1 |
| Date | 1 | 1 | 1 | 1 | 1 |
| Negation | 5 | 2 | 5 | 2 | 2 |
| Entity | 6 | 5 | 5 | 1 | 2 |
| Condition | 2 | 2 | 2 | 0 | 0 |
| Total | 20 | 16 | 19 | 7 | 9 |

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
- **Unwanted flags in both commands.** h04 and h15: 'Ms' after a year reads as milliseconds, so moving a date drops or adds a quantity. h14 and h15: 'every' and 'all' count as separate words. h07, h09 and h15: 'never', 'no', 'not' and 'none' count as separate words, so a reworded negation drops one and adds another. h17: the paraphrase drops 'after' ('After the $12,600' became 'leaving'). h18: it drops 'will' ('will be closed' became 'closes').
- **Unwanted flags in `diff` only.** h05 and h13: the paraphrase adds 'over 12 weeks' and 'All 4', and `diff` fails on every added tracked word.

`preserve --strict` on the held-out set catches 19 of 20 meaning edits (catching the 3 added negations h08, h09 and h11, and still missing only h02) with 9 unwanted flags (the 7 above plus h05 and h13, where the paraphrase adds a tracked phrase), matching `diff`:

| Class | Briefs | `preserve --strict` catches | `preserve --strict` unwanted flags |
| --- | --- | --- | --- |
| Modality | 1 | 1 | 0 |
| Scope | 4 | 4 | 3 |
| Amount | 1 | 1 | 1 |
| Date | 1 | 1 | 1 |
| Negation | 5 | 5 | 2 |
| Entity | 6 | 5 | 2 |
| Condition | 2 | 2 | 0 |
| Total | 20 | 19 | 9 |

These faults are left for a later change measured on a fresh set.

## Fact audit

The changes were measured on both cycles of the fact audit in [evals/README.md](../evals/README.md#fact-audit-agreement), against `laconic-check` 0.7.0 on the same machine on 6 and 7 December 2026. 0.7.0 gives the published figures in both cycles. No figure got worse. This is partly in-sample: the name rule's heading, colon and emphasis exceptions were added after the earlier form failed 2026-10 documents the paper counts as fully kept, such as a bold label 'Instant Results' reworded to 'Immediate Results'.

| Cycle and documents | 0.7.0 | `main` |
| --- | --- | --- |
| 2026-10: 105 with a unit altered, failed | 105 | 105 |
| 2026-10: 258 with every unit kept, passed | 23 | 23 |
| 2026-10: 258 with every unit kept, passed with `--loose` | 64 | 64 |
| 2026-11: 82 with a unit altered, failed | 79 | 79 |
| 2026-11: 82 with a unit altered, failed with `--loose` | 76 | 76 |
| 2026-11: 248 with every unit kept, passed | 19 | 19 |
| 2026-11: 248 with every unit kept, passed with `--loose` | 51 | 51 |

The rows for altered numbers, quotations and names are unchanged in both cycles, and no document passes or fails differently from 0.7.0. The first form of the withdrawn negation rule, which compared only the number of negation words, passed 1 more kept 2026-11 rewrite in each mode, one that turns 'never' into 'not' in a sentence; its later forms failed it, as 0.7.0 and `main` do.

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
