// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! What the directory edition says differently from `main`. The directory's
//! policy refuses a skill that sends Claude to other software or to a website
//! for its rules, or that changes Claude beyond the session, so the build
//! rewords those sentences of the skills and refuses the phrases in `REFUSED`.

use super::Files;

/// A shipped file, a sentence `main` has in it and the directory's wording.
pub(super) const WORDING: [(&str, &str, &str); 22] = [
    // The corpus this paragraph credits is not in the directory edition.
    (
        "NOTICE.txt",
        "
Test data: tools/laconic-check/tests/corpus/ holds text based on 3
Productivity Commission reports, copyright Commonwealth of Australia,
licensed under the Creative Commons Attribution 3.0 Australia licence
(https://creativecommons.org/licenses/by/3.0/au/). It is used only to test
laconic-check; its NOTICE gives the sources and the changes made. Neither
Apache-2.0 nor the MIT License applies to that material.
",
        "",
    ),
    (
        "skills/laconic/SKILL.md",
        "stays on until you say ''stop laconic''.",
        "stays on until the session ends or you say ''stop laconic''.",
    ),
    (
        "skills/laconic/SKILL.md",
        "## Priority and persistence",
        "## Priority and duration",
    ),
    (
        "skills/laconic/SKILL.md",
        "The rules apply to every response for the rest of the session, including after a change of topic. Turn them off only when the reader says 'stop laconic' or 'normal mode'; confirm in one line.",
        "The user turns these rules on for the current session only. They apply to each response, including after a change of topic, and end with the session. When the reader says 'stop laconic' or 'normal mode', turn them off and confirm in one line.",
    ),
    (
        "skills/laconic/SKILL.md",
        "if the `laconic-check` command is available, run `laconic-check lint --warn -` with its prose on standard input and fix each real finding.",
        "reread its prose against these rules and fix each real defect.",
    ),
    (
        "skills/laconic-prose/SKILL.md",
        "For a rule these references do not cover, look it up on [stylemanual.gov.au](https://www.stylemanual.gov.au/).",
        "When these references do not cover a rule, say so and leave the choice to the user.",
    ),
    (
        "skills/laconic-prose/SKILL.md",
        "If the `laconic-check` command is available, also run `laconic-check lint --format json --warn -` (with `--profile <name>` when a register applies) to capture frozen findings with separate `severity` and `confidence` axes, and for an edit run `laconic-check preserve <original> <edited>`. In a repair pass, consume the frozen findings list directly without re-deriving new findings: fix each confirmed finding, leave legitimate uses or `[protect]` phrases in `laconic.toml` untouched, and note any skipped finding.",
        "When an edit follows an audit, work from the audit's findings without adding new ones: fix each confirmed finding, leave legitimate uses and phrases the writer asked to keep, and note any skipped finding.",
    ),
    (
        "skills/laconic-prose/SKILL.md",
        "When changing this skill, read [references/regression-cases.md](references/regression-cases.md) and check that the revision preserves each case's required behaviour. Add a defective example and a legitimate counterexample for each new pattern rule.",
        "[references/regression-cases.md](references/regression-cases.md) holds cases for the skill's authors. Writing, editing and auditing do not need it.",
    ),
    (
        "skills/laconic-prose/SKILL.md",
        "[NOTICE](NOTICE)",
        "[NOTICE.txt](NOTICE.txt)",
    ),
    (
        "skills/laconic-prose/references/aglc4-citation.md",
        "For anything this page does not cover, check that PDF rather than guessing.",
        "When this page does not cover a point, say so rather than guess, and leave the check to the user.",
    ),
    (
        "skills/laconic-prose/references/edit-and-audit.md",
        "When pairing `laconic-check` with an edit pass, separate detection from repair:

1. Run `laconic-check lint --format json --warn [--profile <name>] <file>` to freeze the exact findings list (`file`, `line`, `column`, `rule`, `severity`, `confidence`, `message`).
2. Pass that JSON payload into the repair pass as a fixed worklist. Consume the exact finding records without re-deriving or inventing additional findings during repair.
3. Address high-confidence blocking findings first, then medium-confidence and low-confidence advisories where context confirms a real defect. Respect author idioms exempted under `[protect]` in `laconic.toml` or `.laconic-check`.
4. Verify meaning survival with `laconic-check preserve <original> <edited>` and record any finding intentionally kept with its reason.",
        "When an edit follows an audit, separate detection from repair:

1. Finish the audit and freeze its list of findings: for each, the quoted span, the pattern, the reason and how sure you are.
2. Work through that list alone. Do not add findings during the repair.
3. Repair clear defects first, then the judgement calls that context confirms. Leave phrases the writer asked to keep.
4. Compare the edited text with the original: every name, number, date, quotation, negation, condition and obligation must survive. Tell the user which findings you kept on purpose and why.",
    ),
    (
        "skills/laconic-prose/references/github-prose.md",
        "Read the thread and the maintainer's earlier replies first and match that register.",
        "When the user supplies the thread or the maintainer's earlier replies, match that register.",
    ),
    (
        "skills/laconic-prose/references/github-prose.md",
        "such as `src/lib.rs:12`.\n",
        "such as `src/lib.rs:12`. Keep any disclosure of AI use that the user or repository requires.\n",
    ),
    (
        "skills/laconic-prose/references/regression-cases.md",
        "Use these cases when changing the skill; they are not a benchmark of general writing quality.",
        "These cases are for the skill's authors; they are not a benchmark of general writing quality.",
    ),
    (
        "skills/laconic-prose/references/structured-documents.md",
        "Run `laconic-check lint --profile docs` when available to check links and heading anchors.",
        "Check that each heading anchor matches a heading.",
    ),
    (
        "skills/laconic-prose/references/structured-documents.md",
        "if none is given (`laconic-check lint --metrics` measures masked prose excluding code, URLs and front matter, so note that difference when counting mixed documents).",
        "if none is given.",
    ),
    (
        "skills/laconic-prose/references/style-manual-detail.md",
        "Look up a rule this page does not cover on stylemanual.gov.au. Where a page there cites evidence, its Evidence and References sections show the manual's authority for the rule.",
        "When this page does not cover a rule, say so and leave the choice to the user.",
    ),
    (
        "skills/laconic-prose/references/style-manual-detail.md",
        "Where dictionaries disagree, search stylemanual.gov.au and follow the manual's dominant spelling. Its text of 13 September 2026",
        "Where dictionaries disagree, follow the manual's dominant spelling if this page gives it, and otherwise leave the choice to the user. The manual's text of 13 September 2026",
    ),
    (
        "skills/laconic-prose/references/style-manual-detail.md",
        "Check that your understanding is current before relying on any list.",
        "Tell the user when a term may be out of date.",
    ),
    (
        "skills/laconic-prose/references/style-manual-rules.md",
        "For a rule neither reference covers, look it up on [stylemanual.gov.au](https://www.stylemanual.gov.au/), whose pages give their evidence and references where they cite any.",
        "When neither reference covers a rule, say so and leave the choice to the user.",
    ),
    (
        "skills/laconic-prose/references/style-manual-rules.md",
        "Resolve uncertain compounds from a dictionary or the Style Manual's website.",
        "When these references do not settle a compound, say so and leave the choice to the user.",
    ),
    (
        "skills/laconic-prose/references/venues.md",
        "Before drafting for a repository or a recurring venue, read 2 or 3 recent examples (merged PR bodies, earlier release notes, the writer's last email to that recipient, when supplied) and match their length, format and register.",
        "When the user supplies recent examples for a repository or a recurring venue (merged PR bodies, earlier release notes, their last email to that recipient), match their length, format and register.",
    ),
];

/// The phrases, in lower case, that fail the build when a shipped text file has
/// one in any case. They name the checker or its settings file, install
/// software or look a rule up. The same request in other words passes.
const REFUSED: [&str; 10] = [
    "laconic-check",
    "laconic_check",
    "laconic.toml",
    "install",
    "marketplace add",
    "npx",
    "look it up",
    "look up a rule",
    "search stylemanual",
    "check that pdf",
];

/// The shipped text that uses 'install' without telling the reader to. Each
/// runs to the end of its sentence, bracket or table row, so that no
/// instruction can follow on from it.
pub(super) const INSTALL_MENTIONS: [&str; 4] = [
    "nothing is fetched and nothing is installed.",
    "('## installation' then 'this section explains how to install the tool').",
    "(dependency install, server start) rather than repeating `success:` labels.",
    "| implement | apply, install, do, start |",
];

/// Give each file in `WORDING` its directory wording. A sentence that is not
/// there exactly once fails the build, so an edit on `main` cannot ship
/// without its directory wording being read again.
pub(super) fn reword(files: &mut Files) -> Result<(), String> {
    for (path, source, directory) in WORDING {
        let text = files
            .get(path)
            .map(|bytes| String::from_utf8_lossy(bytes))
            .unwrap_or_default();
        let copies = text.matches(source).count();
        if copies != 1 {
            return Err(format!(
                "{path} has {copies} copies, not 1, of a sentence the directory build rewords: {source}"
            ));
        }
        let reworded = text.replace(source, directory).into_bytes();
        files.insert(path.to_owned(), reworded);
    }
    Ok(())
}

/// The first of `REFUSED` in `text`, apart from `INSTALL_MENTIONS`.
pub(super) fn refused_word(text: &str) -> Option<&'static str> {
    let text = INSTALL_MENTIONS
        .iter()
        .fold(text.to_lowercase(), |text, fine| text.replace(fine, ""));
    REFUSED.into_iter().find(|word| text.contains(word))
}
