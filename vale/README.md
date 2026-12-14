# Laconic for Vale

`vale/Laconic` is a [Vale](https://vale.sh) style generated from `laconic-check`'s rule table and word lists, for a project that already runs Vale. Each rule is named after the `lint` rule it follows and links to that rule in [docs/rules.md](../docs/rules.md). Advisory rules are suggestions and the rest warnings. The files are generated: change `laconic-check` and run `cargo run --manifest-path tools/laconic-tools/Cargo.toml -- vale-style`, never edit them by hand.

Vale finds fewer faults than `lint`: a regular expression cannot see clauses, paragraphs or the whole document, so some rules are missing and others differ. `lint` stays the reference, and `preserve`'s fact checks have no Vale form.

## Use

Each `laconic-check` release after 0.5.0 attaches the style as `Laconic.zip`, with its SHA-256 checksum. In `.vale.ini`, with the release's version:

```ini
StylesPath = styles
MinAlertLevel = suggestion
Packages = https://github.com/yungSNAT/Laconic/releases/download/laconic-check-vVERSION/Laconic.zip

[*.md]
BasedOnStyles = Laconic
```

Then run `vale sync` and `vale <files>`. To use the style from a checkout instead, copy `vale/Laconic` into your `StylesPath`.

## Rules

Generated, each with the `lint` rule it follows:

| Vale rule | What it flags | How it differs from `lint` |
| --- | --- | --- |
| `us-spelling` | US spellings with an Australian form, in lower case | A capitalised word is skipped, since a pattern cannot tell a proper noun from a sentence start; link text that names its own target, such as `[humanizer](https://github.com/blader/humanizer)`, is flagged |
| `us-spelling-ize` | Other -ize and -yze forms of 6 letters or more (part of `us-spelling`) | Stems such as 'size' and 'prize' do not match |
| `word-choice` | 'while' and 'among' for 'whilst' and 'amongst' | 'a while', 'worth your while' and 'while away' are skipped, as in `lint` |
| `misspelling` | Common misspellings such as 'recieve' and contractions without their apostrophe, in lower case | A capitalised word is skipped, as in `us-spelling`, so a misspelling that opens a sentence is not flagged, and a lower-case 'i' standing alone is not checked; a word joined to an identifier, a path or a file extension is skipped, as in `lint` |
| `wordy-phrase` | Wordy phrases with a plain form, such as 'due to the fact that' | |
| `double-quotes` | Straight and curly double quotation marks in prose | |
| `symbol-space` | A space before % or after a currency symbol | |
| `em-dash` | Em dashes | |
| `hyphen` | Hyphenated forms the house style writes open or closed | |
| `number-word` | Numbers 2 to 20 written as words | A word at a line start, after '.', '!', '?' or ':', or in a compound such as 'forty-five' is skipped |
| `date` | Ordinals, a comma before the year, the month before the day, all-numeric dates (d/m/yyyy and m/d/yyyy) and a decade with an apostrophe | Table rows and headings are also matched, and calendar day counts (such as 31/02/2026) are not checked |
| `time` | Times not written as 9:30 am or 9 am | |
| `latin` | `e.g.`, `i.e.`, `eg` and `ie` | |
| `closer` | Chat closers such as 'hope this helps' | |
| `stock-phrase` | Stock phrases | |
| `stacked-hedge` | Stacked hedges such as 'could potentially' | |
| `staged-contrast` | 'Not X, it's Y' contrasts | Only the openers and turns `lint` lists, within one sentence; a sentence that lists negations ('Not a hobby, not a job, but a calling') is not matched |
| `reveal-question` | Question-and-answer reveals | Only a capitalised reveal question answered by the next sentence |
| `residue` | Chat-tool markers and tracking parameters, and zero-width, bidirectional and tag characters other than the England, Scotland and Wales flags, in the raw Markdown so that link targets count | Inline code is skipped as in `lint`, but a fenced code block is not, so a marker named in one is flagged |

Not generated, and why:

| `lint` rule | Why there is no Vale rule |
| --- | --- |
| `repeated-word` | It exempts names and compounds by the case and hyphen around the pair |
| `spacing` | It tells layout from prose: table rows, list markers and aligned values |
| `grammar` | It reads the clause around each slip |
| `possible-typo` | It needs a dictionary and counts each word's uses across the document |
| `serial-comma` | Telling a list from joined clauses needs `lint`'s clause analysis |
| `clause-dashes` | It counts dashes across the sentences of a paragraph |
| `hyphen-consistency` | It compares every compound in the document |
| `weekday` | It needs the calendar |
| `acronym-before-definition` | It compares uses and definitions across the document |
| `unglossed-term` | It checks whether each unfamiliar acronym is glossed earlier in the document |
| `bold-label` | It counts consecutive list items |
| `ai-vocabulary` | It checks the words after each phrase and the rest of its sentence for literal uses |
| `signposting` | It compares the openings of the document's paragraphs |
| `unanchored-magnitude` | It checks the surrounding sentence for citations, denominators, links or timeframes |
| `unattributed-superlative` | It checks the surrounding sentence for a baseline or named source |
| `unnamed-evidence` | It checks the surrounding sentence for a named source or citation |
| `ai-placeholder` | It is an opt-in prose rule that skips inline code and fenced blocks |
| `chat-filler` | It is an opt-in chat-profile rule targeting architectural plan filler |
| `broken-anchor` | It compares link fragments and reference labels with the whole document's headings and definitions |
| `broken-link` | It reads the files a link names, which Vale cannot |
| `reference-shape` | It computes ISBN-10 and ISBN-13 checksums and validates arXiv epochs and digit counts |
| `unused-suppression` | Vale has its own comments for turning rules off |

## Tests

`vale/tests/faults.md` holds one fault a paragraph and `vale/tests/clean.md` none. `faults.expected` is Vale's output for `faults.md`; `laconic-tools`' tests check that `lint` flags the same lines with the same rules, and the `vale-style` workflow checks that Vale still prints it and finds nothing in `clean.md`.
