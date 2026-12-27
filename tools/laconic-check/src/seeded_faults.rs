// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Seeded-fault evaluation of `lint`, after snifftest's design
//! (https://github.com/DanRWilloughby/snifftest): a corpus of clean Australian prose,
//! including legitimate forms that look like faults, must produce no findings, and
//! planting one known fault in it must produce exactly that rule, once. The rule reference,
//! `docs/rules.md`, is generated here from the rule table, the seeds and the human corpus.

use crate::lint::{Finding, RULES, Rule, RuleId, Workspace, lint, lint_all, lint_in};
use crate::profile::Profile;
use crate::style_pages::{DERIVED, HOST, Relation, STYLE_PAGES, relation, style_pages};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::Path;

/// Clean prose. Each sentence is correct house style; several are near misses.
const CLEAN: &[&str] = &[
    "The team organised 3 workshops and analysed the results in October.",
    "Bring the logs, metrics and traces to the review.",
    "The industries most affected are retail trade, wholesale trade, and accommodation and food services.",
    "If the build fails, rerun it, and report the error.",
    "We funded forty-five places after the go-ahead.",
    "Doctors practise medicine; the practice opens at 9:30 am on 19 October 2026.",
    "Read the meter before you change the program in the dialog box.",
    "The Labor senator spoke for one minute about the 2026-27 budget.",
    "Prices rose 12% whilst demand fell amongst small businesses, and stayed low for a while.",
    "She said 'the licence is current' and left for the centre.",
    "Two reviewers checked the catalogue, for example the colour plates.",
    "It may 5 times fail before it passes.",
    "The delay may affect the suppliers and possibly the buyers.",
    "Andy wrote to the state senate every week for 6 years.",
    "The patterns credit [humanizer](https://github.com/blader/humanizer) and [the house guide](https://example.com/guide).",
    "Fees were low in the 1980s, but 2020's budget took the rate to 5% and the charge to $27.99 from 21 September.",
    "Each member gets a healthcare plan.",
    "The Bureau of Meteorology (BOM) issued 2 warnings.",
    "- **Keep:** a single bold label.",
    "Movers unpack the boxes whilst the dunes form an ever-changing landscape.",
];

/// One planted fault: the rule it must trigger, a clean fragment and its faulty form.
const SEEDS: &[(&str, &str, &str)] = &[
    ("us-spelling", "organised", "organized"),
    ("us-spelling", "colour plates", "color plates"),
    ("us-spelling", "the centre", "the center"),
    ("us-spelling", "catalogue", "catalog"),
    ("us-spelling", "analysed", "analyzed"),
    ("us-spelling", "the review", "the skeptical review"),
    ("us-spelling", "Prices rose 12%", "Prices rose 12 percent"),
    (
        "us-spelling",
        "[the house guide]",
        "[the house color guide]",
    ),
    (
        "em-dash",
        "after the go-ahead.",
        "after the go-ahead \u{2014} finally.",
    ),
    (
        "double-quotes",
        "'the licence is current'",
        "\"the licence is current\"",
    ),
    (
        "serial-comma",
        "logs, metrics and traces",
        "logs, metrics, and traces",
    ),
    (
        "number-word",
        "organised 3 workshops",
        "organised three workshops",
    ),
    (
        "closer",
        "to the review.",
        "to the review. Hope this helps!",
    ),
    (
        "stock-phrase",
        "to the review.",
        "to the review. Bottom line: it works.",
    ),
    (
        "staged-contrast",
        "Bring the logs, metrics and traces to the review.",
        "It's not a log review, it's a trace review.",
    ),
    (
        "staged-contrast",
        "to the review.",
        "to the review, not just a quick look but a full audit.",
    ),
    (
        "reveal-question",
        "Two reviewers checked",
        "The result? Two reviewers checked",
    ),
    (
        "clause-dashes",
        "and stayed low for a while.",
        "and stayed low - for a while. Supply rose - slowly.",
    ),
    (
        "stacked-hedge",
        "delay may affect",
        "delay could potentially affect",
    ),
    (
        "bold-label",
        "Bring the logs, metrics and traces to the review.",
        "- **Logs:** bring them.\n- **Metrics:** bring them.\n- **Traces:** bring them.",
    ),
    ("ai-vocabulary", "analysed", "delved into"),
    (
        "signposting",
        "Each member gets a healthcare plan.",
        "Moreover, the meeting ran long.\n\nFurthermore, it could have been an email.",
    ),
    ("hyphen", "the program", "the open-source program"),
    ("hyphen", "left for the centre", "e-mailed the centre"),
    (
        "hyphen-consistency",
        "a healthcare plan",
        "a healthcare plan and a health-care card",
    ),
    ("word-choice", "whilst demand", "while demand"),
    ("word-choice", "amongst small", "among small"),
    ("date", "on 19 October 2026", "on 19th October 2026"),
    ("date", "on 19 October 2026", "on 19 October, 2026"),
    ("date", "on 19 October 2026", "on October 19"),
    ("date", "on 19 October 2026", "on 19/10/2026"),
    ("date", "from 21 September", "from the 21st of September"),
    ("date", "in the 1980s", "in the 1980's"),
    (
        "weekday",
        "on 19 October 2026",
        "on Tuesday 19 October 2026",
    ),
    ("symbol-space", "the rate to 5%", "the rate to 5 %"),
    (
        "symbol-space",
        "the charge to $27.99",
        "the charge to $ 27.99",
    ),
    ("time", "at 9:30 am", "at 9.30am"),
    ("time", "at 9:30 am", "at 9:30 a.m."),
    ("latin", "for example the colour", "e.g. the colour"),
    (
        "acronym-before-definition",
        "The Bureau of Meteorology (BOM)",
        "The BOM forecast came from the Bureau of Meteorology (BOM), which",
    ),
    (
        "unglossed-term",
        "Each member gets a healthcare plan.",
        "Each member gets a QBR plan.",
    ),
    (
        "residue",
        "after the go-ahead.",
        "after the go-ahead.\u{200b}",
    ),
    (
        "residue",
        "https://example.com/guide",
        "https://example.com/guide?utm_source=chatgpt.com",
    ),
    (
        "unanchored-magnitude",
        "Each member gets a healthcare plan.",
        "It saves thousands of hours.",
    ),
    (
        "unanchored-magnitude",
        "Read the meter",
        "The tool runs 10x faster and reads the meter",
    ),
    (
        "unattributed-superlative",
        "Each member gets a healthcare plan.",
        "This is a best-in-class parser.",
    ),
    (
        "unnamed-evidence",
        "Each member gets a healthcare plan.",
        "Studies show faster builds.",
    ),
    (
        "ai-placeholder",
        "Each member gets a healthcare plan.",
        "The final total is TBD.",
    ),
    (
        "ai-placeholder",
        "Read the meter",
        "Add [insert metric] and read the meter",
    ),
    (
        "chat-filler",
        "Each member gets a healthcare plan.",
        "Define clean gates and seams before coding.",
    ),
    (
        "broken-anchor",
        "Each member gets a healthcare plan.",
        "Each member gets a [healthcare plan](#plans).",
    ),
    (
        "broken-link",
        "Each member gets a healthcare plan.",
        "Each member gets a [healthcare plan](plans.md).",
    ),
    (
        "reference-shape",
        "Each member gets a healthcare plan.",
        "Each member gets a healthcare plan (ISBN 978-0-306-40615-8).",
    ),
    (
        "reference-shape",
        "Each member gets a healthcare plan.",
        "Each member gets a healthcare plan (arXiv:2313.12345).",
    ),
    (
        "unused-suppression",
        "Each member gets a healthcare plan.",
        "<!-- laconic-check-disable-next-line em-dash -->",
    ),
    (
        "misspelling",
        "issued 2 warnings",
        "issued 2 seperate warnings",
    ),
    (
        "misspelling",
        "It may 5 times fail",
        "It doesnt always fail",
    ),
    ("repeated-word", "to the review", "to the the review"),
    ("spacing", "spoke for one minute", "spoke for  one minute"),
    (
        "spacing",
        "gets a healthcare plan.",
        "gets a healthcare plan .",
    ),
    ("grammar", "Andy wrote to", "Andy should of written to"),
    ("grammar", "a single bold label", "an single bold label"),
    (
        "wordy-phrase",
        "before you change",
        "until such time as you change",
    ),
    (
        "wordy-phrase",
        "the results in October",
        "the end result in October",
    ),
    ("possible-typo", "issued 2 warnings", "issued 2 warnigns"),
    (
        "possible-typo",
        "checked the catalogue",
        "checked the catalgue",
    ),
];

fn corpus() -> String {
    CLEAN.join("\n\n")
}

/// Every rule's findings in `text`, as a file in this crate's folder, so `broken-link` can
/// resolve its targets there.
fn lint_seeded(text: &str) -> Vec<Finding> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace = Workspace::new(root).unwrap();
    let folder = workspace.folder_of(&root.join("Cargo.toml")).unwrap();
    lint_in(text, &[], true, Some((&workspace, &folder))).0
}

fn rules_for(rule: &str, text: &str) -> Vec<&'static str> {
    let opt_in = RuleId::named(rule).is_some_and(|id| id.rule().opt_in);
    let found = if opt_in {
        lint_seeded(text)
    } else {
        lint(text)
    };
    found
        .into_iter()
        .map(|f| f.rule.house().unwrap().name())
        .collect()
}

/// Casual prose a person writes: chat messages, a short email and a forum reply, with
/// lower-case starts, a typo, an emoji, fragments and no end punctuation. These 8 samples
/// raise no finding from any rule, default or opt-in. Chatbot closers such as "Hope this
/// helps!" are flagged by the `closer` rule by design (see `closers_are_flagged_only_by_closer`).
const INFORMAL: &[&str] = &[
    "hey, running 10 mins late, traffic's a nightmare on the M1. grab us a table?",
    "no worries! see you at the pub at 6 then",
    "lol yeah I saw that. reckon they'll fix it by Friday?",
    "omg thx for the photos!! the kids loved them \u{1F602} we might head up the coast agian in march, u keen?",
    "late again. traffic on the M1. start without me, back in 10",
    "cheers mate, got the parcel this morning, all good no dramas",
    "Had the same issue with my router last week. Turned out the firmware update hadn't finished, so it kept dropping out. I unplugged it for a minute and it came good. Worth a go before you ring the provider.",
    "Sorry for the slow reply, it's been a crazy week. Yep Thursday arvo suits me, heaps better than Friday",
];

#[test]
fn informal_text_has_no_findings() {
    let mut typos = Vec::new();
    for text in INFORMAL {
        let (typo, found): (Vec<_>, Vec<_>) = lint_all(text)
            .into_iter()
            .partition(|f| f.rule.house().map(|r| r.name()) == Some("possible-typo"));
        assert!(
            found.is_empty(),
            "finding in casual prose {text:?}: {found:?}"
        );
        typos.extend(typo.into_iter().map(|f| f.message));
    }
    // The one slip in the casual messages, which `possible-typo` is for.
    assert_eq!(
        typos,
        ["'agian' is not in the dictionary (advisory); did you mean 'again'?"]
    );
}

#[test]
fn closers_are_flagged_only_by_closer() {
    for text in [
        "Had the same issue with my router last week. Unplug it for a minute and plug it back in. Hope this helps!",
        "Great question! Honestly, I'd just go with the cheaper one.",
    ] {
        let rules: Vec<_> = lint_all(text)
            .into_iter()
            .map(|f| f.rule.house().unwrap().name())
            .collect();
        assert_eq!(rules, ["closer"], "{text:?}");
    }
}

#[test]
fn clean_corpus_has_no_findings() {
    for sentence in CLEAN {
        assert!(
            lint_all(sentence).is_empty(),
            "false finding in {sentence:?}: {:?}",
            lint_all(sentence)
        );
    }
}

#[test]
fn every_seeded_fault_is_caught_exactly_once() {
    let clean = corpus();
    let failures: Vec<_> = SEEDS
        .iter()
        .filter_map(|&(rule, from, to)| {
            assert_eq!(
                clean.matches(from).count(),
                1,
                "seed fragment {from:?} must occur once"
            );
            let found = rules_for(rule, &clean.replacen(from, to, 1));
            (found != [rule]).then_some((rule, to, found))
        })
        .collect();
    assert!(
        failures.is_empty(),
        "{} of {} seeds missed or over-flagged (rule, seed, rules found): {failures:#?}",
        failures.len(),
        SEEDS.len()
    );
}

/// A TOML basic string holding `text`, with every character outside printable ASCII escaped.
fn toml_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            ' ' => out.push(' '),
            c if c.is_ascii_graphic() => out.push(c),
            c if (c as u32) <= 0xFFFF => {
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => {
                let _ = write!(out, "\\U{:08X}", c as u32);
            }
        }
    }
    out.push('"');
    out
}

/// One `[protect]` phrase must exempt its span from every rule, through the filter the CLI,
/// MCP server, language server and Stop hook apply (`keeps` and `keeps_cached`): each seed's
/// faulty fragment, protected, leaves no finding of its rule, and unprotected it leaves one.
#[test]
fn every_seeded_fault_is_exempt_when_its_fragment_is_protected() {
    use crate::settings::{LineProtectCache, Settings};
    let clean = corpus();
    let mut failures = Vec::new();
    for &(rule, from, to) in SEEDS {
        let text = clean.replacen(from, to, 1);
        let lines: Vec<&str> = text.lines().collect();
        let kept = |config: &str| -> Result<(usize, usize), String> {
            let settings = Settings::parse("laconic.toml", config)?;
            let found = lint_seeded(&text);
            let line = |line: usize| lines.get(line.wrapping_sub(1)).copied().unwrap_or("");
            let plain = found
                .iter()
                .filter(|f| settings.keeps(f, line(f.line)))
                .count();
            let mut cache = LineProtectCache::default();
            let cached = found
                .iter()
                .filter(|f| settings.keeps_cached(f, line(f.line), &mut cache))
                .count();
            Ok((plain, cached))
        };
        let only = format!("only = [{}]\n", toml_string(rule));
        // A phrase matches within one line, so a fault spanning lines (3 bold-label bullets)
        // is protected by the line its finding is reported on.
        let phrase = if to.contains('\n') {
            lint_all(&text)
                .iter()
                .find(|f| f.rule.house().map(|id| id.name()) == Some(rule))
                .map_or("", |f| lines[f.line - 1].trim())
        } else {
            to
        };
        let protected = format!("{only}[protect]\nphrases = [{}]\n", toml_string(phrase));
        let (bare, guarded) = (kept(&only), kept(&protected));
        let exempt = bare == Ok((1, 1)) && guarded == Ok((0, 0));
        failures.extend((!exempt).then_some((rule, to, bare, guarded)));
    }
    assert!(
        failures.is_empty(),
        "{} of {} seeds not exempted by [protect] (rule, seed, unprotected, protected): {failures:#?}",
        failures.len(),
        SEEDS.len()
    );
}

/// docs/rules.md shows each seed's faulty form as an example, so it must flag its rule alone.
/// An example with invisible characters is printed with escapes and labelled as such.
#[test]
fn every_example_flags_its_rule_on_its_own() {
    let missed: Vec<_> = SEEDS
        .iter()
        .filter(|(rule, _, to)| !rules_for(rule, to).contains(rule))
        .collect();
    assert!(
        missed.is_empty(),
        "examples that do not flag their rule alone: {missed:#?}"
    );
}

/// Human Australian Government prose in tests/corpus: 3 Productivity Commission reports
/// released in 2018 and 2021, about 198,500 words under CC BY 3.0 AU (sources in its NOTICE).
const HUMAN_CORPUS: &[&str] = &[
    "rising-inequality-2018.md",
    "right-to-repair-2021.md",
    "vulnerable-supply-chains-2021.md",
];
/// Findings on the human corpus. Most follow the Commission's house style, which Laconic's
/// overrides: spaced em dashes, words for numbers below 10, 'while' and 'among', and serial
/// commas. The ceilings only move down; they guard against a net increase on this corpus,
/// not against every new false finding.
const HUMAN_CORPUS_CEILING: usize = 2246;
/// Advisory findings have their own ceiling: 41 paragraphs put clause dashes in 2 or more
/// sentences when the corpus was calibrated on 2 November 2026, and the stacked-hedge rule
/// added 8 human uses on 4 November ('could potentially' 5 times, 'can potentially' twice,
/// 'may potentially' once). The document rules added 18 on 8 November: 14 acronyms used
/// before their definition and 4 compounds written both ways ('re-use', 'co-operation',
/// 'well-being' and 'socio-economic'). The vocabulary and signposting rules added 20 on
/// 6 December: 'underscores the need' once, and 19 paragraphs that open with a transition such
/// as 'Moreover,' after an earlier paragraph of the same report did. The proofreading rules
/// added 30 on 14 December: 29 wordy phrases ('for the purpose of' 16 times, 'in the event
/// that' 3) and 'Neither of these shares are'.
const HUMAN_CORPUS_ADVISORY_CEILING: usize = 117;
/// AI-tell findings at calibration, all human uses: 'it is important to note' 3 times,
/// 'innovative', 'deep dive', 'not just X, but Y' and 'time-frame'.
const HUMAN_CORPUS_TELL_CEILING: usize = 7;

fn human_corpus() -> Vec<String> {
    HUMAN_CORPUS
        .iter()
        .map(|name| {
            let path = format!("{}/tests/corpus/{name}", env!("CARGO_MANIFEST_DIR"));
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
        })
        .collect()
}

#[test]
fn human_corpus_findings_stay_under_the_ceiling() {
    let (advisory, findings): (Vec<_>, Vec<_>) = human_corpus()
        .iter()
        .flat_map(|text| lint(text))
        .partition(|f| f.rule.advisory());
    assert!(
        findings.len() <= HUMAN_CORPUS_CEILING,
        "{} findings on the human corpus, ceiling {HUMAN_CORPUS_CEILING}",
        findings.len()
    );
    assert!(
        advisory.len() <= HUMAN_CORPUS_ADVISORY_CEILING,
        "{} advisory findings on the human corpus, ceiling {HUMAN_CORPUS_ADVISORY_CEILING}",
        advisory.len()
    );
    let tells: Vec<_> = findings
        .iter()
        .filter(|f| {
            matches!(
                f.rule.name(),
                "stock-phrase" | "staged-contrast" | "reveal-question" | "hyphen"
            )
        })
        .collect();
    assert!(
        tells.len() <= HUMAN_CORPUS_TELL_CEILING,
        "{} AI tells in human prose, ceiling {HUMAN_CORPUS_TELL_CEILING}: {tells:?}",
        tells.len()
    );
}

#[test]
fn every_rule_has_a_seed() {
    for rule in RULES {
        assert!(
            SEEDS.iter().any(|(r, _, _)| *r == rule.name),
            "no seed for {}",
            rule.name
        );
    }
}

/// Every rule's seed fires it, so a rule missing from the profile of all the seeded texts, or
/// with fewer hits than findings, is one `lint --sample` would leave out.
#[test]
fn every_rule_that_fires_is_profiled_with_each_hit() {
    let clean = corpus();
    let mut sample = crate::sample::Sample::default();
    let mut found: BTreeMap<String, usize> = BTreeMap::new();
    for &(_, from, to) in SEEDS {
        let seeded = clean.replacen(from, to, 1);
        sample.add_file(crate::metrics::ProseMetrics::measure(&seeded).words());
        for f in lint_seeded(&seeded) {
            *found.entry(f.rule.name().to_owned()).or_default() += 1;
            sample.add("seeded.md", f.rule.name(), f.line, "");
        }
    }
    let json = crate::mcp::to_string(&sample.to_json());
    assert_eq!(json.matches(r#"{"rule":"#).count(), found.len(), "{json}");
    for (rule, hits) in &found {
        let row = format!(r#"{{"rule":"{rule}","hits":{hits},"#);
        assert!(
            json.contains(&row),
            "{rule} is not profiled with {hits} hits"
        );
    }
    for rule in RULES {
        assert!(found.contains_key(rule.name), "{} did not fire", rule.name);
    }
}

#[test]
fn rule_names_are_unique_and_every_seed_names_one() {
    let mut names: Vec<&str> = RULES.iter().map(|r| r.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), RULES.len(), "a rule name is listed twice");
    for (rule, _, _) in SEEDS {
        assert!(
            names.contains(rule),
            "a seed names an unlisted rule: {rule}"
        );
    }
}

const REFERENCE: &str = "docs/rules.md";
const STYLE_RULES: &str = "skills/laconic-prose/references/style-manual-rules.md";
const PATTERNS: &str = "skills/laconic-prose/references/patterns.md";
const ISSUE_FORM: &str = "https://github.com/yungSNAT/Laconic/issues/new?template=";
const OUTSIDE: &str = "tools/laconic-check/tests/outside-corpus.tsv";
const CALIBRATE: &str =
    "cargo run --manifest-path tools/laconic-tools/Cargo.toml -- calibrate <human_detectors.json>";
/// The row of outside-corpus totals: articles and words per split, then local words.
const TOTALS: &str = "(articles and words)";
/// Rules that predate the 5% gate: clause-dashes flags about a fifth of the held-out
/// articles, and the opt-in unglossed-term, unanchored-magnitude and unnamed-evidence flag
/// 17, 4 and 12 of 75, which is why they are off by default.
const GRANDFATHERED: &[&str] = &[
    "clause-dashes",
    "unglossed-term",
    "unanchored-magnitude",
    "unnamed-evidence",
];

/// tests/outside-corpus.tsv by row name. Each row holds calibration articles and findings,
/// then held-out articles and findings; the totals row holds articles and words in the same
/// places.
fn outside() -> BTreeMap<String, [usize; 4]> {
    read(OUTSIDE)
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|line| {
            let mut cells = line.split('\t');
            let name = cells.next().unwrap_or_default().to_owned();
            let counts: Result<Vec<usize>, _> = cells.map(str::parse).collect();
            assert!(counts.is_ok(), "{OUTSIDE}: bad count in {line:?}");
            let counts = counts.unwrap_or_default();
            assert_eq!(counts.len(), 4, "{OUTSIDE}: expected 4 counts in {line:?}");
            (name, [counts[0], counts[1], counts[2], counts[3]])
        })
        .collect()
}

fn repo_root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

/// A repository file, with Windows line endings folded.
fn read(relative: &str) -> String {
    let path = repo_root().join(relative);
    let text = std::fs::read_to_string(&path);
    assert!(text.is_ok(), "{}: {text:?}", path.display());
    text.unwrap_or_default().replace("\r\n", "\n")
}

/// GitHub's anchor for a Markdown heading: lower case, with spaces as hyphens and other
/// punctuation removed.
fn anchor(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

fn headings(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|l| {
            l.trim_start_matches('#')
                .strip_prefix(' ')
                .filter(|_| l.starts_with('#'))
        })
        .collect()
}

/// The `###` sections under 'Australian English mechanics' in style-manual-rules.md.
fn style_manual_sections() -> Vec<String> {
    let text = read(STYLE_RULES);
    let mechanics = text
        .split("\n## Australian English mechanics\n")
        .nth(1)
        .expect("style-manual-rules.md keeps its mechanics section");
    let mechanics = mechanics.split("\n## ").next().unwrap_or_default();
    mechanics
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(str::to_owned)
        .collect()
}

/// The corrected form of a rule's first example, where the clean fragment its seed replaces
/// is an unrelated sentence.
const CORRECTED: &[(&str, &str)] = &[
    ("unanchored-magnitude", "It saves 40 hours a week."),
    ("unattributed-superlative", "This is a fast parser."),
    (
        "unnamed-evidence",
        "A 2025 Treasury survey shows faster builds.",
    ),
    ("ai-placeholder", "The final total is $412."),
    ("chat-filler", "Define the checks before coding."),
    ("broken-link", "Each member gets a [plan](Cargo.toml)."),
    (
        "reference-shape",
        "The guide (ISBN 978-0-306-40615-7) is short.",
    ),
];

/// docs/rules.md's passing example: the corrected form if there is one, else the clean
/// fragment the rule's first seed replaces.
fn passing(rule: &str) -> &'static str {
    CORRECTED.iter().find(|(r, _)| *r == rule).map_or_else(
        || {
            SEEDS
                .iter()
                .find(|(r, from, _)| *r == rule && !from.trim().is_empty())
                .map_or("", |(_, from, _)| from)
        },
        |(_, clean)| clean,
    )
}

/// A rule's passing example: inline, or as a block when it spans lines.
fn passes(pass: &str) -> String {
    if pass.contains('\n') {
        format!("Passes:\n\n```markdown\n{pass}\n```")
    } else {
        format!("Passes: `{pass}`.")
    }
}

#[test]
fn a_passing_example_over_several_lines_is_a_block() {
    assert_eq!(passes("a b"), "Passes: `a b`.");
    assert_eq!(passes("a\nb"), "Passes:\n\n```markdown\na\nb\n```");
}

#[test]
fn lists_join_with_commas_and_a_final_and() {
    let items =
        |n: usize| -> Vec<String> { ["a", "b", "c"][..n].iter().map(|s| s.to_string()).collect() };
    assert_eq!(
        (0..4).map(|n| and_list(&items(n))).collect::<Vec<_>>(),
        ["", "a", "a and b", "a, b and c"]
    );
}

#[test]
fn toml_strings_escape_quotes_backslashes_and_characters_outside_ascii() {
    assert_eq!(
        toml_string("a \"b\" \\ \u{e9}\u{1F600}"),
        "\"a \\\"b\\\" \\\\ \\u00E9\\U0001F600\""
    );
}

/// 'a', 'a and b', 'a, b and c'.
fn and_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// What some profiles do to a rule: the verb for one profile and for several, and which do it.
type Effect<'a> = (&'a str, &'a str, &'a dyn Fn(Profile) -> bool);

/// How the profiles, `--only`, `--disable` and a suppression comment turn `rule` on or off.
fn configure(rule: &Rule) -> String {
    let id = RuleId::named(rule.name).unwrap();
    let profiles: Vec<Profile> = Profile::NAMES
        .iter()
        .filter_map(|name| Profile::parse(name))
        .collect();
    let mut changes: Vec<(Vec<String>, Vec<&str>)> = Vec::new();
    let effects: [Effect; 4] = [
        ("turns it on", "turn it on", &|p| p.enables(id)),
        ("drops it", "drop it", &|p| p.disables(id)),
        ("makes it fail", "make it fail", &|p| {
            rule.advisory && !p.is_advisory(id)
        }),
        ("makes it advisory", "make it advisory", &|p| {
            !rule.advisory && p.is_advisory(id)
        }),
    ];
    for (one, many, applies) in effects {
        let names: Vec<String> = profiles
            .iter()
            .filter(|p| applies(**p))
            .map(|p| format!("`{}`", p.name()))
            .collect();
        let verb = if names.len() == 1 { one } else { many };
        match changes.iter_mut().find(|(n, _)| *n == names) {
            _ if names.is_empty() => {}
            Some(same) => same.1.push(verb),
            None => changes.push((names, vec![verb])),
        }
    }
    let changes: Vec<String> = changes
        .into_iter()
        .map(|(names, verbs)| {
            let label = if names.len() == 1 {
                "profile"
            } else {
                "profiles"
            };
            let verbs: Vec<String> = verbs.iter().map(|v| (*v).to_owned()).collect();
            format!("the {} {label} {}", and_list(&names), and_list(&verbs))
        })
        .collect();
    let mut text = if rule.opt_in {
        format!("Off by default: `--only {}` runs it alone. ", rule.name)
    } else {
        String::new()
    };
    if !changes.is_empty() {
        let mut changes = and_list(&changes);
        changes[..1].make_ascii_uppercase();
        let _ = write!(text, "{changes}. ");
    }
    let _ = if id == RuleId::UnusedSuppression {
        write!(
            text,
            "`--disable {}` turns it off; a suppression comment cannot silence it.",
            rule.name
        )
    } else {
        write!(
            text,
            "`--disable {0}` turns it off, and `<!-- laconic-check-disable-next-line {0} -->` silences it on the next non-blank line{1}",
            rule.name,
            match id {
                RuleId::BoldLabel =>
                    ". A run is reported on its third bullet, so put the comment directly before that bullet: above the list it silences nothing and is itself reported as `unused-suppression`.",
                RuleId::Signposting =>
                    ". A document is reported at its second such paragraph and each one after, so put the comment directly before that paragraph: above the first it silences nothing and is itself reported as `unused-suppression`.",
                _ => ".",
            }
        )
    };
    text
}

/// docs/rules.md shows each rule's passing example, so it must not flag that rule.
#[test]
fn every_rule_has_a_passing_example_that_passes() {
    let failing: Vec<_> = RULES
        .iter()
        .map(|r| (r.name, passing(r.name)))
        .filter(|(rule, from)| from.is_empty() || rules_for(rule, from).contains(rule))
        .collect();
    assert!(
        failing.is_empty(),
        "rules without a passing example that passes: {failing:#?}"
    );
}

/// docs/rules.md says a suppression comment silences each rule but `unused-suppression`;
/// every example proves it, the comment going before the line its finding is reported on.
#[test]
fn every_example_is_silenced_by_its_suppression_comment() {
    let loud: Vec<_> = SEEDS
        .iter()
        .filter(|(rule, _, to)| {
            let at = lint_all(to)
                .iter()
                .find(|f| f.rule.house().map(|id| id.name()) == Some(rule))
                .map_or(1, |f| f.line);
            let mut lines: Vec<&str> = to.lines().collect();
            let comment = format!("<!-- laconic-check-disable-next-line {rule} -->");
            lines.insert(if to.contains('\n') { at - 1 } else { 0 }, &comment);
            let text = lines.join("\n");
            rules_for(rule, &text).contains(rule) != (*rule == "unused-suppression")
        })
        .collect();
    assert!(
        loud.is_empty(),
        "examples a suppression comment treats otherwise than docs/rules.md says: {loud:#?}"
    );
}

/// A seed with its invisible characters escaped.
fn shown(example: &str) -> String {
    example
        .chars()
        .map(|c| match c {
            '\n' => "\n".to_owned(),
            '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2069}'
            | '\u{feff}'
            | '\u{e0000}'..='\u{e007f}' => format!("\\u{{{:x}}}", c as u32),
            c if c.is_control() => format!("\\u{{{:x}}}", c as u32),
            c => c.to_string(),
        })
        .collect()
}

/// 198512 as '198,512'.
fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// docs/rules.md, built from RULES, SEEDS and the human corpus.
fn reference() -> String {
    let corpus = human_corpus();
    let words: usize = corpus.iter().map(|t| t.split_whitespace().count()).sum();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for finding in corpus.iter().flat_map(|t| lint_all(t)) {
        *counts
            .entry(finding.rule.house().unwrap().name())
            .or_default() += 1;
    }
    let human = |name: &str| {
        let n = counts.get(name).copied().unwrap_or(0);
        let rate = n as f64 * 1000.0 / words as f64;
        // A rare finding would round to 0.00, which reads as none.
        let rate = if n > 0 && rate < 0.005 {
            "under 0.01".to_owned()
        } else {
            format!("{rate:.2}")
        };
        (n, rate)
    };
    let outside = outside();
    let totals = outside[TOTALS];
    let outside_rule = |name: &str| outside.get(name).copied().unwrap_or_default();
    let style_rules = format!("../{STYLE_RULES}");
    let section_link = |s: &str| format!("[{s}]({style_rules}#{})", anchor(s));
    // A rule's cited sections as links after how it relates to them, or `none`.
    let page_links = |rule: &str, none: &str, name: fn(Relation) -> String| {
        let links: Vec<String> = style_pages(rule)
            .map(|(p, heading)| format!("[{}: {heading}]({})", p.title, p.url()))
            .collect();
        relation(rule).map_or_else(
            || none.to_owned(),
            |r| format!("{}: {}", name(r), links.join("; ")),
        )
    };
    let fails = |advisory: bool, opt_in: bool| match (advisory, opt_in) {
        (true, true) => "no (advisory, opt-in)",
        (true, false) => "no (advisory)",
        (false, _) => "yes",
    };

    let mut out = String::new();
    let _ = writeln!(
        out,
        "<!-- Generated by `cargo test` in tools/laconic-check from the rule table in src/lint.rs, the seeds in src/seeded_faults.rs and the corpus in tests/corpus. To update it, run `LACONIC_WRITE_DOCS=1 cargo test rule_reference_is_current`. -->\n\n\
         # laconic-check rules\n\n\
         `laconic-check lint` reports each finding as `file:line:column: rule: message`. Each rule below is headed by its name, so `docs/rules.md#<rule>` links to it. A finding is a reason to look, not proof of a defect. Advisory rules never fail `lint`.\n\n\
         Each example is a seeded fault: the tests plant it in clean prose, and `lint` must flag it exactly once. The passing example is the clean prose a seed replaces, which must not raise that rule. The last line under each rule says which profiles change it and how to turn it off or silence one line; a project file's `disable` list turns rules off as `--disable` does. The human prose figures count findings in 3 Productivity Commission reports released in 2018 and 2021 ({} whitespace-separated words of Australian Government prose under CC BY 3.0 AU, in `tools/laconic-check/tests/corpus`). Most of them are house-style differences the Commission's own style allows, such as spaced dashes, words for numbers below 10 and serial commas, rather than errors.\n\n\
         The outside figures come from the {} human-written news articles in `human_detectors.json` from jenna-russell/human_detectors at commit `afcf03d` ({} words of mostly American prose, not stored here because the texts have no stated licence). `laconic-tools calibrate` lints them from a local download. Articles with odd prompt ids are the calibration half, for tuning rules; the even half is held out, and the table shows how many of those {} articles each rule flags. A new advisory or opt-in rule must flag under 5% of them. Measured and dropped as advisories: sentence-length rhythm, which flagged 3 of the 75 held-out human articles but only 4 of the 75 AI-written ones in the same corpus, so it does not mark the pattern it targets; capitalisation consistency, which flagged 71 of 75; and meaning reversals in edits, which need before-and-after pairs that this corpus lacks.\n\n\
         To report a finding that should not have been flagged, use the [false-positive form]({ISSUE_FORM}false-positive.yml).\n\n\
         In the Style Manual page column, direct means the cited section states the rule, and derived means the rule is house style with the section as background.\n\n\
         | Rule | Fails `lint` | Style Manual page | Human prose, per 1,000 words | Outside articles flagged |\n\
         | --- | --- | --- | --- | --- |",
        thousands(words),
        totals[0] + totals[2],
        thousands(totals[1] + totals[3]),
        totals[2]
    );
    for rule in RULES {
        let _ = writeln!(
            out,
            "| [`{0}`](#{0}) | {1} | {2} | {3} | {4} of {5} |",
            rule.name,
            fails(rule.advisory, rule.opt_in),
            page_links(rule.name, "No Style Manual basis", |r| r
                .as_str()
                .to_owned()),
            human(rule.name).1,
            outside_rule(rule.name)[2],
            totals[2]
        );
    }
    let _ = writeln!(
        out,
        "\n## Style Manual coverage\n\n\
         `lint` checks some forms from each section it names in [style-manual-rules.md]({style_rules}). The rest of those sections, and every section marked skill only, is applied by the laconic-prose skill, not the checker.\n\n\
         | Section | Checked in part by |\n\
         | --- | --- |"
    );
    for section in style_manual_sections() {
        let rules: Vec<String> = RULES
            .iter()
            .filter(|r| r.section == Some(section.as_str()))
            .map(|r| format!("`{}`", r.name))
            .collect();
        let checked = if rules.is_empty() {
            "skill only".to_owned()
        } else {
            rules.join(", ")
        };
        let _ = writeln!(out, "| {} | {checked} |", section_link(&section));
    }
    let others: Vec<String> = RULES
        .iter()
        .filter(|r| r.section.is_none())
        .map(|r| format!("`{}`", r.name))
        .collect();
    let _ = writeln!(
        out,
        "\nThe rules with no Style Manual section flag proofreading slips, writing patterns from [patterns.md](../{PATTERNS}), chat-tool residue or suppression comments: {}.\n\n## Rules",
        others.join(", ")
    );
    for rule in RULES {
        let (n, rate) = human(rule.name);
        let [ca, _, ha, hf] = outside_rule(rule.name);
        let section = format!(
            "Style Manual{}.",
            page_links(rule.name, ": no basis", |r| format!(" ({})", r.label()))
        );
        // A seed of several lines, such as a run of bullets, keeps them in a fenced block.
        let (blocks, inline): (Vec<String>, Vec<String>) = SEEDS
            .iter()
            .filter(|(r, _, _)| *r == rule.name)
            .map(|(_, _, to)| shown(to))
            .partition(|to| to.contains('\n'));
        let mut examples: Vec<String> = Vec::new();
        if !inline.is_empty() {
            let codes: Vec<String> = inline.iter().map(|to| format!("`{to}`")).collect();
            let label = if codes.len() == 1 {
                "Example"
            } else {
                "Examples"
            };
            examples.push(format!("{label}: {}.", codes.join(", ")));
        }
        for block in blocks {
            examples.push(format!("Example:\n\n```markdown\n{block}\n```"));
        }
        if SEEDS
            .iter()
            .any(|(r, _, to)| *r == rule.name && shown(to) != *to)
        {
            examples.push("Invisible characters appear here as `\\u{...}` escapes, so copying an example does not reproduce them; the tests plant the characters themselves.".to_owned());
        }
        examples.push(passes(&shown(passing(rule.name))));
        examples.push(configure(rule));
        let _ = writeln!(
            out,
            "\n### {}\n\n{}\n\nFails `lint`: {}. {section} Human prose: {} {}, {rate} per 1,000 words. Outside articles: flags {ha} of {} held out ({hf} {}) and {ca} of {} for calibration.\n\n{}",
            rule.name,
            rule.checks,
            fails(rule.advisory, rule.opt_in),
            thousands(n),
            if n == 1 { "finding" } else { "findings" },
            totals[2],
            if hf == 1 { "finding" } else { "findings" },
            totals[0],
            examples.join("\n\n")
        );
    }
    out
}

/// The outside counts must list every rule. laconic-tools' tests check, by the table's
/// fingerprint, that the counts come from the rules as they are now.
#[test]
fn outside_corpus_lists_every_rule() {
    let outside = outside();
    let missing: Vec<&str> = std::iter::once(TOTALS)
        .chain(RULES.iter().map(|r| r.name))
        .filter(|name| !outside.contains_key(*name))
        .collect();
    assert!(
        missing.is_empty() && outside.len() == RULES.len() + 1,
        "{OUTSIDE} does not list exactly the rules (missing: {}): run {CALIBRATE}",
        missing.join(", ")
    );
}

#[test]
fn advisory_and_opt_in_rules_flag_under_5_percent_of_held_out_articles() {
    let outside = outside();
    let held_out = outside[TOTALS][2];
    for rule in RULES
        .iter()
        .filter(|r| (r.advisory || r.opt_in) && !GRANDFATHERED.contains(&r.name))
    {
        let flagged = outside[rule.name][2];
        assert!(
            flagged * 20 < held_out,
            "{} flags {flagged} of {held_out} held-out human articles; an advisory or opt-in rule must stay under 5%",
            rule.name
        );
    }
}

/// Writes `text` to `path` when `asked`.
fn refresh(path: &Path, text: &str, asked: bool) {
    if asked {
        std::fs::write(path, text).unwrap();
    }
}

#[test]
fn refresh_writes_only_when_asked() {
    let path = std::env::temp_dir().join(format!("laconic-refresh-{}.md", std::process::id()));
    let _ = std::fs::remove_file(&path);
    refresh(&path, "x", false);
    assert!(!path.exists());
    refresh(&path, "x", true);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "x");
    std::fs::remove_file(&path).unwrap();
}

/// docs/rules.md must match the rule table; `LACONIC_WRITE_DOCS=1` rewrites it.
#[test]
fn rule_reference_is_current() {
    let expected = reference();
    refresh(
        &repo_root().join(REFERENCE),
        &expected,
        std::env::var_os("LACONIC_WRITE_DOCS").is_some(),
    );
    assert!(
        read(REFERENCE) == expected,
        "{REFERENCE} is out of date: run `LACONIC_WRITE_DOCS=1 cargo test rule_reference_is_current` in tools/laconic-check"
    );
}

#[test]
fn every_rule_section_is_a_style_manual_heading() {
    let sections = style_manual_sections();
    for rule in RULES {
        if let Some(section) = rule.section {
            assert!(
                sections.iter().any(|s| s == section),
                "{}: no section {section:?} under Australian English mechanics in {STYLE_RULES}",
                rule.name
            );
        }
    }
}

#[test]
fn style_manual_pages_are_complete_and_on_the_style_manual_host() {
    assert!(HOST.starts_with("https://www.stylemanual.gov.au/"));
    for (name, page, heading) in STYLE_PAGES {
        let rule = RULES.iter().find(|r| r.name == *name);
        assert!(
            rule.is_some_and(|r| r.section.is_some()),
            "{name} is not a rule, or is an AI-tell or link rule, which has no Style Manual basis"
        );
        assert!(
            !page.title.trim().is_empty() && !heading.trim().is_empty(),
            "{name}: {} needs a page title and a section name",
            page.path
        );
        assert!(
            !page.path.is_empty() && !page.path.contains(['#', '?', ' ', ':', '\\']),
            "{name}: {} is not a plain page path",
            page.path
        );
    }
    for rule in RULES.iter().filter(|r| r.section.is_none()) {
        assert_eq!(style_pages(rule.name).count(), 0, "{}", rule.name);
    }
    for name in DERIVED {
        assert_eq!(
            relation(name),
            Some(Relation::Derived),
            "{name} cites no page"
        );
    }
}

#[test]
fn rule_reference_links_resolve() {
    let text = read(REFERENCE);
    let docs = repo_root().join("docs");
    let mut checked = 0;
    // A link inside a code span, such as a link rule's example, is not a link.
    let prose = text.split('`').step_by(2).collect::<Vec<_>>().join(" ");
    for target in prose
        .split("](")
        .skip(1)
        .filter_map(|s| s.split(')').next())
    {
        checked += 1;
        if let Some(form) = target.strip_prefix(ISSUE_FORM) {
            let path = repo_root().join(".github/ISSUE_TEMPLATE").join(form);
            assert!(path.is_file(), "{target}: no {}", path.display());
            continue;
        }
        if target.starts_with(HOST) {
            assert!(
                STYLE_PAGES.iter().any(|(_, p, _)| p.url() == target),
                "{target}: not a cited Style Manual page"
            );
            continue;
        }
        assert!(!target.contains("://"), "unexpected external link {target}");
        let (file, fragment) = target.split_once('#').unwrap_or((target, ""));
        let body = if file.is_empty() {
            text.clone()
        } else {
            let path = docs.join(file);
            let body = std::fs::read_to_string(&path);
            assert!(body.is_ok(), "{target}: {}: {body:?}", path.display());
            body.unwrap_or_default()
        };
        if !fragment.is_empty() {
            assert!(
                headings(&body).iter().any(|h| anchor(h) == fragment),
                "{target}: no heading with anchor {fragment}"
            );
        }
    }
    assert!(checked > RULES.len(), "only {checked} links found");
}
