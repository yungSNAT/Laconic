# laconic-check and no-slop-writing-au, 7 December 2026

This page records a comparison, run on 7 December 2026, of `laconic-check` 0.8.0 with [no-slop-writing-au](https://github.com/Speedrunlab/no-slop-writing-au) v1.0.2, on fabricated Australian accounting briefs and without any model call. Both aim at plain Australian English writing; they work in different ways.

## Summary

- **What each tool is.** `laconic-check` 0.8.0 is a deterministic command-line checker: it makes no model call, gives the same result for the same input, runs in CI and reports through its exit status. no-slop-writing-au v1.0.2 (commit `9b596b0`, 12 November 2026) is a set of instructions for a model: 13 patterns and a 7-step self-check in `SKILL.md`, with no checker, script or tests.
- **Not run head to head.** no-slop-writing-au ships nothing that runs without a model, so no class of cases could be run for both tools. This page makes no claim that either scored higher than the other. It records `laconic-check`'s own results, favourable and unfavourable, and compares the rules both ways by reading.
- **Facts kept when text is tidied.** On 60 edits that each change one fact, `laconic-check preserve` caught 53 and `laconic-check diff` caught 59. On 60 faithful rewrites, `preserve` raised 8 false alarms and `diff` 10. no-slop-writing-au has no rule on keeping amounts, dates, parties, quantifiers or negations.
- **Rule coverage.** `laconic-check` has a deterministic check for 10 of no-slop-writing-au's 13 patterns: 2 of them fail `lint` and the other 8 are advisory. It has none for 3 (stacked vague abstractions, a neat bow ending and text that says nothing). no-slop-writing-au states 5 of `laconic-check`'s 34 `lint` rules as model instructions and none of the other 29.
- **Where `laconic-check` is weak.** Its AI-tell rules are advisory, so under the strict scoring below it catches 3 of the 14 seeded no-slop-writing-au patterns and 0 of the 10 patterns in that project's own 'Before' example (6 counting advisory findings), and it raises 1 finding on that example's 'After' text.

## Versions

| Tool | Version | Commit | What was used |
| --- | --- | --- | --- |
| `laconic-check` | 0.8.0, tag `laconic-check-v0.8.0` | `5a0dc8fbe474468aff98a258b94f30326a3b8332` | Release asset `laconic-check-x86_64-unknown-linux-musl.tar.gz`, SHA-256 `1f092e85f5d834c80a36c4e57ea0543d6dc2c8d7271e35bd502bb4a3b495b613`, checked against the release's `.sha256` file; `laconic-check --version` printed `laconic-check 0.8.0`. |
| no-slop-writing-au | v1.0.2 | `9b596b0e4d905426da79539a51830fec518d3611` (12 November 2026) | `README.md`, `SKILL.md`, `CHANGELOG.md`, `LICENSE` and `examples/before-after.md`. No release, script, checker or tests. Read as data. |

## Method

The case list and the scoring rules were written before either tool was run. The run was one pass on Linux (x86_64) with the release binary; no case was dropped and no rule changed after it. Every name, amount and date in the briefs is invented (see [Fact checks on accounting briefs](../brief-factcheck.md)), and the seeded style cases add no names. No model was called.

Inputs:

- [`briefs.txt`](../../tools/laconic-check/tests/briefs.txt) (briefs 01 to 40) and [`heldout.txt`](../../tools/laconic-check/tests/heldout.txt) (h01 to h20) at the tag: for each brief, an original, a meaning edit and a paraphrase.
- [`style-cases.tsv`](no-slop-writing-au-2026-12-07/style-cases.tsv): 27 seeded style faults and 5 near-miss controls, each planted in a brief original.
- no-slop-writing-au's `examples/before-after.md` at the commit above.
- The phrases scored in the 'Before' example, fixed before the run: pattern 1 'delve into' and 'unpack'; 2 'This underscores'; 3 'navigate the complexities' and 'ever-changing market landscape'; 4 'leveraging our learnings', 'synergies' and 'holistic approach'; 6 'Moreover' and 'Additionally'; 8 'powerful opportunity to lean into our strengths'; 9 'Ultimately, the goal is to build a more resilient'; 13 'fundamentally reshape'. Pattern 7 is the 3 bold-label bullet lines and pattern 10 the first 2 paragraphs.

Classes and scoring:

1. **Changed fact (should object), 60 cases.** Each meaning edit against its original, with `laconic-check preserve original edited` and `laconic-check diff original edited`, default options. A catch is exit 1; exit 0 is a miss; any other exit counts as a miss. By edit kind: modality 7, scope 10, amount 7, date 7, negation 11, entity (party) 11, dropped condition 7.
2. **Faithful rewrite (should stay silent), 60 cases.** Each paraphrase against its original, same commands. A false alarm is exit 1, or any exit other than 0; an advisory `check` line with exit 0 is not counted.
3. **Style.** `laconic-check lint <file>`, default options, no profile, no project configuration. A rule that fails `lint` by default is a failing rule; the others are advisory and leave exit 0.
   - 3a, seeded faults, 27 cases: S01 to S14 plant each of no-slop-writing-au's 13 patterns plus its em-dash self-check step; L01 to L13 plant Australian spelling, Style Manual and house-style points that project does not state. Strict catch: a finding from a failing rule that the host brief alone did not have, with exit 1. Lenient catch: any new finding, advisory included.
   - 3b, clean briefs, 120 cases: the 60 originals and 60 paraphrases, each linted alone. Strict false alarm: any finding. Lenient: exit 1.
   - 3c, near-miss controls, 5 cases: literal 'unpack', the noun 'a while', one transition opener, single quotes and a plain 'not 3'. Strict false alarm: any new finding. Lenient: a new finding from a failing rule.
   - 3d, no-slop-writing-au's own example, each section linted as its own file without its heading. 'Before' is scored per annotated pattern (10): strict catch is a finding from a failing rule that starts inside every phrase the annotation names (the bold-label pattern is one span of 3 lines, and 'says nothing' needs a finding in each of its 2 paragraphs); lenient counts advisory findings too. 'After' should be silent: strict false alarm is any finding; lenient is exit 1.

no-slop-writing-au has no deterministic check, so each class reads 'no deterministic check' for it. That is neither a zero nor a win for `laconic-check`.

## Results

| Class | Cases | `preserve` | `diff` | `lint` | no-slop-writing-au |
| --- | --- | --- | --- | --- | --- |
| 1 Changed fact: catches | 60 | 53 | 59 | n/a | no deterministic check |
| 2 Faithful rewrite: false alarms | 60 | 8 | 10 | n/a | no deterministic check |
| 3a Seeded style faults: catches, strict (lenient) | 27 | n/a | n/a | 14 (22) | no deterministic check |
| of which no-slop-writing-au's 13 patterns plus em dash | 14 | n/a | n/a | 3 (10) | no deterministic check |
| of which points that project does not state | 13 | n/a | n/a | 11 (12) | no deterministic check |
| 3b Clean briefs: false alarms, strict (lenient) | 120 | n/a | n/a | 3 (3) | no deterministic check |
| 3c Near-miss controls: false alarms, strict (lenient) | 5 | n/a | n/a | 0 (0) | no deterministic check |
| 3d 'Before' example: patterns caught, strict (lenient) | 10 | n/a | n/a | 0 (6) | no deterministic check |
| 3d 'After' example: false alarm, strict (lenient) | 1 | n/a | n/a | 1 (1) | no deterministic check |

The release binary reproduced every outcome recorded in `briefs.txt` and `heldout.txt` (120 of 120 pairs). There were no tool errors, and `lint`'s exit status agreed with its failing-rule findings in every file. Every case's outcome is in [`results.tsv`](no-slop-writing-au-2026-12-07/results.tsv) and the totals in [`summary.json`](no-slop-writing-au-2026-12-07/summary.json).

Class 1 catches by edit kind (`preserve` and `diff`, of cases): modality 7 and 7 of 7, scope 10 and 10 of 10, amount 7 and 7 of 7, date 7 and 7 of 7, negation 5 and 11 of 11, entity 10 and 10 of 11, dropped condition 7 and 7 of 7. By set: `briefs.txt` 37 and 40 of 40, `heldout.txt` 16 and 19 of 20.

Class 2 false alarms (`preserve` and `diff`) by the brief's edit kind: negation 3 and 3, scope 2 and 3, entity 1 and 2, amount 1 and 1, date 1 and 1, modality 0 and 0, condition 0 and 0. By set: `briefs.txt` 1 and 1 of 40, `heldout.txt` 7 and 9 of 20 (the held-out set was written to stress these rules).

### Misses and false alarms

Changed facts missed:

- `preserve` misses 6 added negations, in briefs 12, 25, 39, h08, h09 and h11. `diff` catches all 6. `preserve` fails an added negation only with `--strict`, which was not measured.
- Both commands miss h02: rent moved to a party the text already names, so no name is lost or added.

Faithful rewrites flagged:

- Both commands: 19, h07 and h09 (a reworded negation is counted word by word); h14 and h15 ('every' and 'all' counted as separate words; h15 also reads '2025-26 Ms' as milliseconds); h04 ('2026 Ms' read as 2,026 milliseconds); h17 (a dropped 'after'); h18 (a dropped 'will').
- `diff` only: h05 (an added 'over N') and h13 (an added 'all').

Style faults missed under the strict rule:

- Advisory finding only: S01, S02, S03, S04, S06, S07, S08 and L12 (`stacked-hedge`).
- No finding: S05, S09, S10, S13 and L06 (an all-numeric date, '28/10/2026').
- 'Before' example: all 10 patterns, as every finding was advisory and `lint` exited 0. Counting advisory findings, it misses 4: pattern 3 ('ever-changing market landscape'), pattern 6 (transition openers), pattern 9 (neat bow ending) and pattern 13 (adverbs of emphasis).

Style false alarms:

- `serial-comma` fails 3 clean originals, none of them a list: 03 ('at $6,418, and the FBT rate' joins 2 clauses), 19 ('withheld from it, and our review' joins 2 clauses) and 40 ('Mr Tobias Renshaw, and not business income' closes an appositive). 3 of 60 originals fail `lint`; 0 of 60 paraphrases.
- 'After' example: `number-word` on 'two places'. This is a Style Manual point rather than an error in the tool, but it counts as a false alarm under the strict rule fixed beforehand.

## Rule coverage

### no-slop-writing-au's rules in `laconic-check`

| no-slop-writing-au rule (`SKILL.md`) | `laconic-check` 0.8.0 equivalent | Measured here |
| --- | --- | --- |
| P1 'delve into', 'unpack' | `ai-vocabulary` (advisory) | S01 lenient only; 'Before' lenient |
| P2 'this signals', 'this underscores' | `ai-vocabulary` ('this signals' and 'underscores the need' only; advisory) | S02 lenient; S13 'quietly underscores' missed |
| P3 'navigate the complexities', 'ever-changing landscape' | `ai-vocabulary`, exact phrases only (advisory) | S03 lenient; 'ever-changing market landscape' missed |
| P4 synergies, 'leverage our learnings', 'holistic approach' | `ai-vocabulary` (advisory) | S04 and 'Before' lenient |
| P5 stacked vague abstractions | none | S05 missed |
| P6 transition openers | `signposting`, 2 or more paragraph openers (advisory); the same threshold as that project's self-check step 2 | S06 lenient; 'Before' missed (one opener only; 'Additionally' is mid-paragraph) |
| P7 bold-label bullets | `bold-label`, 3 or more in a run (advisory) | S07 and 'Before' lenient |
| P8 corporate therapist voice | `ai-vocabulary`, partly ('lean into our', 'foster a culture'; advisory) | S08 lenient |
| P9 neat bow ending | none (deliberate: 'at the end of the day' has literal uses) | S09 missed |
| P10 says nothing | none (needs judgement) | S10 missed |
| P11 forced negation on repeat | `staged-contrast` per instance (fails) | S11 caught |
| P12 staccato 'not X, not Y, but Z' | `staged-contrast` (fails) | S12 caught |
| P13 adverbs of emphasis | `ai-vocabulary`, partly ('powerfully' before a verb only; advisory) | S13 missed |
| Self-check 2, 3 and 6 | as P6, P7 and P13 | as above |
| Self-check 5, em dashes | `em-dash` (fails) | S14 caught |
| Self-check 1, 4 and 7 (read aloud, generic conclusion, one-sentence point) | none | not seedable |

Totals: a deterministic check for 10 of 13 patterns (none for P5, P9 and P10); a failing check for 2 of 13 (P11 and P12) plus the em-dash step; the other 8 are advisory and leave `lint` at exit 0.

### `laconic-check`'s rules in no-slop-writing-au

no-slop-writing-au has no deterministic check for any rule. As model instructions it states 5 of the 34 `lint` rules: `em-dash`, `bold-label`, `ai-vocabulary`, `signposting` and `staged-contrast`.

It does not state the other 29: `us-spelling`, `word-choice`, `double-quotes` (its own text uses double quotes), `symbol-space`, `serial-comma`, `clause-dashes`, `hyphen`, `hyphen-consistency`, `number-word`, `date`, `weekday`, `time`, `latin`, `acronym-before-definition`, `unglossed-term`, `closer`, `stock-phrase`, `stacked-hedge`, `reveal-question`, `residue`, `unanchored-magnitude`, `unattributed-superlative`, `unnamed-evidence`, `ai-placeholder`, `chat-filler`, `broken-anchor`, `broken-link`, `reference-shape` and `unused-suppression`.

Fact checks: `preserve` and `diff` have no counterpart. `SKILL.md` has no rule on keeping amounts, dates, parties, quantifiers or negations when text is tidied (searched for fact, meaning, figure, amount and date).

## Limits

- No class was run for both tools, so this is not a head-to-head result. A comparison of the 2 as writing aids would need a model run, which was not done.
- One run, one platform (Linux x86_64), default options throughout; `preserve --strict` and `lint` profiles were not measured.
- The briefs are fabricated Australian accounting advice. Other kinds of prose may give other figures.
- The style seeds were written for this comparison, and a seed planted in a brief inherits that brief's findings; the strict and lenient rules count only findings the seed added.
- The rule-coverage tables come from reading `SKILL.md`, not from running it.

## Rerun

With the `laconic-check` 0.8.0 release binary, a clone of this repository at tag `laconic-check-v0.8.0` and no-slop-writing-au at the commit above:

```bash
git clone https://github.com/Speedrunlab/no-slop-writing-au.git rival
git -C rival checkout 9b596b0e4d905426da79539a51830fec518d3611
```

1. For each brief in `briefs.txt` and `heldout.txt`, write its original, meaning edit and paraphrase to 3 files, then run `laconic-check preserve original edited` and `laconic-check diff original edited` for the meaning edit (class 1) and the paraphrase (class 2), recording each exit status.
2. Run `laconic-check lint` on each original and each paraphrase alone (class 3b).
3. For each row of `style-cases.tsv`, lint the host brief's original, then the original with the seed added: `append` adds it as the last sentence of the host paragraph, `para` as new paragraphs after a blank line, with each literal `\n` read as a line break (classes 3a and 3c). Compare the findings per rule; each `lint` finding reads `file:line:column: rule: message`.
4. Split `rival/examples/before-after.md` into its 'Before' and 'After' sections, drop each heading, and lint each as its own file (class 3d), scoring 'Before' against the phrases listed under Method.

The script that ran these steps is not included. Its outcomes for every case are in `results.tsv`, and the case list is the one used (SHA-256 `43022c220fa50e1cfe54a6a3de9a28ae81099de3a60ca1096489b101c19475a5`).
