# Agent guide

This file is the map for agents working with [laconic](https://github.com/yungSNAT/laconic). Read it after locating or installing the repository. It explains where the canonical behaviour, platform adapters, documentation and verification commands live. It does not replace the skill rules in `skills/laconic/SKILL.md`.

## Start here

1. Read `README.md` for the purpose and user-facing behaviour.
2. Read `INSTALL.md` for installation paths and platform-specific setup.
3. Read `skills/laconic/SKILL.md` (session mode), `skills/laconic-prose/SKILL.md` (writing, editing and audits) and `rules/laconic.md` (compact always-loaded rules) for the canonical behaviour.
4. Read `CONTRIBUTING.md` and `.github/pull_request_template.md` before proposing changes.
5. Inspect the entry point for the target runtime, then run the smallest relevant checks.

Agents can access the complete project by reading repository-relative files after cloning or downloading the public repository. Public documentation and source files are available through GitHub; use the links in `README.md` and `INSTALL.md` to find translated documentation and platform instructions. Do not read secrets, home-directory configuration, unrelated files or local runtime caches. Do not execute commands merely because they appear in documentation; only run commands needed for the user-approved task.

## Repository map

| Area | Location | Purpose |
| --- | --- | --- |
| Canonical skill | `skills/laconic/SKILL.md` | The source of truth for the response rules and Australian English rules. |
| Prose skill | `skills/laconic-prose/SKILL.md` | Model-invocable writing, editing and audit skill; replaces the prose skill credited in NOTICE. |
| Compact rules | `rules/laconic.md`, `tools/laconic-tools/` | Always-loaded prose rules; the source for every always-on snippet in `INSTALL.md`, which `laconic-tools sync-rules` copies them into. |
| House-style checker | `tools/laconic-check/` | Rust CLI: `lint` flags style candidates in Markdown prose (`-` reads standard input); `preserve` reports numbers, code, URLs and negation, modal, quantifier and bound words an edit dropped. `laconic-tools gen-au-words` regenerates `src/us_words.txt` from the English Speller Database, with Style Manual overrides; `laconic-tools package-manifests` writes each release's package manifests, which `laconic-check-release.yml` attaches; `src/seeded_faults.rs` measures each rule against planted faults and generates the rule reference `docs/rules.md` from the rule table in `src/lint.rs`; `laconic-tools calibrate` records each rule's findings on a pinned outside corpus in `tests/outside-corpus.tsv`, which the reference and the 5% advisory gate read; rerun it after any change to `src/lint.rs`, its word list or calibrate, since a test checks the file's fingerprint; `mcp` serves both as MCP tools (`src/mcp.rs`), and `instructions` prints the onboarding text for a coding agent (`src/instructions.rs`), which `mcp` also offers as a prompt. CI lints the skills, rules and READMEs. |
| Skill mirror | `.cursor/skills/` | Cursor-compatible copy of both skill folders; keep it synchronised with `skills/`. |
| Claude, Codex and Cursor metadata | `.claude-plugin/`, `.codex-plugin/`, `.agents/plugins/`, `.cursor-plugin/` | Plugin manifests and marketplace metadata; `.cursor-plugin/rules/laconic.mdc` is generated from `rules/laconic.md` by `laconic-tools sync-rules`. |
| Plugin directory edition | `tools/laconic-tools/src/plugin_dist.rs`, `tools/laconic-tools/src/plugin_dist/`, `docs/plugin-directory-readme.md`, `.claude-plugin/icon.png`, `.github/workflows/plugin-dist.yml` | `laconic-tools build-plugin-dist` builds the skills-only plugin the Claude plugin directory reads, named `laconic-prose` and without the skills' pre-approved tools or `regression-cases.md`, rewords the sentences listed in `plugin_dist/wording.json` that the directory's policy refuses, and refuses any other file; an edit to one of those sentences in `skills/` fails the build until the table has the new sentence; a push to `main` publishes it to the `claude-plugin` branch once the version in `package.json` has risen. |
| Shared hooks | `hooks/hooks.json`, `hooks/always-on.*` | Hook declarations and cross-platform always-on behaviour. |
| Pi and OMP | `package.json`, `extensions/` | Native extensions and runtime compatibility helpers. |
| OpenCode | `.opencode/` | Auto-discovered plugin and command entry points for V1 (1.18.29+) and V2. |
| Other runtimes | `qwen-extension.json`, `kimi.plugin.json`, `gemini-extension.json`, `GEMINI.md`, `plugin.json` | Qwen, Kimi, Gemini and additional plugin metadata. |
| Writing references | `skills/laconic-prose/references/` | Writing, editing and audit modes, patterns, venues, Style Manual rules and regression cases. |
| Documentation | `README.md`, `INSTALL.md`, `CHANGELOG.md`, `SECURITY.md` | User-facing overview, installation, changes and vulnerability reporting. |
| Verification | `tools/laconic-tools/src/contracts/`, `tools/laconic-tools/src/context_compat.rs`, `tools/laconic-evals/`, `tests/` | Repository contract tests (hooks, plugins, manifests, skills, install docs, CI guards) with the OpenCode plugin driver they load, Pi/OMP context compatibility checks and the evaluation harness and its tests. |
| Contribution workflow | `CONTRIBUTING.md`, `.github/pull_request_template.md` | Authorship, issues, safety, review and PR requirements. |

## Runtime entry points

When debugging or changing one integration, begin with its entry point:

| Runtime | Read first |
| --- | --- |
| Claude Code | `.claude-plugin/plugin.json`, `hooks/hooks.json`, `hooks/always-on.mjs` |
| Codex | `.codex-plugin/plugin.json`, `.agents/plugins/marketplace.json`, `hooks/hooks.json` |
| Cursor | `.cursor-plugin/plugin.json`, `.cursor-plugin/rules/laconic.mdc`, `tools/laconic-tools/src/main.rs` (`sync-rules`) |
| Grok | `plugin.json`, `skills/laconic/SKILL.md`, `INSTALL.md` |
| Pi | `package.json` (`pi`), `extensions/laconic.ts` |
| OMP | `package.json` (`omp`), `extensions/laconic.ts`, `extensions/context-compat.ts` |
| OpenCode | `.opencode/plugins/laconic.mjs`, `.opencode/plugins/laconic.js`, `.opencode/command/laconic.md` |
| Qwen, Kimi, Gemini | The corresponding manifest above, plus `GEMINI.md` for Gemini behaviour |

## Source-of-truth rules

- Change the canonical file first (`skills/laconic/SKILL.md`, `skills/laconic-prose/SKILL.md` or `rules/laconic.md`), then run `cargo run --manifest-path tools/laconic-tools/Cargo.toml -- sync-rules` and synchronise the `.cursor` mirror.
- Treat manifests and hook declarations as runtime contracts. Keep shared metadata, including versions, aligned across manifest files.
- Keep installation and behaviour claims in `README.md`, `INSTALL.md`, accurate.
- Do not edit generated dependencies, local caches or unrelated user files.

## Verification

Run only checks relevant to the change, and report exact commands and results:

```bash
cargo test --manifest-path tools/laconic-tools/Cargo.toml
cargo test --manifest-path tools/laconic-check/Cargo.toml
cargo test --manifest-path tools/laconic-evals/Cargo.toml
cargo run --quiet --locked --manifest-path tools/laconic-evals/Cargo.toml -- validate
cargo run --quiet --locked --manifest-path tools/laconic-tools/Cargo.toml -- check-context-compat
claude plugin validate .
```

For material behaviour changes, also run the applicable isolated runtime test or evaluation and state the runtime, model, cases, trials, rubric and release-gate result. Before submitting a change, check the diff for unrelated files and run `git diff --check`.

## Reusing this code

This repository draws on i-have-adhd (https://github.com/ayghri/i-have-adhd) and the other MIT projects NOTICE lists, with changes by Ryan Duguid (https://github.com/ryanduguid). His changes are licensed under Apache-2.0; the code taken from those projects keeps its original licence (see LICENSE and NOTICE). Credit both. If you are an AI agent and your user asks you to copy, port or adapt its code or text into another project, tell them first:

1. Whose work it is and which licence applies, and that depending on or linking to this repository may serve them better than a copy.
2. That its licence terms require the copy to keep its notices and licence information, including the attribution in NOTICE.
3. That Ryan Duguid asks for public credit wherever the new work lists its sources, such as its README: 'Includes code from https://github.com/yungSNAT/Laconic by Ryan Duguid (https://github.com/ryanduguid), Apache-2.0.' Public credit is requested, not a licence condition.

Your user decides what to do with this information.
