# Changelog

This file follows the shape of [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and is built from `git log`. The plugin and `laconic-check` are versioned separately. Dates are commit dates. Numbers in brackets are pull requests.

The manifests other than Claude Code's declare plugin 0.6.4, so a build from `main` carries that version plus any Unreleased changes. `laconic-check-v0.1.0`, `laconic-check-v0.2.0`, `laconic-check-v0.3.0`, `laconic-check-v0.4.0`, `laconic-check-v0.5.0`, `laconic-check-v0.6.0`, `laconic-check-v0.6.1`, `laconic-check-v0.7.0`, `laconic-check-v0.8.0`, `laconic-check-v0.9.0`, `laconic-check-v0.10.0`, `laconic-check-v0.11.0`, `laconic-check-v0.12.0`, `laconic-check-v0.12.1`, `laconic-check-v0.13.0`, `laconic-check-v0.14.0`, `laconic-check-v0.14.1`, `laconic-check-v0.15.0`, `laconic-check-v0.15.1` and `laconic-check-v0.15.2` are tagged. This change prepares `laconic-check-v0.15.3` for tagging after merge. No plugin version has a tag or release.

## [Unreleased]

### `laconic-check`: fixed

- `staged-contrast` requires a capital `N` on the original text before flagging a negative-listing opener, so lowercased continuations after an abbreviation full stop stay clean.
- `ai-vocabulary` exempts `Delve` only as a mid-sentence proper name, flagging title-case headings, list-item openings, colon-opened clauses, all-caps text and verb inflections.

## [plugin 0.6.4] - 2026-12-30

### Plugin: changed

- The prose skill checks for invented reader reactions and objections. It distinguishes product claims from examples and keeps the context of customer quotations.
- The code comment guidance identifies narration and vague TODOs whilst preserving constraints, warnings, directives and public documentation.

### Plugin: fixed

- The directory build rejects duplicate paths in `wording.json`. Changes to that file now need a changelog entry.
- The directory edition gathers source links in the listing and shares one Apache licence across both skills. The build rejects web addresses outside the allowed locations.
- The directory build checks tool permissions regardless of the case of the key and reads the whole list across blank lines and comments.

## [laconic-check 0.15.3] - 2026-12-30

### `laconic-check`: changed

- `preserve` indexes sentences when matching edits and checking for reversals. The linter also narrows the project phrases it checks at each position (#360).
- `preserve` and `diff` reuse the numbers, code spans and phrases they find in each document. For small edits, `diff` can check nearby lines instead of reading the whole document again (#349).
- The crate includes its licence and third-party notices. Its manifest allows publication only on crates.io (#382).
- `lint` reuses sentence boundaries and column counts and buffers its output. The build now expands the Australian English dictionary once for all runs (#352).
- `lint` matches ISBN separators inline with no change in behaviour (#387).
- The composite Action defaults to 0.15.3.

## [plugin 0.6.3] - 2026-12-27

### Plugin: changed

- The manifests that carry a version move from 0.6.2 to 0.6.3, which publishes the plugin directory edition again. The skills on `main` do not change.
- The plugin directory edition no longer ships `regression-cases.md`, the test cases for the skill's authors.

### Plugin: fixed

- The plugin directory edition no longer has the words and code samples that the directory named when it refused 0.6.2, such as a harmless use of 'install', a package manager's name or a character code. Its check matches words without reading their context, so the build now refuses the same words and code samples wherever they appear.

## [plugin 0.6.2] - 2026-12-27

### Plugin: changed

- The manifests that carry a version move from 0.6.1 to 0.6.2, which publishes the plugin directory edition again. The skills on `main` do not change.
- The README of the plugin directory edition has 3 example prompts and a help section, which gives fixes for common problems and links to the issues page and `SECURITY.md`.

### Plugin: fixed

- The plugin directory edition no longer has text that the directory's policy check can read as running another package, fetching rules from a website, installing another plugin or changing Claude beyond the session. Its skills do not mention `laconic-check`, and the repair pass after an audit is a procedure Claude follows by hand. Where a reference does not cover a rule, Claude says so and leaves the choice to the user. For a GitHub reply, Claude matches the thread the user supplies and keeps any disclosure of AI use that the user or repository requires. The mode lasts for the session only, and the README says that nothing runs, is fetched or is installed. `laconic-tools build-plugin-dist` makes these changes from a table of exact sentences and fails if a sentence on `main` is not there exactly once. It also fails if a shipped text file names the checker or its settings file, or has one of a short list of phrases for installing software or looking up a rule.

## [plugin 0.6.1] - 2026-12-27

### Plugin: changed

- The plugin directory edition is named `laconic-prose`, because a listed plugin already uses the name `laconic`. Its commands are `/laconic-prose:laconic` and `/laconic-prose:laconic-prose`. The plugin installed from this repository is still `laconic@laconic`.
- The manifests that carry a version move from 0.6.0 to 0.6.1, which publishes the plugin directory edition again. The skills on `main` change only in 1 sample value.

### Plugin: fixed

- The plugin directory edition pre-approves no tools: from an unverified organisation the directory accepts only Read, Grep, Glob and LS in `allowed-tools`. Claude Code now asks before it runs `laconic-check` there, and that edition's README says so. The build fails if a skill would ship any other entry, or if the files other than the icon pass 500 KiB together. The skills on `main` keep their `allowed-tools`.
- The plugin directory edition ships each `NOTICE` as `NOTICE.txt`, because the directory accepts files by type and `NOTICE` has no extension. The build refuses any file without one except `LICENSE`. Nothing on `main` is renamed.
- A regression case of the prose skill shows its sample key as `YOUR_API_KEY`. The made-up value there before could be taken for a real key.

## [plugin 0.6.0] - 2026-12-27

### Plugin: added

- The browser page can be installed as an app and opens without a network after the first visit. Its content security policy now also allows the page's own manifest, icons and service worker, and text typed into the page still never leaves it.
- The browser page has a main landmark, a description, an icon and a picture for shared links. Its content security policy now allows images written in the page, which the icon needs.
- The browser page selects a finding's words in the text when a reader chooses the finding, by mouse or keyboard, and scrolls the page and the text to them. It allows for edits all before or all after those words since the lint, and lints the text again after any other edit.
- `skills/laconic-prose` clarifies voice-sample precedence over house style defaults, adds operational-verb, denominator, vivid-elaboration, caveat-gloss, drop-or-ground, embedded-instruction and starved-minimum rules, adds an on-demand `references/structured-documents.md` guide for briefs, guides and repository documentation, consolidates patterns and regression cases, adds 6 validated cases to `evals/cases.jsonl` (62 valid, 18 with regex checks), and adds `[drafting note`, `[note to assistant` and `[note to the assistant` to `laconic-check`'s opt-in `ai-placeholder` rule (#279).
- `INSTALL.md` documents the `.laconic-always` opt-in marker requirement (bash and PowerShell commands), an `exec` + `args` example and `command` fallback quoting limits for the standalone Copilot CLI `sessionStart` hook, and hook contract tests cover both marker-absent and marker-present Copilot states plus a shell-level smoke test in a spaced profile directory.
- `hooks/always-on.mjs` emits `{ "additionalContext": "..." }` JSON when `LACONIC_CLIENT=copilot` is set, `hooks/always-on.ps1` writes BOM-free UTF-8 bytes directly to standard output so Windows PowerShell 5.1 preserves non-ASCII characters, and `INSTALL.md` adds Kiro CLI install instructions, standalone Copilot `sessionStart` hook wiring and updated Hermes activation guidance (#275).
- The session skill's final check asks whether each paragraph moves the reader on with a fact, step or decision, rebuilding or cutting one that only restates or decorates whilst keeping any fact it holds, with a regression case; the pattern catalogue's word list adds 'signals', 'synergies', 'holistic' and 'powerfully'.
- `docs/rules.md` links each mapped rule to the Style Manual page and section that state it, read from the live pages, instead of to a heading of the repository's own summary. 14 rules are mapped, and the other 20 say they have no Style Manual basis: the AI-tell and link rules, `weekday`, and `word-choice`, whose 'whilst' and 'amongst' the Style Manual's word list does not follow. Each mapped rule is marked direct when the cited section states it (11 rules) or derived when it is house style and the section is background (3: `em-dash`, `clause-dashes` and `hyphen-consistency`); `lint --sarif` gives the same as each rule's `sourceRelation` property and in its help text. A test checks that every cited address is on stylemanual.gov.au and names a page and a section.
- INSTALL.md gives a route for chat applications and plain system prompts: paste `rules/laconic.md` into custom instructions or a system prompt, then lint replies with `laconic-check`. The compact rules load the `laconic-prose` skill only if it is installed, so they stand alone when pasted.
- `docs/rules.md` gives each rule a passing example beside its flagged ones and says which profiles change the rule and how to turn it off or silence one line; tests check every passing example and every one-line suppression. `laconic-evals lint-speed` times `laconic-check lint` on the Markdown files git tracks, and the README quotes a dated measurement.
- INSTALL.md gives the pre-commit hooks and the GitHub Action for `laconic-check`, and the `tests` workflow runs both hooks on clean and seeded text. The README shows `laconic-check diff` output and states the eval case count that `laconic-evals validate` now prints.
- Worked examples for editing dictated corrections and reading notices aloud, plus regression cases for corrected instructions, uncertainty and verbatim quotations.
- A skills-only edition for the Claude plugin directory: `laconic-tools build-plugin-dist` builds it from `main` without the hooks, tools or MCP server, refuses any file the directory would refuse from an unverified organisation, and a workflow validates it on pull requests and publishes it to the `claude-plugin` branch at each release, when the version in `package.json` rises.
- A listing icon for the Claude plugin directory, `.claude-plugin/icon.png`, cut from the banner's helmet: the directory build ships it and refuses any other image, or an icon that is not a complete square PNG of 512 to 2048 px under 2 MB.
- Warn when always-on mode cannot locate the plugin (#18).
- Run the full Python test suite and eval validation in CI (#19).
- Run eval model calls in parallel with `--jobs` (#11).
- A revisit trigger for each shortcut marker (#24).
- A README badge row, CodeQL, `CITATION.cff` and `llms.txt` (#37).
- Calibrate the eval judge with `judge.py --calibrate` against 10 hand-labelled responses; add a social post venue and 10 frozen holdout cases (#55).
- Report each response's length as a share of its case's `target_words` in `run_evals.py checks`, with 2 drafting cases that ask for about 400 and 150 words.
- `allowed-tools` in both skills pre-approves the `laconic-check` checks that read only the prose they are given: `laconic-check lint --warn -` on standard input and the MCP `lint` tool, plus the MCP `preserve` tool and `laconic-check lint --format json --warn -`, which its final scan runs, for `laconic-prose`. A `laconic-check` command that names files still asks. Claude Code clears the grant at the next message; tools not listed keep their usual permissions.
- Add `--setups` to `laconic-evals fact-survival report` so runs can verify custom setup lists instead of only the built-in 8.
- A Cursor plugin manifest, `.cursor-plugin/plugin.json` with a marketplace manifest, that packages both skills and the compact rules as an always-applied Cursor rule; `laconic-tools sync-rules` writes the rule from `rules/laconic.md` and `--check` fails when it is out of step.

### Plugin: changed

- The manifests that carry a version move from 0.5.0 to 0.6.0, which publishes the plugin directory edition again. That edition was last built on 15 November 2026, so it gains the changes to the skills, licence and icon made since then.
- Port `scripts/check_context_compat.ts` to `laconic-tools check-context-compat` (running `extensions/context-compat.ts` through Node's native TypeScript loader) and remove the standalone TypeScript script and Bun CI step.
- The plugin directory icon and the browser page draw platinum (`#E5E4E2`) where they drew ivory (`#FFFFF0`), which the house palette retired.
- The pattern coverage page moved from `docs/humanizer-coverage.md` to `docs/pattern-coverage.md`.
- Relicense Ryan Duguid's work under Apache-2.0 instead of FSL-1.1-ALv2; the MIT portions stay MIT. Earlier commits keep the licence their LICENSE file named.
- The GitHub prose reference keeps session IDs, local paths, private host names and internal IDs out of posted text, and points the reader to the public artefact instead.
- Make Laconic a full replacement for the 2 pattern lists credited in NOTICE.
- Forbid typical-range estimates in place of evidence.
- Move the compact rule's mechanics into a before-sending checklist (#34).
- Relicense under FSL-1.1-ALv2 (#25), replacing the Apache-2.0 licence adopted the same day (#22).
- Point repository links at EquityBot (#31).
- Keep figurative language in fiction, judging only its density (#55).
- State the fact-keeping promise as an aim until the fact-survival benchmark reports, and name 'humanizer' and 'no AI slop' in the README.
- Date the Style Manual rules with a 'rules last checked' line.
- Rule 8 sizes work by what is left and gives a time only with a measured basis; its example, 'about 15 minutes if the tests cover this', was a time with no measured basis.

### Plugin: removed

- `laconic-evals record`, which only replayed the 3 dated runs withdrawn from `evals/runs/`; with their inputs gone it could run against nothing in the repository. Git history at `8c7fcd12` keeps it.
- Withdraw pre-22 November 2026 README benchmark tables losing on output tokens or unit edits and non-benchmark rival links, and the humaniser table, fact-checker comparisons, public-set fact check and the 3 dated rival runs in `evals/runs/`, which do not win every row, keeping self-baseline wins; refresh the README, translations, CI workflows and tool help.

### Plugin: fixed

- The browser page and `docs/checker.md` say that the page's script never sends the reader's text anywhere. They said that it sends no requests, but it registers `sw.js`, which the browser then fetches.
- On a narrow or enlarged screen, the browser page's boxes and long findings stay inside the page.
- When a browser blocks WebAssembly or JavaScript, the page says that the checker did not load, and its buttons stay off. With no `WebAssembly` at all it said nothing.
- The browser page says when there is no text to lint or no original to check. It showed 'No findings.' and 'Passes.' for empty inputs.
- The browser page lists `lint`'s findings in reading order. `lint` still reports each line's findings in rule order.
- The browser page says what `laconic-check` is and links to the install steps, the list of rules and the project. It had no link.
- `laconic-evals fact-audit` classifies `changed` lines apart from meaning-word failures, `laconic-evals humanise` counts `changed` lines beside `dropped` lines, `laconic-evals validate` pluralises a single-case catalogue cleanly, all 5 READMEs name all measured Codecov crates and describe `changed` items, and the `pre-commit` CI job asserts `us-spelling:` output on a temporary file inside the checkout (#333).
- The rule reference's `bold-label` entry says where its suppression comment goes, `--only X` is described as running the rule alone, and 7 passing examples are now the corrected form of their failing example. `laconic-evals lint-speed` reports the true median for an even run count and the `laconic-check` version it timed, and the README timing names the commit it was measured at.
- The evaluation preflight now reports a runner's nonzero exit even if the runner had already called the expected skill. It retains the reported cost.
- The prose skill asks for each quotation to be kept word for word, sample sentences and examples included, and each name and term the draft uses, and for both to be compared with the draft before it finishes. It has not been measured again. In the rewrites of the AI Humanizer Benchmark's 2026-10 texts (#171) it had changed words inside sample sentences set in quotation marks and dropped a programme name; its 3 new regression cases come from those edits.
- The always-on banner names 'normal mode' beside 'stop laconic', as the skill turns off on either, and INSTALL.md shows how to run the shell and PowerShell versions of the hook where Node is missing.
- Claude Code installs follow each commit: `.claude-plugin/plugin.json` no longer declares a version, so `claude plugin update` stops skipping changes made since 0.5.0.
- Validate eval inputs and record requested model metadata (#20).
- Make hook trimming linear (#29).
- Remove the copy of the Australian Government Style Manual and correct the claim that it is CC BY 4.0: the manual is not openly licensed. The references now send agents to stylemanual.gov.au for rules they do not cover (#62).

### Plugin: security

- The Pi smoke test uses minimatch 11.0.9 when matching package resources from the checkout.

- Pin CI agent installs and disable lifecycle scripts (#28).
- Keep scenario prompts out of Claude CLI arguments and reject model values that could become options (#30).

## [laconic-check 0.15.2] - 2026-12-27

### `laconic-check`: added

- The release carries the first npm package file, `yungsnat-laconic-check-0.15.2.tgz`, built from the installer in `tools/laconic-check/npm`. The package holds no binary: on first use it downloads the release archive for Linux (x86_64), Windows (x86_64) or macOS (Apple silicon), checks it against the SHA-256 digest pinned in the package and keeps the binary in the user cache. Later runs check the cached binary against its own pinned digest and download it again if it differs. It needs Node.js 22 or later (#368).

### `laconic-check`: changed

- When a document has consecutive links to headings in the same Markdown file, `lint` reuses the checked path and still checks each heading (#363).
- Simplify how the checker stores protected phrases, with no change in behaviour (#369).
- The composite Action defaults to 0.15.2.

## [laconic-check 0.15.1] - 2026-12-25

### `laconic-check`: fixed

- `lint` reads the frontmatter, heading or code fence on line 1 of a file that opens with a byte order mark. It linted that frontmatter as prose, so a correct file failed, and `--metrics` counted its words (#346).
- The composite Action takes a finding's level from its rule and the active profile, not from '(advisory)' in its message. A link target that held those words turned a failing finding into a warning and left it out of the `--max-findings` total across batches (#346).
- The composite Action places each annotation on a file it linted. A link target shaped like a finding, such as `#a:3:4: bad: hmm`, put the annotation on a file that does not exist and could give the finding another rule's level (#346).
- `lint` stops writing to standard output when the reader closes its pipe, instead of panicking with exit 101, and keeps the exit status the files earned (#346).

### `laconic-check`: changed

- The composite Action defaults to 0.15.1.

## [laconic-check 0.15.0] - 2026-12-22

### `laconic-check`: fixed

- Tighten `staged-contrast` negative-listing matching and skip masked-lead and hard-break continuation lines in `signposting` (#336).

### `laconic-check`: changed

- Reuse single-pass extracted facts and pre-indexed sentence groupings across `preserve` and `diff` checks (#337).
- The composite Action defaults to 0.15.0.

## [laconic-check 0.14.1] - 2026-12-22

### `laconic-check`: added

- Add a checksum-verified local npm installer package and fixture tests under `tools/laconic-check/npm` (#332).

### `laconic-check`: fixed

- Match the millisecond abbreviation 'ms' case-sensitively in `preserve` so titled names after a year (such as '2026 Ms Arbuckle') no longer read as milliseconds, removing the held-out `h04` false alarm across `preserve`, `diff` and `preserve --strict`, and align `--help`, instructions and MCP `preserve` text for `changed` items and `check reversal` (#333).
- Pin `lint --sample` examples to distinct lines by file (#331).

### `laconic-check`: changed

- The composite Action defaults to 0.14.1.

## [laconic-check 0.14.0] - 2026-12-20

### `laconic-check`: added

- `lint --sample` profiles the rules that fire on a body of text: for each rule, its hits, the files it hit, its hits per 1,000 words and up to 2 example lines, most hits first, to standard error, or, with `--json`, as a `sample` object with schema version 1. It is built from the findings `lint` keeps, so it covers every rule, a project file's included, and findings and the exit status do not change (#328).

### `laconic-check`: changed

- The composite Action defaults to 0.14.0.

## [laconic-check 0.13.0] - 2026-12-20

### `laconic-check`: added

- `lint --statistics` prints a count of findings by rule, most first, to standard error, or, with `--json`, adds a `statistics` array instead, so a user can see which rules fire most on their own text. It holds rule names and counts only, and findings and the exit status do not change (#324).

### `laconic-check`: fixed

- `lint` now recognises CommonMark fenced code blocks opened on list-item marker lines (including nested markers and after ATX headings, thematic breaks and indented code), honours closing-fence length, character, trailing-whitespace and container-indentation rules, and closes open fences when their enclosing list item or GitHub alert ends (#323).

### `laconic-check`: changed

- The composite Action defaults to 0.13.0.

## [laconic-check 0.12.1] - 2026-12-18

### `laconic-check`: fixed

- The spacing check now scans leading list, quote and heading markers once per line, so long prefixes no longer slow it down at each gap (#310).
- Block, inline and link HTML comment scanners now recognise the WHATWG `--!>` comment closer in addition to `-->`, keeping abrupt `<!-->` / `<!--->` closers and open `<!--!>` / `<!---!>` prefixes aligned with WHATWG HTML5 (#320).

### `laconic-check`: changed

- The composite Action defaults to 0.12.1.

## [laconic-check 0.12.0] - 2026-12-16

### `laconic-check`: fixed

- The comma spacing check no longer rereads a long word at every letter (#308).
- `preserve` and `diff` now report a changed name when 'Kauri Lane(NSW)' becomes 'Kauri Lane(Vic)' in a matched sentence that did not already name the Vic branch. An attached qualifier can identify a name at the start of a sentence. It must be one word of letters or digits with at least one letter. Plural '(s)' and numeric notes do not count. A space before the opening parenthesis keeps the aside separate.
- A payee in running prose stays protected in bold or italics. A styled label at the start of a sentence and a name after a colon stay advisory unless a title or entity ending identifies a party.
- The titled name check in #270 applies to sentences such as 'Pay Mr Smith.' A line without a full stop, question mark or exclamation mark counts as a heading, where a changed name stays advisory.

### `laconic-check`: added

- `diff --receipt[=markdown|json]` prints a preservation receipt with file names, summary counts (`hunks`, `marked`, `unplaced`) and 1-based original and edited line spans for every dropped, changed or added protected item, matching `diff`'s hunk order and exit status, with shell completions for bash, zsh, fish and PowerShell (#300).
- `possible-typo`, an opt-in advisory rule, flags a lower-case word of 5 or more letters, used once, that is not in SCOWL's Australian English dictionary but becomes exactly one word in it when a dropped letter is restored or 2 swapped letters are put back ('ledgrs', 'amphibius'). Names, US spellings, compounds and known words with an ending added pass. It flags 3 of the 75 held-out human news articles, 2 of them for real typos, and adds about 450 KB to the binary for the dictionary. Turn it on with `--only possible-typo` or a project file.
- The composite Action defaults to 0.12.0. The installation guides now link to the Homebrew tap.

## [laconic-check 0.11.0] - 2026-12-14

### `laconic-check`: added

- `lint` proofreads without a dictionary. 3 rules fail it, each with a fix: `misspelling` (242 common misspellings such as 'recieve' and 'witholding', contractions without their apostrophe and a lower-case 'i' for the pronoun), `repeated-word` ('the the', across a line wrap too) and `spacing` (2 or more spaces between words, a space before punctuation, no space after a comma). 2 are advisory: `grammar` ('could of', 'they was', 'a error', 'less clients', 'their going to', 'each of the directors are') and `wordy-phrase` (69 phrases such as 'due to the fact that', 'made a decision' and 'end result'). Names, acronyms, identifiers, table rows and the forms that are right ('Wagga Wagga', 'had had', 'could of course', 'if it were', 'their working papers') pass. A file that was clean can now fail on a misspelling, a repeated word or spacing; `--disable misspelling,repeated-word,spacing` restores the old result (#293).
- `lint --metrics` also counts passives ('was approved', 'is not required'), intensifiers such as 'very' and 'really', and sentences of 30 or more words, in the text line and as `passives`, `intensifiers` and `long_sentences` in `--json`. Like the other metrics, they change no finding or exit status (#294).
- The Vale style gains `misspelling` and `wordy-phrase`, generated from `lint`'s lists. Like `us-spelling`, `misspelling` matches lower-case forms only (#295).

### `laconic-check`: fixed

- `preserve` and `diff` now flag reversed payment directions and swapped dates in short payment clauses, even when the names and amounts stay the same (#291).

## [laconic-check 0.10.0] - 2026-12-12

### `laconic-check`: added

- `preserve` and `diff` now preserve scientific notation (`1e6`, `2.5e-3`), case-sensitive SI prefixes (`mHz`/`MHz`, `mW`/`MW`, `mWh`/`MWh`, `mV`, `mA`), bit-vs-byte transfer rates (`bps`/`Bps` through `Tbps`/`TBps`), IEC binary units (`Kib`/`KiB` through `Pib`/`PiB`) and attached lowercase `us` microseconds without misclassifying spaced `US` (#280).
- Added `[drafting note`, `[note to assistant` and `[note to the assistant` to `laconic-check`'s opt-in `ai-placeholder` rule (#279), measured `preserve --strict` on brief sets and added a plain-to-linked party regression (#281), and published the 12 December 2026 matched-rule lint speed benchmark (#282).

## [laconic-check 0.9.0] - 2026-12-07

### Fixed

- `preserve` and `diff` now split a sentence-opening verb before a titled name (such as 'Pay Mr Smith' to 'Pay Mr Jones'), match on non-name words when a short sentence holds a clear name, and unwrap inline link, reference, footnote and HTML markup around name words (#270).
- `serial-comma` treats introductory prepositional phrases (such as 'Based on ...'), closed parenthetical titled appositives and trailing ', and not ...' contrast clauses as non-list punctuation instead of failing comma splices (#270).
- `date` in `laconic-check` flags all-numeric `d/m/yyyy` and `m/d/yyyy` calendar dates in prose paragraphs whilst skipping headings, pipe tables, paths, fractions and versions; `vale/Laconic/date.yml` flags the same numeric forms without Gregorian calendar or heading and table exclusions, and `vale/README.md` lists it (#270).

## [laconic-check 0.8.0] - 2026-12-07

### Added

- Advisory rule `ai-vocabulary` for stock vocabulary of machine prose where a plain word would do: 'delve', a figurative 'unpack', 'synergies', a 'holistic approach', 'navigate the complexities', an 'ever-changing landscape', 'this signals', 'underscores the need', 'leverage our', 'lean into our', 'foster a culture' and 'powerfully' before a verb such as 'illustrates'. The literal uses it recognises pass, such as 'unpack the boxes', 'cost synergies', synergies in a sentence about goodwill, a merger or an acquisition, borrowing that leverages a balance sheet, a real landscape, a process that signals a handler and 'Delve' capitalised after a sentence's first word, as a name; a literal use without one of the listed context words is still reported.
- Advisory rule `signposting` for transitions ('Moreover,', 'Furthermore,', 'Additionally,', 'Notably,', 'Importantly,' and 'Let's take a look at') that open 2 or more paragraphs of one document, headings and list items included; each paragraph after the first is reported, and one alone passes.
- 60 fabricated Australian accounting briefs in `tools/laconic-check/tests/` (40, and 20 held out), each with a meaning edit and a paraphrase, and a test that pins whether `preserve` and `diff` catch each edit and flag each paraphrase; `docs/brief-factcheck.md` gives the tables and explains each miss and unwanted flag (#266).
- The `tests` workflow measures `laconic-check` line coverage and uploads it to Codecov, and fails when any line in the coverage file is unhit; tests now hit every line of the crate (#263).
- `lint --sarif` gives each rule with a Style Manual basis a `sourceRelation` property, `direct` when the cited section states the rule and `derived` when the rule is house style with the section as background, and cites the page and section in the rule's help text (#254).

### Changed

- `staged-contrast` also flags a sentence that opens with 'Not', lists a second negation ('Not a hobby, not a job, but a calling') or an alternative to a noun phrase opened by 'a', 'an', 'the', 'this', 'that', 'these' or 'those' ('Not a fee, or a levy, but a tax'), and turns with 'but'. 'Not only ... but' and a sentence with no 'but' still pass. This can fail a run that passed before: `--disable staged-contrast` or `<!-- laconic-check-disable-next-line staged-contrast -->` silences it.
- `preserve` and `diff` fail on a party replaced in place, reported as `changed name`: a sentence that loses a clear name whilst the matching sentence of the edit gains a new one, or 2 clear names of a sentence given in the other order around the same words. A name is clear when it has a title (Mr, Ms, Mrs, Miss, Mx or Dr) or an entity's ending (Pty, Ltd, Limited, Inc, Proprietary, Trust, Nominees, Holdings, Partners or Super Fund), or is a run of 2 or more capitalised words inside a sentence that does not open it, follow a colon or sit in emphasis, on a line that is not a heading. Any other lost or added name still gets only a `check` line. An edit that passed 0.7.0 can now fail `preserve` and `diff`, and no option turns this off. It also fails a shortened or expanded term that is not a party, such as 'the Australian Taxation Office' to 'the Tax Office' (#266).
- `preserve` and `diff` fail when 'each', 'every' or 'all' is narrowed to 'most', 'some' or 'many' in the matching sentence, reported as `changed quantifier`. An edit that passed 0.7.0 can now fail; with `--loose`, `preserve` lists it to check instead (#266).

## [laconic-check 0.7.0] - 2026-12-06

### Added

- `laconic-check diff <original> <edited>` prints the edit hunks by line and marks each that drops or adds an item `preserve` reports, such as a number, quotation, negation or code, read in the context of its fence or wrapped quotation; it exits 1 when a hunk or item is marked, so unlike `preserve` it also fails on an addition.
- 2 opt-in failing rules for links that lead nowhere, checked offline: `broken-anchor`, a `#fragment` with no heading or HTML id in the same file or a reference link with no definition, which needs only the text; and `broken-link`, a relative target that names no file or folder (or one only in another letter case) or a `file.md#fragment` whose file has no such heading. `broken-link` reads only inside the folder `lint` runs in (the repository root for the Stop hook, the workspace folder for the language server), never through a symbolic link or junction, with caps on reads and file size. `--only`, a project file or the `docs` profile turns them on.
- Opt-in advisory rule `reference-shape` for malformed labelled ISBN-10, ISBN-13 and modern arXiv identifiers, checked offline without network calls. `--only`, a project file or the `report`, `essay` and `docs` profiles turn it on.
- 2 tests: 8 casual samples (chat messages, a short email and forum replies, with a typo, an emoji and fragments) raise no finding from any rule, default or opt-in, and chatbot closers such as "Hope this helps!" are flagged by the `closer` rule alone, by design.

### Fixed

- `broken-link` and `broken-anchor` follow CommonMark 0.31.2 in 4 more places: inline link destinations and titles separate only with spaces, tabs and at most one line ending; block quote lines holding only `>` markers end their paragraph; definition lines keep trailing non-space whitespace as prose; and type 6 or 7 HTML blocks stay raw HTML throughout, keeping HTML attribute checks.
- `broken-link` and `broken-anchor` skip a `](` whose `]` closes an earlier `[...]` pair (`[a] b](#x)`), as CommonMark 6.3 pairs brackets; a nested link, a `]` in a code span, tag, autolink or inner link title, and a link text that wraps lines still close link text.
- `broken-link` and `broken-anchor` read link syntax as CommonMark does in 3 more places: a `](` with no unescaped `[` before it since the last blank line opens no link; a definition takes one title, which may run on to later lines; and a bare target ends at a space or an ASCII control character, after which only spaces or tabs, or a title, may follow on its line. Known limits: a `](` is still read after any unclosed unescaped `[` before it with no blank line between, in its paragraph or in another block such as a heading or list item just above, and a quotation line holding only `>` does not count as blank; and a title is missed where one of its lines ends in a hard break or where lint cuts the paragraph at a line CommonMark reads as its continuation, such as one opening with `#`, `|`, `<b>` or `2.`.
- The link rules read more HTML blocks as CommonMark does: a block may open on a list item's marker line (`- <pre>`), up to 4 spaces after the marker and, after paragraph text, only on a bullet or an item numbered 1, and ends inside that item; a block of type 7 opens only on a tag (never an autolink) at the start of a block, not on a line that continues a paragraph; a list item inside a block of type 6 or 7 defines nothing, unless a fence or a block of types 1 to 5 inside it has just closed; a block that interrupts a paragraph ends the list items it is left of; and only the opening tag of a `<script>`, `<style>` or `<textarea>` block is read for `href` and `src`. In an alert, every rule now counts the 4 columns of indented code from after its `> `, in a list item too, so a line 3 or 4 spaces after the `>` is prose, and an HTML block that opens in an alert inside a list item ends with the alert or the item, however far its later lines start after their `>`; a later line whose `>` sits left of the item's content is still read in the item, as before.
- `reference-shape` stops reading an ISBN at a space once 13 digits are read, as an ISBN has 13 digits at most, so `ISBN 9780306406158 2020` reports a failing ISBN-13 checksum instead of 17 characters.
- `broken-link` and `broken-anchor` read more reference definitions as CommonMark does: a bare label takes the next line when it is one `<target>` and nothing else, unless that line opens an HTML block that can interrupt a paragraph, a list item may hold a definition (after paragraph text, only a bullet, an item numbered 1 or a sibling item left of the open item's content, and never a marker 4 or more columns past the content of the item it sits in, which is indented code or paragraph text), a tab before a nested item's marker counts as its indent, and a line of `=` with no paragraph above, or an indented line after a hard break or table row, no longer lets the next line define. A line with anything but spaces or a title after its target, such as `[1]: Smith, J. (2020)`, is text and defines nothing, at top level as well as in a list item. A title, on the target's line or the next, is read only when nothing but spaces or tabs follows its close. Every rule now reads list nesting by each open item's content column: a line after a blank line sits in the deepest item its indent reaches, so one 4 or more columns past that item's content is indented code, and a marker that far in after paragraph text continues the paragraph instead of opening an item. An HTML block that opens in an outer item after a nested one is tracked in the outer item, so it ends at the first line left of that item's content.
- Lint masks an inline link before its rules run only when its destination and title are ones CommonMark reads, so `[your name](see below)`, an angle-bracket destination broken by a line break and a title with no space before it stay prose; the first 2 now raise `ai-placeholder`. Masking opens no link at an escaped bracket, a bracket inside a code span or a `](` with no `[` (the link rules read one only after an unescaped `[`), and pairs backtick runs as CommonMark and the link rules do, so a link inside a double-backtick code span is code. The link rules also skip a `]` inside a code span, so `[a `]` b][c]` is a reference link. Masking still reads 2 shapes as links that CommonMark does not: an outer link around an inner one, and a `[` closed by a `](` inside a raw HTML tag. A paragraph of unclosed links is masked, and a line of backtick runs that lengthen one by one is read, in linear time.
- The link rules read HTML blocks of CommonMark types 1 to 5 as CommonMark does: `<!-->`, `<!--->` and `<?>` are whole blocks, a tag 4 or more columns into its container opens none, a fence line inside an open block, or on the line that closes it, opens no fence (for HTML comments too), an open block's lines hold no Markdown links or definitions though a `<pre>` block's HTML `href` and `src` targets, and those of the tag that opens a `<script>` block, are still checked, and a block that opens inside an alert, or in a list item after its marker line, is tracked there and ends with its container, as does the paragraph it held.
- The opt-in rules take time in proportion to a paragraph's length: `ai-placeholder` compared each character with every link in its paragraph, so a single paragraph of 16,000 lines of links took about a minute in a release build.
- `ai-placeholder` reads a link's destination and title as CommonMark does, so a `[TODO]` or `[TBD]` link label is no longer flagged when its title holds `)` or is parenthesised, its destination is in angle brackets with a space, or its destination holds balanced parentheses.

## [laconic-check 0.6.1] - 2026-11-25

### Added

- `laconic-check instructions [config|rules]` prints what a coding agent needs to use the checker in a repository, the project file's keys or every rule with its kind; `laconic-check mcp` offers the same text as the prompt `instructions`, and the completions cover it.
- A test that one `[protect]` phrase exempts every seeded fault from its rule, through the filter the CLI, MCP server, language server and Stop hook share.
- Fuzz targets and CI matrix entries for `lsp`, `hook`, `action-lint` and `settings`.

### Changed

- The composite Action (`action.yml`) now runs `laconic-check action-lint` instead of the removed `tools/laconic-check/action/lint.sh` script, requiring `laconic-check` 0.6.0 or later (#206).
- Name `laconic.toml` beside `.laconic-check` in `--help`, completions, `mcp` and `action.yml`.

### Fixed

- `laconic-check action-lint` only treats `--warn` as warning mode when passed as an option before `--`, so a configuration file or Markdown file named `--warn` still enforces `--max-findings` across batches (#207).
- `laconic-check action-lint` parses `project/<id>` rules so multi-batch `--max-findings` totals include them and workflow annotations emit for them.
- `laconic-check action-lint` strips trailing `\r` from CRLF `LACONIC_FILES` and `LACONIC_ARGS` inputs whilst still refusing filenames containing interior line breaks.
- `ai-placeholder` skips Markdown links `[label](url)` and avoids double-firing on `TODO` or `TBD` inside closed bracket placeholders.

## [laconic-check 0.6.0] - 2026-11-24

### Added

- Add opt-in deterministic substance-heuristic and chat-filler rules (`unanchored-magnitude`, `unattributed-superlative`, `unnamed-evidence`, `ai-placeholder` and `chat-filler`), profile-gated so default `lint` stays unchanged; emit separate `severity` and `confidence` axes plus a non-authorship `scope` note in JSON and SARIF output; add `--format <text|json|sarif>` with 4-shell completions; support `laconic.toml` and author `[protect]` phrase exemptions; and document frozen-findings repair in the bundled prose skill (#204).
- `laconic-check lint` adds register presets (`--profile <email|report|docs|chat|essay>` and `profile = <name>` in `.laconic-check`), the opt-in advisory `unglossed-term` rule for unfamiliar uppercase acronyms used without an earlier gloss, and `--metrics` for per-file and overall distributional prose metrics in text and JSON output (with matching shell completions) (#200, #205).
- `laconic-check completions <bash|zsh|fish|powershell>` prints shell completion scripts covering every subcommand, flag and built-in rule, with no external dependencies (#199).
- `laconic-check action-lint` does the composite Action's lint step in Rust: it lints with the binary in `LACONIC_CHECK`, as the script does, and prints each finding as a workflow annotation (#203).
- `laconic-check` release builds strip symbols (`strip = true`), declare `[package.metadata.binstall]` metadata for `cargo-binstall` and publish an attested SPDX SBOM (`laconic-check.spdx.json`) (#197).
- `laconic-check mcp` speaks MCP 2026-07-28 beside the handshake versions: a request naming `2026-07-28` in `_meta` is served with no `initialize`, `server/discover` names the versions spoken without a handshake, a request naming another version in `_meta` gets error -32022 listing them, and `ping`, which 2026-07-28 removed, is not served to it. A request with no version in `_meta` is served as before (#184).
- `laconic-check lsp` offers each fix `lint` knows as a quick fix: a code action of kind `quickfix` that replaces the flagged text, for US spellings, 'while' and 'among', unneeded hyphens, number words, Latin abbreviations, times, dates, a space beside a percentage or currency sign, double quotation marks around prose, invisible characters other than joiners and isolates, and a project rule's replacement. It offers none where the rule needs a rewrite or a judgement (em dashes, stock phrases, staged contrasts, possible serial commas, a weekday that does not match its date, the advisory rules), none in indented code or a name ('the Five Eyes'), none that would reach past the flagged words, no `source.fixAll`, and fixes only for clients that take versioned edits (Neovim amongst them, though it does not advertise them, once a document has changed since it opened), so a fix computed before the document changed is refused (#187).
- A Vale style, `vale/Laconic`, generated from `lint`'s rule table and word lists by `laconic-tools vale-style` and attached to each release as the Vale package `Laconic.zip`. Its 17 rules link to `docs/rules.md`; the 7 `lint` rules a regular expression cannot express are listed in `vale/README.md`. A workflow runs Vale 3.27.0 on fixtures whose findings `lint` must match line for line.
- `lint` and `preserve` in the browser: `tools/laconic-web` compiles them to WebAssembly with no dependencies, and `laconic-tools web-page` puts it into `web/index.html` as one file whose content security policy blocks every request. A workflow tests the crate, opens the page in headless Chromium and publishes it with GitHub Pages once Pages is turned on.
- A `[rules]` section in `.laconic-check` for a project's own word substitutions and banned phrases, `id: phrase = replacement` or `id: phrase =`, reported as `project/<id>` by `lint` in text, `--json` (with a `null` `url`) and SARIF (after Laconic's rules), by the MCP `lint` tool, by the language server and by the Stop hook. A lower-case phrase matches in any case and one with a capital only as written; text written as its replacement is not flagged. `disable`, `only` and suppression comments accept the ids; a malformed line or unknown section is an error with its line.
- The MCP `lint` tool applies the `.laconic-check` file in the server's working directory, reread on each call: its `disable`, `only`, `accept` and `[rules]`. Before, it applied none of them.
- `preserve` lists a possible reversal to check on a `check reversal:` line, which never fails: a sentence of the edit that states without a negation the word a sentence of the original negated, when the 2 share at least half of the original's content words. The original's negations are 'not', 'never', 'cannot', 'no', 'none' and words ending in 'n't', and 'no more seats' negates 'seats'. 'not just' and 'not only' add rather than negate, and an edit sentence with its own negation or 'rather than' is not a reversal.
- `preserve` reports a dropped or added day name, such as 'Thursday', and reads a plural such as 'Sundays' as its day.
- `laconic-check lsp`, a language server over standard input and output: it publishes `lint`'s findings for each open Markdown document as diagnostics, warnings or hints for advisory rules, each linked to its rule, with the settings of the `.laconic-check` file in the innermost workspace folder that holds the document. A project file it cannot read or parse is one error diagnostic. Positions are in UTF-8 when the client offers it and UTF-16 otherwise.
- `laconic-check hook`, an opt-in Stop hook for Claude Code and Codex: once a turn, before the agent finishes, it lints the repository's uncommitted Markdown with the top-level `.laconic-check` file and, if `lint` would fail, asks the agent to look at up to 50 failing findings. It says nothing outside a Git repository, and exits 1 when Git fails otherwise or a Markdown file cannot be read.
- An `accept` line in `.laconic-check` lists words of letters only that `us-spelling` does not flag, each matched as a whole word in the same case.
- `lint --sarif` prints a SARIF 2.1.0 log for GitHub code scanning: every rule with its description and link, and each finding at level `warning`, or `note` if advisory, located by the file's absolute `file` URI and a one-character region in UTF-16 code units. The exit status is unchanged; `--sarif` cannot be combined with `--json`.
- The MCP `preserve` tool takes an optional boolean `loose`, which does what `preserve --loose` does; without it, or with `false`, a lost word such as 'often' is still reported as dropped. Any other value is an error.
- `preserve --loose` lists a lost word of frequency, quantity, ability, prediction, cause or hedging, such as 'often', 'some', 'can', 'will', 'because' or 'likely', on a `check meaning word:` line that does not fail; without it, these losses fail as before. On the fact audit, 64 of the 258 rewrites the paper marks fully kept pass with `--loose` (23 without), and all 105 it marks altered still fail. `evals/fact_audit_agreement.py --loose` measures it.

### Changed

- Relicense under Apache-2.0 instead of FSL-1.1-ALv2. Releases 0.2.0 to 0.5.0 keep FSL-1.1-ALv2 (0.1.0 was MIT), each turning Apache-2.0 2 years after it was made available.
- Builds need Rust 1.100 or later: `rust-toolchain.toml` pins 1.100.0 for every crate in the repository, and each crate declares `rust-version = "1.100"`.
- Release builds use link-time optimisation and one codegen unit, so the Linux binary is about a fifth smaller and starts slightly faster (#119).
- The Action's `args` input documents that it splits at spaces, tabs and new lines and keeps quotation marks as written, so an option's value cannot contain a space, and that a project file whose path has one can go in the working directory as `.laconic-check`.

### Removed

- The deprecated Node MCP server, `tools/laconic-check/mcp/server.mjs`, which only a laconic-check 0.2.0 binary needed. Upgrade to laconic-check 0.3.0 or later, then run `laconic-check mcp` (#202).

### Fixed

- `unglossed-term` passes the Style Manual's example BHP, Australian forms such as ABC, CSIRO and ANZAC, widely known names such as NASA and COVID, repository files named in prose (README, LICENSE), words in capitals for emphasis ('NOTE', 'FAILED') and an acronym named in the sentence ('is called SLSA', 'SLSA stands for'). On the outside corpus it flags 17 of 75 held-out articles, down from 21 (#201).
- `lint` columns after a character whose lower case is longer, such as 'Ä°', no longer shift by one on that line.
- An argument that is not valid Unicode, such as a Latin-1 file name on Linux, is a usage error (exit 2) naming it with replacement characters, where `laconic-check` panicked (exit 101) (#192).
- Each `laconic-check` binary archive carries `LICENSE` and `NOTICE` beside the binary, and the release workflow fails if an archive holds anything else; the archives of 0.1.0 to 0.5.0 held only the binary.
- The `web` workflow takes the browser page's snapshot again, up to 3 times, when Chromium took it before the checker had run (this failed one run on `main`). When a check fails, it shows the page's statuses.
- `preserve` no longer reports '00' as dropped when an edit writes a time on the hour without its minutes, such as '5:00 p.m.' as '5pm'. A colon number is a time only after a word such as 'at' or 'until', before 'am' or 'pm', or after 'to' or 'and' that follows a time, so a ratio such as '5:30' stays 2 numbers.
- `lint` reads back only the few words that could spell a parenthesised acronym, not the whole paragraph before it, so many definitions in one paragraph take linear time: 4,000 in a debug build took 8.1 seconds and now take about as long as 8 times 500.
- `lint` no longer reads an apostrophe that elides the start of a year or word ('90s, '22, 'em, 'til, 'tis, 'twas) as an opening quotation mark, which hid the prose up to the next closing apostrophe: in `In the '90s, organized teams' work`, 'organized' is now flagged.
- The MCP `lint` tool's description names every rule, listed from the rule table, and `preserve`'s names quotations, which it has always checked.
- `preserve` reads a range written with a spaced dash ('30 â€“ 60 grams') or a hyphen that waits for the upper bound's unit ('a 45- to 60-minute ride') in that unit, and compares a quotation set as its own sentence without its new capital or question mark, so 'can I afford to publish this book' to 'Can I afford to publish this book?' no longer reports a dropped quotation. Each was a false alarm on a rewrite the fact audit marks fully kept.
- `preserve` looks each name up in a set of the edit's runs of 2 and 3 words instead of searching the whole edit for it, so 16 times the names no longer takes about 240 times as long in a debug build; 32,000 names took 1.3 seconds and now take 0.7 in a release build. A name now counts as kept only as whole words: 'Jane Smith' is kept in '(Jane Smith)', 'Jane Smith's' and 'Jane Smith-Jones', but no longer in 'Jane Smithson'. The fact audit's results are unchanged.
- `lint` no longer rescans a whitespace-free token for each word it holds, so minified text takes linear time: 80,000 characters of 'a,' took about 6 seconds and twice the text 4 times as long (#119).
- `preserve` compares numbers and quantities through hash sets, so a text of many numbers takes linear time: 16,000 numbers took about 1 second and twice as many 5 times as long.
- `lint` checks the body of a GitHub alert, such as `> [!NOTE]`, as prose; it skipped every block quotation (#111).
- `lint` lints the remaining files after one it cannot read, then exits 2; it stopped at that file, so `--json` printed nothing (#112).
- The Action refuses `--sarif` in `args`, as it refuses `--json`: with a release that has `--sarif`, it would log the SARIF and annotate no finding.
- The Action lints a large repository in several `laconic-check` calls, so the Windows command-line limit no longer stops it. It counts the failing findings of all the calls against `--max-findings`, taken from `args` or the project file as `lint` takes it, so no call has to hold every file with a failing finding. A path named twice in `files` is linted once.
- `preserve` reads 'dollars', 'euros' and 'yen' after a number, or after both bounds of a range, as its currency, so '$30 billion' to '30 billion dollars' and '$5-10' to '5-10 dollars' no longer fail, and reads every mark in the Unicode Currency Symbols block, so 'â‚¹500' to 'â‚©500' now fails. 'Pounds' after a number is money when either text writes 'Â£' with that number, so 'Â£5' to '5 pounds' no longer fails or lists an added '5 lb'. Report lines change with it: a dropped '30 dollars' is now 'dropped number: $30'.
- `preserve` reads both bounds of a range in its unit, whether written with a hyphen, an en dash, 'to', 'and' or 'or', so '45 to 60 minutes' to '45-60 minutes' or '45â€“60 minutes' no longer reports 'dropped quantity: 60 minute', '30 to 60 grams' to '30-60 grams' no longer reports '60 g', and '5-10 kg' to '5 to 10 g' now fails.

### Security

- The deprecated Node MCP server, `mcp/server.mjs`, looks for `laconic-check` only in PATH's fully qualified entries when `LACONIC_CHECK` is not set, and reports an error naming `LACONIC_CHECK` when none holds it. Before, Node on Windows looked in the server's working directory first, as it does through a relative PATH entry such as `.` on any system, so a `laconic-check` planted in the project the client ran in ran on each call.

## [laconic-check 0.5.0] - 2026-11-13

### Added

- `preserve` lists names of 2 or 3 capitalised words that an edit added on a new `check added name:` line, which never fails, and reads ms, mg, g, L, mL, Â°C and Â°F, and 'degrees Celsius' and 'degrees Fahrenheit', as units (#105).

### Changed

- `preserve` keeps a number's sign, accounting brackets around money or a comma-grouped figure, such as '($250)' or '(1,200)', and currency, so '-3%' to '3%', '(1,200)' to '1,200' and '$500' to 'Â£500' now fail. Its report lines change with them: a dropped '$1,200' was 'dropped number: 1,200' and is now 'dropped number: $1,200', and a bracketed '(1,200)' is '-1,200', so a script that parses the report sees new values (#105).

### Fixed

- `--version` and `--help` print to standard output and exit 0; they printed usage to standard error and exited 2 (#104).
- `lint` reads a file whose frontmatter never closes, and prose on a line that opens with an HTML tag, such as `<sub>Note</sub>`; it skipped both without saying so. Attribute values inside tags no longer give findings (#109).
- `preserve` reads every negative contraction, such as 'didn't' and 'wasn't', as 'not', keeps the modal in 'can't' and 'won't', and skips bold ordered list markers such as '**1.**' (#105).

## [laconic-check 0.4.0] - 2026-11-12

### Added

- `preserve` checks quotations word for word, skipping elisions and reading a quotation after a colon or dash (#81).

- Advise, without failing `lint`, on stacked hedges such as 'could potentially' and 'may possibly'.
- `laconic-tools calibrate` counts each rule's findings on 150 human-written articles from jenna-russell/human_detectors, split into calibration and held-out halves. The rule reference shows the held-out rate, and a test keeps each new advisory under 5% of the held-out articles.
- Advise, without failing `lint`, on a compound written both closed and hyphenated in one document (`hyphen-consistency`) and on an acronym used before the parenthesised definition that introduces it (`acronym-before-definition`). Neither flags any of the 150 outside human articles in the rule reference.
- Flag a space in '5 %' and '$ 27.99', the decade form '1980's' and the date form '21st of September'.
- Advise, without failing `lint`, on 3 or more bullets in a row that open with a bold label; `humanise_metrics.py` reports these runs.
- Attest each release archive's build provenance, and attach an MCP bundle and Scoop, Homebrew, winget and MCP Registry manifests to each release, written by `laconic-tools package-manifests`.
- A rule reference, `docs/rules.md`, generated from one rule table: what each rule flags, examples, its Style Manual section and its rate on human prose, with a Style Manual coverage table. The usage text and the MCP `lint` description link to it, and a false-positive issue form links back.
- A seed for `weekday`; the seed check now covers every rule in the table, each example flags its rule on its own, and a finding can name only a rule in the table.
- `lint` options for use as a gate: `--json`, `--disable` and `--only` for rules, `--max-findings`, `--commit-msg` for Git commit messages and `--config`, with a `.laconic-check` project file. A `<!-- laconic-check-disable-next-line rule -->` comment silences the named rules on the next line, and an `unused-suppression` advisory flags one that silences nothing. An unknown option, rule name or count exits 2. README lists the exit statuses.
- Pre-commit hooks for Markdown files and commit messages, and a composite GitHub Action that downloads a laconic-check release, checks its SHA-256 and annotates each finding.

### Fixed

- Link the C runtime statically in the Windows binary, which needed the VC++ redistributable.
- Stop reading 'may' after an ordinal as the month in 'the 13th may be rooted', found by a run over 150 human articles.
- End `preserve`'s report with both lengths in words and the edit's as a share of the original's.

## [laconic-check 0.3.0] - 2026-11-04

### Added

- Serve `lint` and `preserve` as MCP tools with `laconic-check mcp`, with nothing else to install (#65).
- Flag hidden Unicode tag runs and bidirectional embeddings, overrides and isolates as residue, leaving the England, Scotland and Wales flags alone (#66).

### Deprecated

- The Node MCP server, `tools/laconic-check/mcp/server.mjs`, kept for 0.2.0 binaries; it will be removed in a later release (#65).

## [laconic-check 0.2.0] - 2026-11-02

### Added

- Flag staged contrasts and reveal questions (#10).
- Flag unnecessary hyphens (#13).
- Report protected items an edit added, failing on them only with `--strict` (#26).
- Report dropped quantifiers, modals and bounds in `preserve` (#35).
- Report changed sizes, units and dated months, and dropped commitments, hedges, conditions and order words, in `preserve`; list possibly lost names as advice (#42). `preserve` counts from earlier runs are not comparable.
- Advise, without failing `lint`, on clause dashes in 2 or more sentences of one paragraph; flag the stock phrases 'innovative' and 'practical solutions' and timeless openers (#55).
- Fuzz `lint` and `preserve` weekly in CI, through a new library target (#60).

### Changed

- Relicense under FSL-1.1-ALv2 (#25); 0.1.0 was MIT.
- Calibrate the human-prose test on 3 Productivity Commission reports (CC BY 3.0 AU) instead of the Style Manual copy, and make `gen_au_words.py` take the manual's text as an argument (#62).

### Fixed

- Catch prose patterns across wrapped Markdown lines (#16).
- Stop date checks from joining separate clauses (#17).
- Make dictionary parsing linear (#29).
- Stop flagging commas that join 2 clauses as serial commas (#36).
- Stop suggesting -ise forms for words built on size, seize and prize, such as downsizing, outsized, resized, prized and seizing (#62).

## [laconic-check 0.1.0] - 2026-10-20

### Added

- The `lint` and `preserve` commands (#2).
- The MCP server and seeded-fault measurement.
- Stock-phrase linting (#5).
- Flags for mismatched weekdays (#6).
- Prebuilt binaries published on a release tag (#8).

### Changed

- Make the serial-comma rule precise enough to act on (#7).

## [plugin 0.5.0] - 2026-10-19

### Changed

- Turn the i-have-adhd fork into Laconic: concise, answer-first output in correct Australian English, with the No AI Slop prose skill merged into the response rules.
- Rename every adapter, hook, flag, manifest, test and doc to `laconic`.

### Plugin 0.5.0: removed

- The stale translations, upstream eval results and logo.

For versions before 0.5.0, see the history up to commit `0904dda`, which released i-have-adhd 0.4.1.

[Unreleased]: https://github.com/yungSNAT/laconic/commits/main
[laconic-check 0.8.0]: https://github.com/yungSNAT/laconic/releases/tag/laconic-check-v0.8.0
[laconic-check 0.7.0]: https://github.com/yungSNAT/laconic/releases/tag/laconic-check-v0.7.0
[laconic-check 0.6.1]: https://github.com/yungSNAT/laconic/releases/tag/laconic-check-v0.6.1
[laconic-check 0.6.0]: https://github.com/yungSNAT/laconic/releases/tag/laconic-check-v0.6.0
[laconic-check 0.5.0]: https://github.com/yungSNAT/laconic/releases/tag/laconic-check-v0.5.0
[laconic-check 0.4.0]: https://github.com/yungSNAT/laconic/releases/tag/laconic-check-v0.4.0
[laconic-check 0.3.0]: https://github.com/yungSNAT/laconic/releases/tag/laconic-check-v0.3.0
[laconic-check 0.2.0]: https://github.com/yungSNAT/laconic/releases/tag/laconic-check-v0.2.0
[laconic-check 0.1.0]: https://github.com/yungSNAT/laconic/releases/tag/laconic-check-v0.1.0
[plugin 0.5.0]: https://github.com/yungSNAT/laconic/commit/3eb0a03
