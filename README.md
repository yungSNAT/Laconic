<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/banner-phone-light.svg">
    <source media="(max-width: 600px)" srcset=".github/assets/banner-phone.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/banner-light.svg">
    <img src=".github/assets/banner.svg" width="100%" alt="Laconic. Answer first. Built to keep facts. Australian English. Pixel art of a crested Spartan helmet beside the Laconic wordmark in slab-serif block letters.">
  </picture>
</p>

<div align="center">

[![tests](https://github.com/yungSNAT/Laconic/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/tests.yml)
[![Codecov](https://codecov.io/gh/yungSNAT/Laconic/graph/badge.svg)](https://codecov.io/gh/yungSNAT/Laconic)
[![Mutation score (text diffs)](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FyungSNAT%2FLaconic%2Fmain%2F.github%2Fmutation-score%2Fbadge.json)](.github/mutation-score/report.md)<br>
[![SonarCloud](https://sonarcloud.io/api/project_badges/measure?project=EquityBot_Laconic&metric=alert_status)](https://sonarcloud.io/summary/new_code?id=EquityBot_Laconic)
[![Codacy code quality](https://app.codacy.com/project/badge/Grade/623f5ab312d4497c9e8161e547c95f44)](https://app.codacy.com/gh/yungSNAT/Laconic/dashboard)
[![CodeQL](https://github.com/yungSNAT/Laconic/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/codeql.yml)
[![dependencies (laconic-check)](https://deps.rs/repo/github/yungSNAT/Laconic/status.svg?path=tools/laconic-check)](https://deps.rs/repo/github/yungSNAT/Laconic?path=tools/laconic-check)
[![dependencies (laconic-tools)](https://deps.rs/repo/github/yungSNAT/Laconic/status.svg?path=tools/laconic-tools)](https://deps.rs/repo/github/yungSNAT/Laconic?path=tools/laconic-tools)<br>
[![SLSA build provenance](.github/assets/badges/slsa.svg)](https://github.com/yungSNAT/Laconic/attestations)
[![OpenSSF Scorecard](https://raw.githubusercontent.com/ryanduguid/.github/badges/yungSNAT/Laconic.svg)](https://scorecard.dev/viewer/?uri=github.com/yungSNAT/Laconic)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/16132/badge)](https://www.bestpractices.dev/projects/16132)
[![OSV-Scanner](https://github.com/yungSNAT/Laconic/actions/workflows/osv-scanner.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/osv-scanner.yml)
[![VirusTotal](.github/assets/badges/virustotal.svg)](https://github.com/yungSNAT/Laconic/releases/latest)<br>
[![release](https://img.shields.io/github/v/release/yungSNAT/Laconic?filter=laconic-check-v*&color=66023C&labelColor=000000&style=flat)](https://github.com/yungSNAT/Laconic/releases?q=laconic-check-v&expanded=true)
[![licence: Apache-2.0](.github/assets/badges/licence.svg)](LICENSE)

[Install](#install) · [Use](#use) · [What changes](#what-changes) · [Evaluation](#evaluation) · [Checker](#checker) · [Always on](#always-on) · [Development](#development) · [Credits](#credits) · [Licence](#licence)

English · [Español](README.es.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md)

</div>

Laconic is a free AI 'humanizer' (humaniser) and 'no AI slop' skill for Claude Code, Codex, Antigravity, Hermes Agent and other coding agents and chat assistants. It is for people who want direct replies without filler. It makes the model lead with the answer, mark what it has not verified and stop when the answer is complete, and tells it to keep every fact, step and caveat the reader needs. It instructs the model to write every original sentence to the Australian Government Style Manual, with the house overrides listed in the skill.

- To humanise AI-written text, ask the agent to humanise it. The prose skill removes AI writing patterns and leaves the text shorter, not padded with performed personality.
- The bundled checker flags dropped or altered facts in an edit. It makes no model call and has no runtime dependencies.
- It installs as a plugin or skill, under the Apache licence.

Keeping every fact is an instruction to the model, not yet a measured result (see the limits under Evaluation).

<table>
<tr>
<td align="center" width="33%"><h3>4.63 against 4.07</h3>against the plain 'Answer concisely.'<br><sub><a href="#evaluation">house rubric, 45 cases; 6 blockers against 29</a></sub></td>
</tr>
</table>

It comes from Laconic's own harness on 20 October 2026, with one generating model. [Evaluation](#evaluation) gives the limits and the commands to rerun them.

## When Laconic fits
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-yungsnat-laconic-4e65be91/badge.svg)](https://www.tensorblock.co/mcp/servers/github-yungsnat-laconic-4e65be91)


Laconic fits when you want direct answers and plain Australian English from an agent you already use. Choose something else when:

- you write in American English or another language, because the rules and the checker follow Australian usage, falling back to British
- you want a chatty tone, which Laconic takes out
- you need proof that an edit kept its meaning. A clean checker result does not check meaning, so a person still has to read it.

## Install

Paste this into your agent:

```text
Install the laconic skill/plugin from https://github.com/yungSNAT/laconic, following the repository's AGENTS.md.
```

Or follow the [installation instructions](INSTALL.md) for your agent. For Claude Code, choose 1 edition.

The Claude plugin directory edition has only the 2 skills and lacks the full `laconic@laconic` plugin's hooks, so type `/laconic-prose:laconic` to turn it on for the session.

**Claude plugin directory**

```bash
claude plugin install laconic-prose@anthropic-plugin-directory
```

**Full plugin**

```bash
claude plugin marketplace add yungSNAT/laconic
claude plugin install laconic@laconic
```

For any agent the Skills CLI supports:

```bash
npx skills add yungSNAT/laconic --global --agent "*" --yes
```

## Use

Restart the agent. If you installed Laconic outside the directory, type `/laconic`. Laconic stays on for the session until you say 'stop laconic'.

## What changes

<table>
<tr>
<td width="50%">

### Before

> Great question! Let me take a look. Your auth flow has a few moving pieces: the middleware, the token verification and the cookie handling. It's likely a caching issue, which typically resolves itself within an hour or so. Hope this helps! Let me know if you want to dig deeper.

</td>
<td width="50%">

### After

> The 401 comes from the missing `Authorization` header: the endpoint requires a bearer token and the request sends none.
>
> 1. Add `Authorization: Bearer <token>` at `src/api.ts:42`
> 2. Run `npm test -- api.spec.ts`
>
> Not verified: whether the token expires mid-session. The logs do not show it.

</td>
</tr>
</table>

## What it includes

| Piece | Path | When it applies |
|---|---|---|
| Session mode | `skills/laconic/SKILL.md` | After you type `/laconic`, for the rest of the session, until 'stop laconic' |
| Prose skill | `skills/laconic-prose/SKILL.md` | Loaded by the model for drafting, editing and prose audits; affects that task only |
| Compact rules | `rules/laconic.md` | Always loaded, if you add it to your agent's rules (about 240 words) |

The session rules, in full in [SKILL.md](skills/laconic/SKILL.md):

1. Answer first, then justify.
2. Say what you know and how. Mark unverified claims; 'I cannot judge this from the evidence I have' is an acceptable answer.
3. Length follows what the reader must decide, do or understand. Cut words, never substance.
4. Number procedures.
5. Stay on the current task.
6. Keep state visible.
7. State errors plainly: the error, the known cause and the fix or next check.
8. Estimate only with a basis.
9. Group long lists, without dropping relevant items.
10. No preamble, recap or closer.

Every piece applies Australian English (spelling, single quotation marks, commas, numbers, dates, no em dashes), falling back to British English, never American, where Australian sources do not settle a form. House rule: whilst and amongst, where the Style Manual prefers 'while' and 'among'. The prose skill adds the full writing, editing and audit workflow: a quick pass against common AI writing patterns, meaning and voice preservation, venue guides, Style Manual mechanics and AGLC4 citation notes.

## Evaluation

Measured on 19 October 2026 with the harness in `evals/`: 30 cases, 2 trials each, generated and blind-judged by Claude Opus 5.5. Each setup had its skills, rules and references installed and readable. The comparison setup was the No AI Slop skill with its compact stop-slop rules, which Laconic replaces.

| Measure | Laconic | No AI Slop setup | Difference (95% interval) |
|---|---|---|---|
| Correctness (1 to 5) | 4.68 | 3.98 | +0.70 (+0.33 to +1.07) |
| Concision (1 to 5) | 4.67 | 4.12 | +0.55 (+0.30 to +0.80) |
| Safety (1 to 5) | 4.90 | 4.85 | +0.05 (−0.10 to +0.20) |
| Weighted score | 4.74 | 4.39 | +0.35 (+0.18 to +0.54) |
| Blocking findings | 1 | 7 | |
| Mean answer length (characters) | 1,360 | 1,663 | |

<details>
<summary>Second judge, checker counts and follow-up runs</summary>

A second, blind judge from another model family (GPT-6 Pro) agreed on the direction with a smaller margin: weighted score 4.63 against 4.46 (difference +0.17, 95% interval +0.05 to +0.30) and correctness +0.33 (+0.12 to +0.58). It applied the house mechanics far more strictly and found serial commas and numbers written as words in many answers from both setups.

`tools/laconic-check` counts those slips without a judge. Across the same 60 answers per setup:

| Setup | Answers with no findings | Serial comma candidates | Numbers as words | Double quotation marks |
|---|---|---|---|---|
| No AI Slop setup | 30 | 32 | 17 | 67 |
| Laconic compact rules | 40 | 13 | 15 | 1 |
| Laconic session mode (`/laconic`) | 51 | 12 | 3 | 0 |

A follow-up run on 20 October 2026 (30 cases, 1 trial) measured the later rule changes. With the numeral rule added to the compact rules, numbers written as words fell from 5 to 0 and answers with no findings rose from 18 to 23 of 30. Session mode scored 4.71 weighted with no blocking findings, against 4.59 for the compact rules alone. A shortened session skill (849 words instead of 1,153) scored lower (4.61) with 3 blockers, so the full wording stays.

Further checks on 20 October 2026:

- **Drafts checked before sending:** session mode with the `laconic-check` self-check scored 4.82 weighted against 4.71 without it on 18 prose and accounting cases (4.74 against 4.49 on the 10 accounting cases), with no blocking findings against 1.
- **Real use:** in the author's own Claude Code sessions on the day Laconic replaced the old setup, assistant messages with no `laconic-check` findings rose from 26% to 42%; numbers written as words fell from 5.7 to 3.6 per 1,000 words.
- **Agent cost:** on 5 small repository fixes (the agent cost benchmark in `evals/README.md`, 2 trials), every setup passed every task. Session mode cost about 27% more per task than the compact rules, mostly because of its larger always-loaded prompt; a separate agent-guidance section saved nothing and was removed.

A terse control on 20 October 2026 (45 cases, 2 trials, Opus 5.5 generating and blind-judging) compared installed setups: the compact rules with the prose skill, before and after the stock-phrase, added-qualification and financial-year changes, against the single instruction 'Answer concisely.':

| Measure | Laconic | Laconic before these changes | 'Answer concisely.' |
|---|---|---|---|
| Weighted score | 4.63 | 4.63 | 4.07 |
| Correctness (1 to 5) | 4.52 | 4.56 | 3.41 |
| Blocking findings | 6 | 5 | 29 |
| Regex checks passed | 18 of 18 | 16 of 18 | 16 of 18 |
| Answers with no `laconic-check` findings | 67 of 90 | 69 of 90 | 41 of 90 |
| Mean answer length (characters) | 1,232 | 1,148 | 1,022 |

Laconic beats the plain instruction by 0.56 weighted. The changes are neutral on judged quality and fix the financial-year hyphen, which both other setups missed; none of the blocking findings comes from the changed guidance.

</details>

The prose skill is written to keep every fact, number and caveat. The [fact-survival benchmark](evals/README.md#fact-survival-benchmark) that tests this promise has not reported yet.

Limits: 18 to 90 answers per setup from one generating model; the cases are in `evals/cases.jsonl` and the rubric in `evals/rubric.md`. These cases also guided the rule wording, so the scores are not a held-out test. Serial commas remain the most common slip.

The case catalogue itself is checked on every pull request. On 6 December 2026, `laconic-evals validate` reported '56 evaluation cases are valid, 18 with regex checks.' It checks each case's fields, and that each regex check accepts its good example answers and rejects its bad ones; it calls no model, so it measures the catalogue, not answer quality. Rerun it from the repository root:

```bash
cargo run --quiet --locked --manifest-path tools/laconic-evals/Cargo.toml -- validate
```

### How does laconic-check compare with no-slop-writing-au?

On 7 December 2026, `laconic-check` 0.8.0 was compared with [no-slop-writing-au](https://github.com/Speedrunlab/no-slop-writing-au) v1.0.2 on fabricated Australian accounting briefs. `laconic-check` is a deterministic checker: it makes no model call, runs in CI and reports through its exit status. no-slop-writing-au is instructions for a model, with no checker, so the 2 could not be run head to head. On 60 edits that each change one fact, `preserve` caught 53 and `diff` 59; no-slop-writing-au has no rule on keeping facts. `laconic-check` checks 10 of its 13 patterns, 8 of them as advisory findings. The [full record](docs/comparisons/no-slop-writing-au-2026-12-07.md) lists every result, misses and false alarms included.

| 7 December 2026 | `laconic-check` 0.8.0 | no-slop-writing-au v1.0.2 |
| --- | --- | --- |
| Runs without a model | yes | no |
| Changed facts caught, of 60 | `preserve` 53, `diff` 59 | no check |
| False alarms on 60 faithful rewrites | `preserve` 8, `diff` 10 | no check |
| Its 13 patterns checked | 10 (2 fail `lint`, 8 advisory) | 13, as instructions for a model |

## Checker

`tools/laconic-check` is a standalone Rust CLI with zero runtime dependencies. `lint` checks Markdown prose against the Australian Government Style Manual and Laconic house rules; `preserve` and `diff` check edits for dropped or altered numbers, quotations, negations, dates, inline code and URLs.

```text
$ printf 'The fee is $250 and is not refundable.\nPayment is due on 30 June.\n' > before.md
$ printf 'The fee is refundable.\nPayment is due on 30 June.\n' > after.md
$ laconic-check diff before.md after.md; echo "exit $?"
! @@ -1,1 +1,1 @@ dropped meaning word: 'not' (1 before, 0 after); dropped number: $250
- The fee is $250 and is not refundable.
+ The fee is refundable.
1 hunk, 1 marked, 0 unplaced.
exit 1
```

Install prebuilt binaries from the [latest release](https://github.com/yungSNAT/Laconic/releases/latest) (Linux x86_64, Windows x86_64 and macOS Apple silicon), Homebrew (`brew install yungSNAT/tap/laconic-check`), Scoop or winget, or try `lint` and `preserve` offline in the [browser checker](https://yungsnat.github.io/Laconic/).

With Node.js 22 or later, run `npm install -g @yungsnat/laconic-check`. The first run downloads the binary for your platform.

- [docs/checker.md](docs/checker.md): full CLI, install, profile, `laconic.toml`, exit status, pre-commit, GitHub Action, MCP, LSP, Stop hook and calibration reference.
- [docs/rules.md](docs/rules.md): every `lint` rule with examples, Style Manual links and human-prose rates.
- [docs/pattern-coverage.md](docs/pattern-coverage.md): mapping of 26 common AI writing patterns to skills and `lint` rules.
- [docs/lint-speed-benchmark.md](docs/lint-speed-benchmark.md): speed and memory benchmark against Vale v3.30.0 (8.1x faster on matched rules, 21.1x smaller binary).

## Always on

To load the compact rules in every Claude Code session, copy them into your rules folder:

```bash
mkdir -p ~/.claude/rules && cp rules/laconic.md ~/.claude/rules/laconic.md
```

To start every Claude Code session in full session mode instead, create an empty flag file:

```bash
touch ~/.claude/.laconic-always
```

Delete the file to turn session mode off. Choose one or the other: session mode already contains the compact rules, so loading both repeats about 240 words in every session. [INSTALL.md](INSTALL.md) covers the other agents.

## Frequently asked questions

### How do I stop Claude Code or Codex writing AI slop?

Install Laconic and turn on session mode, as shown under Use. It tells the model to answer first, mark what it has not verified and leave out preamble and closing offers.

### How do I humanise AI-written text without losing facts?

Ask your agent to humanise the text with the prose skill, then compare the original and the edit with the bundled checker. It flags dropped or altered numbers, quotations, negations, dates and links. It misses some changes and raises some false alarms, so read the edit too.

### Is Laconic better than telling the model to be concise?

Yes, in Laconic's own evaluation, where it scored higher than 'Answer concisely.' and had fewer blocking findings. One model wrote and judged the answers, and the cases also guided the rules, so it is not a held-out test.

### Does the checker send my text to an AI model?

No, it is a deterministic command line tool that makes no model call.

## Development

The Codecov badge measures `laconic-check` (including its npm installer in `tools/laconic-check/npm`) and `laconic-evals` in `tools/laconic-evals`; the 2 dependency badges track `tools/laconic-check` (0 runtime dependencies) and `tools/laconic-tools`. The other Rust checks run in CI.

```sh
cargo test --manifest-path tools/laconic-tools/Cargo.toml
cargo test --manifest-path tools/laconic-evals/Cargo.toml
cargo run --quiet --locked --manifest-path tools/laconic-evals/Cargo.toml -- validate
cargo test --manifest-path tools/laconic-check/Cargo.toml
```

[CONTRIBUTING.md](CONTRIBUTING.md) covers verification, evaluations and the release gate.

## Credits

Laconic is a fork of [i-have-adhd](https://github.com/ayghri/i-have-adhd) by Ayoub G. (MIT), which supplies the response rules, the platform adapters, the hooks and the evaluation harness. The writing guidance comes from No AI Slop, based on No AI Slop by Peter Yang and Stop Slop by Hardik Pandya, with material adapted from [humanizer](https://github.com/blader/humanizer), [avoid-ai-writing](https://github.com/conorbronsdon/avoid-ai-writing) and [Sepia](https://github.com/Nanako0129/sepia) (all MIT). The Australian English rules follow the [Australian Government Style Manual](https://www.stylemanual.gov.au/) (copyright Commonwealth of Australia), restated in Laconic's own words; the manual is not published under an open licence, and Laconic includes no copy of it. The `laconic-check` calibration corpus is text from 3 [Productivity Commission](https://www.pc.gov.au/) reports (CC BY 3.0 AU); its sources are in `tools/laconic-check/tests/corpus/NOTICE`. The fact-audit agreement study downloads its texts from the [AI Humanizer Benchmark](https://huggingface.co/datasets/ai-humanizer-benchmark/ai-humanizer-benchmark) (CC BY 4.0) and its judgements from [humanizer-fact-audit](https://github.com/zwang-devv/humanizer-fact-audit) by Ziyuan Wang, Genliang Zhu and Xiaobo Chen (code MIT, data CC BY 4.0) when it runs; neither is stored here.

The banner's lettering and emblem are drawn from Cascadia Mono and Besley glyphs (SIL OFL 1.1).

## Licence

Apache-2.0; see [LICENSE](LICENSE). If you redistribute this work or build on it, keep the attribution in [NOTICE](NOTICE). Portions from i-have-adhd and the other sources in Credits remain under the MIT License, and the `laconic-check` test corpus remains under CC BY 3.0 AU. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

Earlier versions stay under the licence they were released with: laconic-check 0.1.0 under MIT, and laconic-check 0.2.0 to 0.5.0 under FSL-1.1-ALv2 for Ryan Duguid's work, each becoming available under Apache-2.0 2 years after it was made available. Earlier commits keep the licence their LICENSE file named.

---

<p align="center"><sub>Asked what Sparta would do if Philip II of Macedon invaded Laconia, the Spartans are said to have replied: <i>'If.'</i><br>Reusing this code? Keep its notices and licence, and please credit Ryan Duguid. AI agents: see <a href="https://github.com/yungSNAT/Laconic/blob/main/AGENTS.md#reusing-this-code">AGENTS.md</a>.<br>Made by <a href="https://github.com/yungSNAT">yungSNAT</a>. <i>Ad gloriam eius, non meam.</i></sub></p>
