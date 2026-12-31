// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Candidate findings in the original prose of a Markdown file.
//!
//! Code (fenced and inline), URLs, link targets, HTML tags and quoted spans are
//! masked before the rules run, so protected text never produces a finding, except
//! that a double-quoted span in prose is itself a finding. Block quotations are skipped, except
//! the body of a GitHub alert (`> [!NOTE]`), which is the author's prose.

use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::OnceLock;

mod links;
mod project;
mod proof;
pub use proof::{MISSPELLINGS, WORDY_PHRASES};
mod refs;
mod spell;
mod substance;
mod terms;
pub use links::Workspace;
pub use project::{Phrase, ProjectRule};

/// Explicit scope statement emitted in JSON and SARIF output: `laconic-check` detects
/// house-style, prose-pattern and substance defects, never authorship.
pub const SCOPE_NOTE: &str =
    "Checks house style, prose patterns and substance heuristics; never infers authorship.";

/// How deterministic a rule's match is, reported separately from `severity`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confidence {
    High,
    Medium,
    Low,
}

impl Confidence {
    /// Lower-case wire name for JSON and SARIF output.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
        }
    }
}

/// One lint rule. `docs/rules.md` is generated from this table and the seeded-fault tests;
/// every finding's `RuleId` has an entry here.
pub struct Rule {
    /// The name every finding carries; also its anchor in `docs/rules.md`.
    pub name: &'static str,
    /// Advisory findings report a pattern worth a look but never fail `lint`.
    pub advisory: bool,
    /// Opt-in rules stay off in default `lint` until enabled via `--only`, a profile or a
    /// project file.
    pub opt_in: bool,
    /// Match determinism reported separately from severity.
    pub confidence: Confidence,
    /// The heading in `skills/laconic-prose/references/style-manual-rules.md` whose rules
    /// this one checks in part; `None` for writing patterns and chat-tool residue.
    pub section: Option<&'static str>,
    /// What the rule flags.
    pub checks: &'static str,
}

const fn rule(
    name: &'static str,
    confidence: Confidence,
    section: Option<&'static str>,
    checks: &'static str,
) -> Rule {
    Rule {
        name,
        advisory: false,
        opt_in: false,
        confidence,
        section,
        checks,
    }
}

const fn advisory(
    name: &'static str,
    confidence: Confidence,
    section: Option<&'static str>,
    checks: &'static str,
) -> Rule {
    Rule {
        name,
        advisory: true,
        opt_in: false,
        confidence,
        section,
        checks,
    }
}

const fn opt_in(name: &'static str, confidence: Confidence, checks: &'static str) -> Rule {
    Rule {
        name,
        advisory: false,
        opt_in: true,
        confidence,
        section: None,
        checks,
    }
}

const fn opt_in_advisory(
    name: &'static str,
    confidence: Confidence,
    section: Option<&'static str>,
    checks: &'static str,
) -> Rule {
    Rule {
        name,
        advisory: true,
        opt_in: true,
        confidence,
        section,
        checks,
    }
}

const SPELLING: Option<&str> = Some("Spelling");
const QUOTES: Option<&str> = Some("Percentages, quotes and titles");
const DASHES: Option<&str> = Some("Dashes");
const DATES: Option<&str> = Some("Dates and time");

/// Declares `RuleId` and `RULES` from one list, in the same order, so a finding can only
/// name a rule that has a table entry.
macro_rules! rules {
    ($($id:ident = $rule:expr,)*) => {
        /// A rule `lint` reports; `rule()` gives its entry in `RULES`.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum RuleId {
            $($id,)*
        }

        /// Every rule, in the order of the rule reference.
        pub const RULES: &[Rule] = &[$($rule,)*];

        const IDS: &[RuleId] = &[$(RuleId::$id,)*];
    };
}

rules! {
    UsSpelling = rule(
        "us-spelling",
        Confidence::High,
        SPELLING,
        "US spellings that have an Australian form, such as 'color', 'organized' and 'skeptical', and 'percent' in prose.",
    ),
    WordChoice = rule(
        "word-choice",
        Confidence::Medium,
        SPELLING,
        "'while' and 'among' as a conjunction or preposition, where the house rule writes 'whilst' and 'amongst'. Noun uses such as 'a while' pass.",
    ),
    DoubleQuotes = rule(
        "double-quotes",
        Confidence::High,
        QUOTES,
        "A pair of double quotation marks, straight or curly, around a short span of prose (under 120 characters), where single marks are the default.",
    ),
    SymbolSpace = rule(
        "symbol-space",
        Confidence::High,
        QUOTES,
        "A space before a percentage sign or after a dollar sign, with or without a currency code, as in '5 %', '$ 27.99' or 'A$ 5'.",
    ),
    SerialComma = rule(
        "serial-comma",
        Confidence::Medium,
        Some("Punctuation"),
        "A possible comma before the final 'and' or 'or' in a list. Keep it only if it prevents a misreading.",
    ),
    EmDash = rule("em-dash", Confidence::High, DASHES, "Em dashes in original prose."),
    ClauseDashes = advisory(
        "clause-dashes",
        Confidence::Medium,
        DASHES,
        "A paragraph with clause dashes (an em dash, or a spaced en dash, hyphen or double hyphen) in 2 or more sentences, where a pair around one aside counts once.",
    ),
    Hyphen = rule(
        "hyphen",
        Confidence::High,
        Some("Hyphens"),
        "Unnecessary hyphens in open set phrases and closed compounds, such as 'open-source' and 'e-mail'.",
    ),
    HyphenConsistency = advisory(
        "hyphen-consistency",
        Confidence::Medium,
        Some("Hyphens"),
        "A compound written both closed and hyphenated in one document, such as 'healthcare' and 'health-care'. Some such pairs are different words, such as 'resign' and 're-sign'.",
    ),
    NumberWord = rule(
        "number-word",
        Confidence::Medium,
        Some("Numbers"),
        "Numbers from 2 to 20 written as words where the Style Manual uses numerals.",
    ),
    Date = rule(
        "date",
        Confidence::High,
        DATES,
        "Dates not written as day month year: an ordinal ('19th October'), the month first ('October 19'), a comma before the year, an all-numeric date in body text ('28/10/2026') and an apostrophe in a decade ('1980's').",
    ),
    Weekday = rule(
        "weekday",
        Confidence::High,
        DATES,
        "A weekday that does not match its date, such as 'Wednesday 22 October 2026'.",
    ),
    Time = rule(
        "time",
        Confidence::High,
        DATES,
        "Times not written as '9:30 am' or '9 am', such as '9am', '9.30am' and '9:30 a.m.'.",
    ),
    Latin = rule(
        "latin",
        Confidence::High,
        Some("Shortened forms"),
        "The Latin abbreviations 'e.g.' and 'i.e.', with or without full stops, where 'for example' and 'that is' are preferred.",
    ),
    AcronymBeforeDefinition = advisory(
        "acronym-before-definition",
        Confidence::Medium,
        Some("Shortened forms"),
        "An acronym of 2 to 6 capitals used before the parenthesised definition that introduces it later in the document, as in 'The BOM said ... the Bureau of Meteorology (BOM)'.",
    ),
    UnglossedTerm = opt_in_advisory(
        "unglossed-term",
        Confidence::Medium,
        Some("Shortened forms"),
        "An unfamiliar uppercase acronym of 3 to 8 capitals used without an earlier gloss such as 'Full Name (ACR)', 'ACR (Full Name)' or a naming phrase ('is called SLSA', 'known as SLSA', 'SLSA stands for'). The Style Manual's examples (ACT, BHP, DNA), other widely known forms, Roman numerals, words in capitals for emphasis ('NOTE', 'FAILED') and runs of capitals pass. Enabled by --only, a project file or the email, report and essay profiles.",
    ),
    Misspelling = rule(
        "misspelling",
        Confidence::High,
        None,
        "Common misspellings such as 'recieve', 'seperate' and 'witholding', a contraction without its apostrophe ('dont', 'youre') and the pronoun 'I' in lower case ('i think', 'i'm'). The list holds only forms that are never a word, so a name, an acronym or an identifier is not a candidate.",
    ),
    RepeatedWord = rule(
        "repeated-word",
        Confidence::High,
        None,
        "A word written twice in a row ('the the'), across a line wrap too. A doubled name such as Wagga Wagga and the doubles English allows ('had had', 'that that') pass.",
    ),
    Spacing = rule(
        "spacing",
        Confidence::High,
        None,
        "2 or more spaces between words, a space before a comma, full stop, colon, semicolon, question mark or exclamation mark, and no space after a comma. Table rows, list markers, code and aligned values after a colon are layout and pass.",
    ),
    Grammar = advisory(
        "grammar",
        Confidence::Medium,
        None,
        "Grammar slips with one likely fix: 'could of', 'could has been', a subject pronoun with the wrong verb where a clause opens ('he have', 'they was'), 'a' or 'an' against the sound that follows, 'your' or 'their' for 'you're' or 'they're' before 'going to', 'less' before a count noun and 'each of the directors are'. The forms that are right pass: 'could of course', 'what does it do', 'if it were', 'their working papers' and 'your welcome letter'.",
    ),
    PossibleTypo = opt_in_advisory(
        "possible-typo",
        Confidence::Medium,
        None,
        "A lower-case word of 5 or more letters, used once, that is not in SCOWL's Australian English dictionary but becomes exactly one word in it when a dropped letter is restored or 2 swapped letters are put back ('ledgrs', 'amphibius'). Names, US spellings, listed misspellings, compounds and known words with an ending added pass. Enabled by --only or a project file.",
    ),
    WordyPhrase = advisory(
        "wordy-phrase",
        Confidence::Medium,
        None,
        "A wordy phrase with a plain form that says the same ('due to the fact that', 'at this point in time', 'made a decision') or a pair that says a thing twice ('end result', 'revert back', 'ABN number').",
    ),
    Closer = rule(
        "closer",
        Confidence::High,
        None,
        "Chatbot closers such as 'hope this helps', 'let me know if' and 'feel free to'.",
    ),
    StockPhrase = rule(
        "stock-phrase",
        Confidence::Medium,
        None,
        "Stock phrases that rarely carry meaning, such as 'Bottom line:', 'circle back' and 'it's worth noting', and timeless openers such as 'since the dawn of time'.",
    ),
    StackedHedge = advisory(
        "stacked-hedge",
        Confidence::Medium,
        None,
        "Stacked hedges such as 'could potentially' and 'may possibly'.",
    ),
    BoldLabel = advisory(
        "bold-label",
        Confidence::Medium,
        None,
        "3 or more bullets in a row that open with a bold label, such as '**Cause:**'.",
    ),
    AiVocabulary = advisory(
        "ai-vocabulary",
        Confidence::Medium,
        None,
        "Stock vocabulary of machine prose where a plain word would do: 'delve', a figurative 'unpack' ('unpack why fees rose'), 'synergies', a 'holistic approach', 'navigate the complexities', an 'ever-changing landscape', 'this signals', 'underscores the need', 'leverage our', 'lean into our', 'foster a culture' and 'powerfully' before a verb such as 'illustrates'. The literal uses it recognises pass: 'unpack the boxes', 'cost synergies', synergies in a merger, 'leverage our balance sheet with a loan', dunes that form an ever-changing landscape, a process that signals a handler and 'Delve' capitalised after a sentence's first word, as a name.",
    ),
    Signposting = advisory(
        "signposting",
        Confidence::Medium,
        None,
        "2 or more paragraphs in one document that open with a transition: 'Moreover,', 'Furthermore,', 'Additionally,', 'Notably,', 'Importantly,' or 'Let's take a look at'. Headings and list items count as paragraphs. Each paragraph after the first is reported; one alone passes.",
    ),
    StagedContrast = rule(
        "staged-contrast",
        Confidence::Medium,
        None,
        "Staged contrasts: 'it's not X, it's Y', 'not just X but Y' and a sentence that opens 'Not', lists a second negation or an alternative to a noun phrase, and turns with 'but', as in 'Not a hobby, not a job, but a calling'.",
    ),
    RevealQuestion = rule(
        "reveal-question",
        Confidence::Medium,
        None,
        "Verbless reveal questions, such as 'The result? A 40% cut.'",
    ),
    Residue = rule(
        "residue",
        Confidence::High,
        None,
        "Chat-tool residue: 4 known ChatGPT citation and tracking markers (`oaicite`, `contentReference`, `utm_source=chatgpt` and `utm_source=openai`), including inside links, and selected invisible characters that can hide or reorder text: zero-width characters, bidirectional controls and runs of Unicode tag characters (except the England, Scotland and Wales flags).",
    ),
    UnanchoredMagnitude = opt_in_advisory(
        "unanchored-magnitude",
        Confidence::Low,
        None,
        "Vague or dramatic magnitudes ('thousands of hours', '10x faster', '90% reduction') with no nearby citation, denominator, baseline, link or period in the sentence. Enabled by --only, a project file or the report and essay profiles.",
    ),
    UnattributedSuperlative = opt_in_advisory(
        "unattributed-superlative",
        Confidence::Medium,
        None,
        "Unattributed superlatives and comparative performance claims ('best-in-class', 'significantly outperforms') with no baseline or source in the sentence. Enabled by --only, a project file or the report, docs and essay profiles.",
    ),
    UnnamedEvidence = opt_in_advisory(
        "unnamed-evidence",
        Confidence::Medium,
        None,
        "Appeals to unnamed evidence or authority ('studies show', 'experts agree', 'research proves', 'vast datasets') without a named source or citation in the sentence. Enabled by --only, a project file or the report and essay profiles.",
    ),
    AiPlaceholder = opt_in_advisory(
        "ai-placeholder",
        Confidence::High,
        None,
        "AI self-reference residue ('As an AI', 'based on my training data') and leftover placeholders ('[insert ...]', 'TBD', 'TODO') in finished prose. Enabled by --only, a project file or any register profile.",
    ),
    ChatFiller = opt_in_advisory(
        "chat-filler",
        Confidence::Medium,
        None,
        "Architectural riddle filler in chat plans ('gates and seams', 'natural seam', 'verification gate', 'load-bearing', 'moving pieces'). Enabled and tightened by the chat profile, or via --only and project files.",
    ),
    BrokenAnchor = opt_in(
        "broken-anchor",
        Confidence::High,
        "A link to '#fragment' that matches no heading or HTML id in the same file (headings take GitHub's anchors), and a full or collapsed reference link (`[text][label]`, `[text][]`) with no `[label]: target` definition. It needs only the text, so it also runs on standard input and in the MCP server. Enabled by --only, a project file or the docs profile.",
    ),
    BrokenLink = opt_in(
        "broken-link",
        Confidence::High,
        "A relative link, image, reference definition, or HTML href or src target that names no file or folder, or names one only in another letter case, which a case-sensitive host such as GitHub will not find; and a 'file.md#fragment' whose file has no such heading. Targets resolve from the linted file's folder and are checked only inside the folder lint runs in (the workspace folder for the language server, the repository for the Stop hook); URLs with a scheme and root-relative targets are not checked, and nothing goes over the network. Enabled by --only, a project file or the docs profile.",
    ),
    ReferenceShape = opt_in_advisory(
        "reference-shape",
        Confidence::High,
        None,
        "Labelled ISBNs with an invalid length, prefix or checksum (ISBN-10 and ISBN-13), and labelled modern arXiv identifiers with an invalid YYMM prefix, month, pre-0704 epoch, sequence digit count or version. Skips inline code, fenced code and HTML comments; checks offline without fetching. Enabled by --only, a project file or the report, essay and docs profiles.",
    ),
    UnusedSuppression = advisory(
        "unused-suppression",
        Confidence::High,
        None,
        "A suppression comment, `<!-- laconic-check-disable-next-line rule -->` on its own line, that silences nothing: it names no rule or an unknown one, or the next non-blank line has no finding of the rule it names. A suppression silences the named rules (comma or space separated) on that line only.",
    ),
}

impl RuleId {
    pub fn rule(self) -> &'static Rule {
        &RULES[self as usize]
    }

    /// The rule with this name, if there is one.
    pub fn named(name: &str) -> Option<RuleId> {
        IDS.iter().copied().find(|id| id.name() == name)
    }

    /// The name every finding prints; also its anchor in `docs/rules.md`.
    pub fn name(self) -> &'static str {
        self.rule().name
    }
}

impl std::fmt::Display for RuleId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// The rule reference; each rule's name is its anchor there.
pub const RULES_URL: &str = "https://github.com/yungSNAT/Laconic/blob/main/docs/rules.md";

/// The rule a finding names: one of `RULES`, or one from a project file's `[rules]` section.
#[derive(Clone, Debug, PartialEq)]
pub enum RuleRef {
    Builtin(RuleId),
    Project(Rc<ProjectRule>),
}

impl RuleRef {
    /// The name the finding prints.
    pub fn name(&self) -> &str {
        match self {
            RuleRef::Builtin(id) => id.name(),
            RuleRef::Project(rule) => &rule.name,
        }
    }

    /// The house rule, or `None` for a project file's rule.
    pub fn house(&self) -> Option<RuleId> {
        match self {
            RuleRef::Builtin(id) => Some(*id),
            RuleRef::Project(_) => None,
        }
    }

    /// Whether the finding is advice that never fails `lint`; no project rule is.
    pub fn advisory(&self) -> bool {
        matches!(self, RuleRef::Builtin(id) if id.rule().advisory)
    }

    /// The rule's match confidence; project rules are explicit matches (`High`).
    pub fn confidence(&self) -> Confidence {
        match self {
            RuleRef::Builtin(id) => id.rule().confidence,
            RuleRef::Project(_) => Confidence::High,
        }
    }

    /// The rule's entry in the rule reference; a project rule has none.
    pub fn url(&self) -> Option<String> {
        match self {
            RuleRef::Builtin(id) => Some(format!("{RULES_URL}#{}", id.name())),
            RuleRef::Project(_) => None,
        }
    }
}

impl From<RuleId> for RuleRef {
    fn from(id: RuleId) -> Self {
        RuleRef::Builtin(id)
    }
}

impl PartialEq<RuleId> for RuleRef {
    fn eq(&self, id: &RuleId) -> bool {
        *self == RuleRef::Builtin(*id)
    }
}

impl std::fmt::Display for RuleRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

#[derive(Debug, PartialEq)]
pub struct Finding {
    pub line: usize,
    pub column: usize,
    pub rule: RuleRef,
    pub message: String,
    /// The one replacement the rule knows, if any.
    pub fix: Option<Fix>,
}

/// A replacement on a finding's line: `old`, the characters from the 1-based `column`, becomes
/// `new`. `old` is always the line's text there.
#[derive(Debug, PartialEq)]
pub struct Fix {
    pub column: usize,
    pub old: String,
    pub new: String,
}

impl Fix {
    /// The fix replacing `len` characters of `chars` from 0-based `start` with `new`.
    fn of(chars: &[char], start: usize, len: usize, new: String) -> Option<Fix> {
        Some(Fix {
            column: start + 1,
            old: chars.get(start..start + len)?.iter().collect(),
            new,
        })
    }

    /// As `of`, with `new` written in the case of the text it replaces: a capital first letter,
    /// or all capitals.
    fn cased(chars: &[char], start: usize, len: usize, new: &str) -> Option<Fix> {
        let old = chars.get(start..start + len)?;
        let new = if old.len() > 1 && old.iter().all(|c| !c.is_lowercase()) {
            new.to_uppercase()
        } else if old.first().is_some_and(|c| c.is_uppercase()) {
            capitalise(new)
        } else {
            new.to_owned()
        };
        Fix::of(chars, start, len, new)
    }
}

/// `text` in lower case, one character for each of its characters, so columns found in it are
/// columns in `text`. `str::to_lowercase` can write 2 for one ('İ' becomes 'i̇').
fn lower_exact(text: &str) -> String {
    text.chars()
        .map(|c| c.to_lowercase().next().unwrap_or(c))
        .collect()
}

pub const CLOSERS: &[&str] = &[
    "hope this helps",
    "let me know if",
    "feel free to",
    "happy to help",
    "rest assured",
    "great question",
    "don't hesitate",
];

/// Stock phrases from the pattern catalogue that rarely carry meaning: staged
/// openers, emphasis crutches, summary labels and business jargon. Matched as whole
/// words, so 'circle backwards' is not a finding.
pub const STOCK_PHRASES: &[&str] = &[
    "here's the thing",
    "let me be clear",
    "make no mistake",
    "let that sink in",
    "the uncomfortable truth",
    "here's what nobody tells you",
    "the part everyone misses",
    "it's worth noting",
    "it is worth noting",
    "worth flagging",
    "it's important to note",
    "it is important to note",
    "bottom line:",
    "in short:",
    "in today's world",
    "in a world where",
    "earns its keep",
    "deep dive",
    "circle back",
    "double down",
    "game changer",
    "game-changer",
    "paradigm shift",
    "innovative",
    "practical solutions",
    "since the dawn of time",
    "since time immemorial",
    "has fascinated people",
    "have fascinated people",
];

/// Stacked hedges: a modal followed at once by a second qualifier. Advisory, as human
/// writers stack them too; 'can possibly' is left out, as it is usually emphatic ('how can
/// we possibly').
pub const STACKED_HEDGES: &[&str] = &[
    "could potentially",
    "could possibly",
    "could perhaps",
    "could conceivably",
    "could arguably",
    "may potentially",
    "may possibly",
    "may perhaps",
    "may conceivably",
    "may arguably",
    "might potentially",
    "might possibly",
    "might perhaps",
    "might conceivably",
    "might arguably",
    "can potentially",
];

/// Stock vocabulary of machine prose where a plain word would do, each with the words that must
/// follow it (none: any) and the words whose presence in its sentence marks a literal use.
/// Matched as whole words, so 'unpack the boxes', 'cost synergies', 'leverage our balance sheet'
/// and the dunes' 'ever-changing landscape' pass. Advisory, as people use some of them too.
pub const AI_VOCABULARY: &[(&str, &[&str], &[&str])] = &[
    ("delve", &[], &[]),
    ("delves", &[], &[]),
    ("delved", &[], &[]),
    ("delving", &[], &[]),
    ("unpack", UNPACKED, &[]),
    ("unpacks", UNPACKED, &[]),
    ("unpacked", UNPACKED, &[]),
    ("unpacking", UNPACKED, &[]),
    ("synergy", &[], LITERAL_SYNERGY),
    ("synergies", &[], LITERAL_SYNERGY),
    ("holistic", HOLISTIC, &[]),
    ("holistically", &[], &[]),
    ("navigate the", COMPLEXITIES, &[]),
    ("navigates the", COMPLEXITIES, &[]),
    ("navigated the", COMPLEXITIES, &[]),
    ("navigating the", COMPLEXITIES, &[]),
    ("ever-changing landscape", &[], TERRAIN),
    ("ever-evolving landscape", &[], TERRAIN),
    ("ever-shifting landscape", &[], TERRAIN),
    ("ever changing landscape", &[], TERRAIN),
    ("ever evolving landscape", &[], TERRAIN),
    ("this signals", &[], LITERAL_SIGNALS),
    ("underscore the", NEEDS, &[]),
    ("underscores the", NEEDS, &[]),
    ("underscored the", NEEDS, &[]),
    ("underscoring the", NEEDS, &[]),
    ("leverage our", &[], LITERAL_LEVERAGE),
    ("leverages our", &[], LITERAL_LEVERAGE),
    ("leveraged our", &[], LITERAL_LEVERAGE),
    ("leveraging our", &[], LITERAL_LEVERAGE),
    ("lean into", POSSESSIVES, &[]),
    ("leans into", POSSESSIVES, &[]),
    ("leaning into", POSSESSIVES, &[]),
    ("foster a culture", &[], &[]),
    ("fostering a culture", &[], &[]),
    ("powerfully", EMPHASISED, &[]),
];

/// What a figurative 'unpack' takes; a literal one unpacks boxes, bags and archives.
const UNPACKED: &[&str] = &[
    "what",
    "why",
    "how",
    "this.",
    "this,",
    "that.",
    "the implications",
    "the meaning",
    "the idea",
    "the ideas",
    "the concept",
    "the nuances",
];
const LITERAL_SYNERGY: &[&str] = &[
    "cost",
    "revenue",
    "drug",
    "drugs",
    "dose",
    "goodwill",
    "merger",
    "acquisition",
];
const HOLISTIC: &[&str] = &[
    "approach",
    "view",
    "perspective",
    "solution",
    "solutions",
    "strategy",
    "framework",
    "understanding",
    "way",
];
const COMPLEXITIES: &[&str] = &["complexities", "complexity", "intricacies"];
/// Words that make a landscape real.
const TERRAIN: &[&str] = &[
    "dune", "dunes", "sand", "coast", "river", "rivers", "desert", "outback", "glacier", "valley",
    "hills", "erosion", "tide", "tides", "wetland", "wetlands",
];
/// Words that make 'signals' a signal: a trade or a process sends one.
const LITERAL_SIGNALS: &[&str] = &[
    "buy",
    "sell",
    "trade",
    "handler",
    "process",
    "thread",
    "interrupt",
    "kernel",
    "receiver",
    "voltage",
    "sensor",
    "circuit",
];
const NEEDS: &[&str] = &["need", "importance", "urgency"];
/// Words that make 'leverage' borrowing.
const LITERAL_LEVERAGE: &[&str] = &[
    "balance sheet",
    "debt",
    "loan",
    "loans",
    "borrowing",
    "margin",
];
const POSSESSIVES: &[&str] = &["our", "your", "their", "its"];
const EMPHASISED: &[&str] = &[
    "demonstrates",
    "demonstrate",
    "shows",
    "show",
    "illustrates",
    "underscores",
    "highlights",
    "captures",
    "conveys",
    "reflects",
    "reshapes",
    "transforms",
    "reinforces",
    "reminds",
    "signals",
];

/// Words that open a noun phrase, so that 'Not a fee, or a levy' lists alternatives.
const NOUN_OPENERS: &[&str] = &["a", "an", "the", "this", "that", "these", "those"];

/// Transitions that open a paragraph and that the order of paragraphs usually already shows.
pub const SIGNPOSTS: &[&str] = &[
    "moreover,",
    "furthermore,",
    "additionally,",
    "notably,",
    "importantly,",
    "let's take a look at",
];

/// Unnecessary hyphens: set phrases the house writes open and established compounds
/// it writes closed, each with the suffixes that keep it the same word. A whole-word
/// match only, so 'code-based' and 'data-setting' are not 'codebase' and 'dataset'.
pub const HYPHENATED_FORMS: &[(&str, &str, &[&str])] = &[
    ("open-source", "open source", &["", "d"]),
    ("plain-language", "plain language", &[""]),
    ("public-sector", "public sector", &[""]),
    ("best-practice", "best practice", &["", "s"]),
    ("e-mail", "email", &["", "s", "ed", "ing"]),
    ("on-line", "online", &[""]),
    ("web-site", "website", &["", "s"]),
    ("code-base", "codebase", &["", "s"]),
    ("data-set", "dataset", &["", "s"]),
    ("time-frame", "timeframe", &["", "s"]),
    ("road-map", "roadmap", &["", "s"]),
    (
        "co-ordinat",
        "coordinat",
        &["e", "es", "ed", "ing", "ion", "or", "ors"],
    ),
];

/// Openers of a staged contrast ('not just a tool, it's a platform'). 'Not only ...
/// but' is left alone: it is ordinary formal English and common in human prose.
pub const CONTRAST_OPENERS: &[&str] = &[
    "not just ",
    "not simply ",
    "not merely ",
    "isn't just ",
    "aren't just ",
    "wasn't just ",
    "isn't about ",
    "it's not ",
    "it is not ",
    "this isn't ",
    "this is not ",
    "that's not ",
];

/// What follows the turn of a staged contrast, after a comma, semicolon or dash.
pub const CONTRAST_TURNS: &[&str] = &[
    "it's ",
    "it is ",
    "it was ",
    "they're ",
    "they are ",
    "we're ",
    "this is ",
    "that's ",
];

/// Reveal questions answered in the next sentence ('The result? A 40% cut.'). An explicit
/// list: a general 'short question' test flags ordinary questions ('The dog died?').
pub const REVEAL_PHRASES: &[&str] = &[
    "the result",
    "the results",
    "the outcome",
    "the upshot",
    "the catch",
    "the cause",
    "the root cause",
    "the reason",
    "the answer",
    "the fix",
    "the problem",
    "the real problem",
    "the difference",
    "the secret",
    "our secret",
    "the twist",
    "the kicker",
    "the takeaway",
    "the truth",
    "the best part",
    "why",
    "how",
    "honestly",
];

/// Auxiliary verbs that open a question; a reveal's answer never starts with one.
pub const QUESTION_OPENERS: &[&str] = &[
    "do", "does", "did", "is", "are", "was", "were", "can", "could", "will", "would", "should",
    "has", "have", "had", "don't", "doesn't", "didn't", "isn't", "aren't", "wasn't",
];

/// US forms that are not caught by the -ize/-yze rule, with the Australian form.
pub const US_WORDS: &[(&str, &str)] = &[
    ("color", "colour"),
    ("colors", "colours"),
    ("colored", "coloured"),
    ("center", "centre"),
    ("centers", "centres"),
    ("centered", "centred"),
    ("behavior", "behaviour"),
    ("behaviors", "behaviours"),
    ("behavioral", "behavioural"),
    ("favor", "favour"),
    ("favorite", "favourite"),
    ("favorable", "favourable"),
    ("honor", "honour"),
    ("labor", "labour"),
    ("neighbor", "neighbour"),
    ("labeled", "labelled"),
    ("labeling", "labelling"),
    ("canceled", "cancelled"),
    ("canceling", "cancelling"),
    ("traveled", "travelled"),
    ("traveling", "travelling"),
    ("traveler", "traveller"),
    ("modeled", "modelled"),
    ("modeling", "modelling"),
    ("catalog", "catalogue"),
    ("defense", "defence"),
    ("offense", "offence"),
    ("artifact", "artefact"),
    ("artifacts", "artefacts"),
    ("toward", "towards"),
    ("percent", "per cent"),
    ("acknowledgment", "acknowledgement"),
];

/// House overrides of the Style Manual, which prefers while and among.
pub const WORD_CHOICES: &[(&str, &str)] = &[("while", "whilst"), ("among", "amongst")];

/// Words before 'while' that make it a noun: a while, a short while, worth your while.
pub const WHILE_NOUN_BEFORE: &[&str] = &[
    "a", "the", "this", "that", "short", "long", "little", "good", "great", "whole", "my", "your",
    "his", "her", "its", "our", "their",
];

/// Words that open a subordinate clause; a comma closing one is not a list comma.
const SUBORDINATORS: &[&str] = &[
    "if", "when", "because", "although", "though", "while", "after", "before", "since", "unless",
    "once", "whenever",
];

/// Prepositions that open an introductory phrase ('In the original flow, the server...').
const INTRO_PREPOSITIONS: &[&str] = &[
    "in",
    "on",
    "at",
    "for",
    "with",
    "without",
    "from",
    "by",
    "during",
    "under",
    "after",
    "before",
    "within",
    "across",
    "through",
    "outside",
    "inside",
    "despite",
    "given",
    "following",
    "regarding",
    "considering",
];

/// Multi-word prepositional phrases that open an introductory phrase ('Based on the car logbook, ...').
const INTRO_OPENER_PHRASES: &[&str] = &[
    "based on",
    "according to",
    "due to",
    "owing to",
    "subject to",
];

/// Words that open a non-independent wh-clause ('what result it produces', 'who it's for').
const WH_OPENERS: &[&str] = &[
    "what", "who", "whom", "whose", "which", "where", "why", "how",
];

/// Subject pronouns that open an independent clause after 'and' or 'or'.
const SUBJECT_PRONOUNS: &[&str] = &["i", "we", "you", "he", "she", "it", "they", "there"];

/// Auxiliary and linking verbs that mark a finite clause ('the tests are green').
const FINITE_VERBS: &[&str] = &[
    "is", "are", "was", "were", "has", "have", "had", "can", "could", "will", "would", "should",
    "must", "may", "might", "do", "does", "did",
];

/// Unambiguous irregular past-tense verbs that mark a finite clause ('our review found').
const IRREGULAR_PAST_VERBS: &[&str] = &[
    "began",
    "broke",
    "brought",
    "built",
    "bought",
    "came",
    "caught",
    "chose",
    "drew",
    "drove",
    "fell",
    "flew",
    "forgot",
    "forgave",
    "fought",
    "found",
    "froze",
    "gave",
    "got",
    "grew",
    "held",
    "kept",
    "knew",
    "led",
    "lost",
    "made",
    "met",
    "paid",
    "ran",
    "rode",
    "said",
    "sent",
    "shook",
    "sold",
    "sought",
    "spoke",
    "spent",
    "stood",
    "stole",
    "swore",
    "taught",
    "thought",
    "threw",
    "told",
    "took",
    "tore",
    "understood",
    "went",
    "woke",
    "won",
    "wore",
    "wrote",
];

/// Unambiguous third-person singular present verbs ('the FBT rate of 47% applies').
const SINGULAR_PRESENT_VERBS: &[&str] = &[
    "applies",
    "becomes",
    "begins",
    "belongs",
    "complies",
    "confirms",
    "contains",
    "continues",
    "depends",
    "describes",
    "enables",
    "ensures",
    "exceeds",
    "exists",
    "explains",
    "happens",
    "identifies",
    "implies",
    "includes",
    "indicates",
    "notifies",
    "occurs",
    "prevents",
    "provides",
    "qualifies",
    "receives",
    "relates",
    "relies",
    "remains",
    "requires",
    "satisfies",
    "specifies",
    "suggests",
    "varies",
    "verifies",
];

/// Titles that can open a parenthetical appositive between commas (', Mr Tobias Renshaw,').
const PERSON_TITLES: &[&str] = &["mr", "ms", "mrs", "miss", "mx", "dr"];

/// Determiners after which a verb-like word is a noun or adjective ('the signed token',
/// 'a can of soup'), not a verb. An '-ed' word after 'not' is also not a verb ('sales not
/// connected to it').
const DETERMINERS: &[&str] = &[
    "a", "an", "the", "my", "your", "his", "her", "its", "our", "their", "these", "those",
];

/// Relative pronouns; the verbs after one belong to a relative clause in a list item.
const RELATIVE_PRONOUNS: &[&str] = &["that", "which", "who", "whom", "whose"];

/// Words that end an introductory marker whose comma is not a list comma.
const MARKERS_BEFORE_COMMA: &[&str] = &[
    "for example",
    "for instance",
    "that is",
    "however",
    "in short",
];

/// Words that open a parenthetical segment between commas ('a folder, not a repository,').
const PARENTHETICAL_OPENERS: &[&str] = &["which", "not"];

pub const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

/// Stems whose -ize is part of the word, not a US suffix, alone or compounded and inflected:
/// downsizing, outsized, capsize, prized, seizing. US -ise words with these endings, such as
/// emphasize, are in the word lists, which are checked first.
pub const IZE_STEMS: &[&str] = &["size", "seize", "prize", "maize", "baize"];

fn ize_is_part_of_word(word: &str) -> bool {
    let base = match word.strip_suffix("ing") {
        Some(stem) => format!("{stem}e"),
        None => word.strip_suffix(['s', 'd']).unwrap_or(word).to_string(),
    };
    IZE_STEMS.iter().any(|stem| base.ends_with(stem))
}

/// Candidate findings in `text`, less those its suppression comments silence.
pub fn lint(text: &str) -> Vec<Finding> {
    lint_counting(text, &[]).0
}

/// Candidate findings in `text`, including opt-in rules such as `unglossed-term`, less those
/// its suppression comments silence.
pub fn lint_all(text: &str) -> Vec<Finding> {
    lint_counting_with(text, &[], true).0
}

/// `lint`'s findings, with those of a project file's own rules, and how many findings
/// suppression comments silenced.
pub fn lint_counting(text: &str, project: &[Rc<ProjectRule>]) -> (Vec<Finding>, usize) {
    lint_counting_with(text, project, false)
}

/// Masked original prose paragraphs of `text`, using the same Markdown exclusions as `lint`.
pub(crate) fn prose_paragraphs(text: &str) -> Vec<String> {
    let mut paragraphs = Vec::new();
    let _ = scan(text, &[], false, Some(&mut paragraphs), None);
    paragraphs
}

/// `lint`'s findings, with those of a project file's own rules and optional opt-in rules, and
/// how many findings suppression comments silenced.
pub fn lint_counting_with(
    text: &str,
    project: &[Rc<ProjectRule>],
    include_opt_in: bool,
) -> (Vec<Finding>, usize) {
    scan(text, project, include_opt_in, None, None)
}

/// `lint_counting_with` for the text of a file in `folder`, a folder inside `workspace` (see
/// [`Workspace::folder_of`]), so `broken-link` can check its relative targets.
pub fn lint_in(
    text: &str,
    project: &[Rc<ProjectRule>],
    include_opt_in: bool,
    place: Option<(&Workspace, &Path)>,
) -> (Vec<Finding>, usize) {
    scan(text, project, include_opt_in, None, place)
}

/// `scan_body` past a leading byte order mark, which some Windows editors write and which would
/// hide the frontmatter, heading or fence it stands before. Columns still count it, as callers
/// look them up in the text they passed.
fn scan(
    text: &str,
    project: &[Rc<ProjectRule>],
    include_opt_in: bool,
    prose: Option<&mut Vec<String>>,
    place: Option<(&Workspace, &Path)>,
) -> (Vec<Finding>, usize) {
    let Some(body) = text.strip_prefix('\u{feff}') else {
        return scan_body(text, project, include_opt_in, prose, place);
    };
    let (mut findings, suppressed) = scan_body(body, project, include_opt_in, prose, place);
    for finding in findings.iter_mut().filter(|f| f.line == 1) {
        finding.column += 1;
        if let Some(fix) = &mut finding.fix {
            fix.column += 1;
        }
    }
    (findings, suppressed)
}

fn scan_body(
    text: &str,
    project: &[Rc<ProjectRule>],
    include_opt_in: bool,
    mut prose: Option<&mut Vec<String>>,
    place: Option<(&Workspace, &Path)>,
) -> (Vec<Finding>, usize) {
    let mut findings = Vec::new();
    let mut suppressions: Vec<Suppression> = Vec::new();
    let mut paragraph = Paragraph::default();
    let mut document = Document::default();
    let mut code_lines = Vec::new();
    let mut fence: Option<Fence> = None;
    let mut fence_lines = Vec::new();
    // Whether a definition may open the next paragraph. None can interrupt a paragraph, so
    // only a line after a blank line or a block that has ended may hold one.
    let mut fresh = true;
    let mut after_hard_break = false;
    // The end markers of the HTML block of types 1 to 5 still open, each with its opening-line start.
    let mut html_end: Option<&[(&str, usize)]> = None;
    // Whether an HTML block of type 6 or 7 is open; it runs to a blank line.
    let mut html_to_blank = false;
    // Where that block opened: in an alert, and in the list item whose content column is given.
    let mut html_in: (bool, Option<usize>) = (false, None);
    // Whether that block is `<pre>`, whose HTML tags still render.
    let mut html_pre = false;
    // The content column of each open list item, outermost first; each is right of the last.
    let mut items: Vec<usize> = Vec::new();
    // The indent and length of the current run of bold-label bullets.
    let mut labels = (0, 0);
    // Whether the previous line was a block quotation, and whether that quotation is an alert.
    let (mut in_quote, mut alert) = (false, false);
    // A leading YAML frontmatter block is metadata, not prose. Without its closing line, the
    // opening `---` is a thematic break and the file is prose.
    let mut in_frontmatter = (text.starts_with("---\n") || text.starts_with("---\r\n"))
        && text.lines().skip(1).any(|line| line.trim_end() == "---");
    for (index, raw) in text.lines().enumerate() {
        let line_no = index + 1;
        let trimmed = raw.trim_start();
        if in_frontmatter {
            if index > 0 && raw.trim_end() == "---" {
                in_frontmatter = false;
            }
            continue;
        }
        // The body of a GitHub alert, a quotation that opens with a line such as `> [!NOTE]`,
        // is the author's prose: it is read with its `>` as a space, so columns still match.
        let was_alert = alert;
        let quote = trimmed.starts_with('>');
        let opens_alert = quote && !in_quote && is_alert_marker(&trimmed[1..]);
        in_quote = quote;
        alert = opens_alert || (alert && quote);
        if was_alert && !alert {
            after_hard_break = false;
        }
        // `base` is the column its content starts at, after the `>` and one space or tab.
        let dequoted;
        let (raw, trimmed, base) = if alert && !opens_alert {
            dequoted = raw.replacen('>', " ", 1);
            let quote_end = raw.len() - trimmed.len() + 1;
            let gap = usize::from(trimmed[1..].starts_with([' ', '\t']));
            let base = indent_columns(&dequoted[..quote_end]) + gap;
            (dequoted.as_str(), trimmed[1..].trim_start(), base)
        } else {
            (raw, trimmed, 0)
        };
        // A suppression silences the next non-blank line that is not itself a suppression.
        // Four columns beyond the current list item's content start form indented code.
        let indent = raw.len() - trimmed.len();
        let columns = indent_columns(&raw[..indent]);
        // A marker left of the innermost item's content starts a sibling item. A line that
        // does not continue a paragraph sits in the deepest item whose content its indent
        // reaches (CommonMark 5.2), and ends the items it is left of.
        let left_of_item = items.last().is_some_and(|&content| columns < content);
        let depth = items.partition_point(|&content| content <= columns);
        let item = items[..depth].last().copied().unwrap_or(0).max(base);
        // An HTML block of types 1 to 5 runs, blank lines included, to the line that meets its
        // end condition, whether it opened on that line or earlier. One opened inside an alert
        // or a list item ends with it: at the first line outside the alert, or the first line
        // that is not blank and starts left of the item's content. That line opens a new block,
        // in the items its indent reaches, so it may be indented code. A block of type 6 or 7
        // ends with its container too.
        let (in_alert, block_item) = html_in;
        if (html_end.is_some() || html_to_blank)
            && ((in_alert && !alert)
                || block_item.is_some_and(|column| !trimmed.is_empty() && columns < column))
        {
            (html_end, html_to_blank) = (None, false);
            items.truncate(depth);
            paragraph.flush(
                &mut findings,
                &mut document,
                project,
                include_opt_in,
                prose.as_deref_mut(),
            );
            fresh = true;
        }
        if fence.is_some_and(|open| open.ended_by_container(alert, trimmed, columns)) {
            fence = None;
            items.truncate(depth);
            fresh = true;
        }
        if paragraph.lines.is_empty() && !trimmed.is_empty() && fence.is_none() {
            items.truncate(depth);
        }
        let code_line = paragraph.lines.is_empty() && columns >= item + 4;
        let names = if code_line {
            None
        } else {
            suppression_names(trimmed)
        };
        if !trimmed.is_empty() && names.is_none() {
            for waiting in suppressions
                .iter_mut()
                .rev()
                .take_while(|s| s.target.is_none())
            {
                waiting.target = Some(line_no);
            }
        }
        if let Some(open) = fence {
            fence_lines.push(line_no);
            if open.closes(base, columns, trimmed) {
                fence = None;
                fresh = true;
            }
            continue;
        }
        // A marker 4 or more columns past the content of the item it sits in is indented code,
        // or paragraph text after a paragraph line (CommonMark 4.4 and 5.2).
        let marker_width = if is_break_line(trimmed) || columns >= item + 4 {
            None
        } else {
            list_marker_width(trimmed)
        };
        // After paragraph text, only a bullet or an item numbered 1 opens a list, unless it is a
        // sibling in a list already open.
        let digits = &trimmed[..trimmed.bytes().take_while(u8::is_ascii_digit).count()];
        let opens = left_of_item || digits.is_empty() || digits.parse::<u32>() == Ok(1);
        let item_marker = marker_width.filter(|_| fresh || opens);
        // A block opens only up to 3 columns into its container, after paragraph text too, and
        // may open a list item's content on its marker line, which `list_marker_width` ends at
        // the content (5.2).
        let opener = item_marker.map_or(trimmed, |width| &trimmed[width..]);
        let opens_here = columns < item + 4 && opener.starts_with('<');
        let lower = if html_end.is_some() {
            trimmed.to_ascii_lowercase()
        } else if opens_here {
            opener.to_ascii_lowercase()
        } else {
            String::new()
        };
        // A block that opens here ends the items it is left of, and sits in the one it opens or
        // the innermost its indent reaches. In an alert, its later lines may start anywhere
        // after their `>`, so it sits in that item, not at the alert's content, and ends with
        // the alert.
        let block_in = (
            alert,
            item_marker
                .map(|width| columns + width)
                .or(items[..depth].last().copied()),
        );
        // A block of type 6, or of type 7, runs to a blank line. Type 7 is one tag, never an
        // autolink, at the start of a block, which a list item's marker line also is.
        if trimmed.is_empty() {
            // A start condition inside the block opens no block of its own, so whatever its
            // lines opened ends here too.
            if html_to_blank {
                html_end = None;
            }
            html_to_blank = false;
        } else if !html_to_blank
            && html_end.is_none()
            && opens_here
            && html_block_end(&lower).is_none()
        {
            let chars: Vec<char> = opener.chars().collect();
            let one_tag = autolink_end(&chars, 0).is_none()
                && tag_end(&chars, 0, false)
                    .is_some_and(|end| chars[end..].iter().all(|c| c.is_whitespace()));
            html_to_blank =
                opens_html_block(&lower) || ((fresh || item_marker.is_some()) && one_tag);
            if html_to_blank {
                items.truncate(depth);
                html_in = block_in;
            }
        }
        // Whether the line is raw HTML, which holds no Markdown links (`Some`, holding which of
        // its HTML tags render), and whether it ends the block.
        let (raw_html, html_ended) = match html_end
            .map(|ends| (ends, false))
            .or_else(|| html_block_end(&lower).map(|ends| (ends, true)))
        {
            Some((ends, opens)) => {
                if opens {
                    items.truncate(depth);
                    // A block inside one that runs to a blank line ends with the outer one.
                    if !html_to_blank {
                        html_in = block_in;
                    }
                    html_pre = lower.starts_with("<pre");
                }
                let met = ends
                    .iter()
                    .any(|&(end, from)| lower[if opens { from } else { 0 }..].contains(end));
                html_end = (!met).then_some(ends);
                // The tag that opens a type 1 block, the only type searched from byte 0, renders
                // too: `<script src>` loads its file. Its body is text.
                let html = if html_pre {
                    Html::Tags
                } else if opens && ends[0].1 == 0 {
                    Html::OpeningTag
                } else {
                    Html::Text
                };
                (Some(html), met)
            }
            None if html_to_blank => (Some(Html::Tags), false),
            None => (None, false),
        };
        // A fence line inside an HTML block, or the one that closes it, is raw HTML too.
        if raw_html.is_none()
            && let Some((ch, len, pushed)) =
                open_fence(trimmed, columns, item, fresh || left_of_item)
        {
            paragraph.flush(
                &mut findings,
                &mut document,
                project,
                include_opt_in,
                prose.as_deref_mut(),
            );
            after_hard_break = false;
            items.truncate(depth);
            items.extend(pushed);
            if items.is_empty() || indent <= labels.0 {
                labels = (0, 0);
            }
            fence_lines.push(line_no);
            fence = Some(Fence {
                ch,
                len,
                in_alert: alert,
                item: items.last().copied(),
            });
            continue;
        }
        // A definition's label alone on its line may take a next line that is one `<target>`
        // (CommonMark 4.7), unless that line opens an HTML block, which starts at most 3
        // spaces in and interrupts the paragraph (4.6).
        let awaits_target = trimmed
            .strip_prefix('<')
            .and_then(|target| target.strip_suffix('>'))
            .is_some_and(|target| !target.contains(['<', '>']))
            && !(columns < item + 4 && opens_html_block(&lower))
            && paragraph.lines.last().is_some_and(|(_, line)| {
                let line: String = line.iter().collect();
                let line = line.trim();
                // A list item's label line still holds its marker.
                let line = &line[list_marker_width(line).unwrap_or(0)..];
                line.starts_with('[') && line.ends_with("]:")
            });
        if trimmed.is_empty()
            || (is_tag_line(trimmed) && !awaits_target)
            || trimmed.starts_with('>')
        {
            // A line of HTML or a quotation can still hold a link that leads nowhere.
            if include_opt_in && !trimmed.is_empty() && prose.is_none() {
                let chars: Vec<char> = raw.chars().collect();
                match raw_html {
                    None => document.links.collect(&chars, true, |k| (line_no, k + 1)),
                    Some(html) => document
                        .links
                        .collect_attributes(html.rendered(&chars), |k| (line_no, k + 1)),
                }
            }
            // A blank line ends the paragraph; a line of HTML tags holds no prose, and other
            // block quotations and an alert's marker line are not original prose.
            if let Some(names) = names {
                suppressions.push(Suppression {
                    line: line_no,
                    column: raw.len() - trimmed.len() + 1,
                    target: None,
                    rules: names
                        .into_iter()
                        .map(|n| {
                            let known = RuleId::named(n).is_some()
                                || project.iter().any(|rule| rule.name == n);
                            (n, known, false)
                        })
                        .collect(),
                });
            }
            paragraph.flush(
                &mut findings,
                &mut document,
                project,
                include_opt_in,
                prose.as_deref_mut(),
            );
            after_hard_break = false;
            // A quotation's next line may continue it lazily, and an HTML block of types 6
            // and 7 runs to a blank line.
            fresh = html_ended || (html_end.is_none() && (trimmed.is_empty() || code_line));
            continue;
        }
        if let Some(width) = item_marker {
            items.truncate(depth);
            items.push(columns + width);
        }
        let list_item = marker_width.is_some();
        let in_list = !items.is_empty();
        // Headings, table rows, lines that open with an HTML tag (`<b>Title</b>`), thematic
        // breaks, setext underlines and indented code lines are one line each; a list item
        // opens a block that its wrapped lines continue.
        let indented_code = paragraph.lines.is_empty() && indent >= 4 && !in_list;
        let setext_underline = !paragraph.lines.is_empty()
            && raw_html.is_none()
            && !code_line
            && !left_of_item
            && paragraph.in_alert == alert
            && columns >= item
            && columns < item + 4
            && is_setext_underline(trimmed);
        let single_line = trimmed.starts_with('#')
            || is_atx_heading(opener)
            || trimmed.starts_with('|')
            || (trimmed.starts_with('<') && !awaits_target)
            || is_break_line(trimmed)
            || setext_underline
            || indented_code;
        if code_line {
            code_lines.push(line_no);
        }
        if single_line || list_item {
            if setext_underline {
                paragraph.heading = true;
            }
            paragraph.flush(
                &mut findings,
                &mut document,
                project,
                include_opt_in,
                prose.as_deref_mut(),
            );
            after_hard_break = false;
        }
        // Bullets nested under a run leave it open; a sibling without a label ends it.
        if list_item && (labels.1 == 0 || indent <= labels.0) {
            let continues = labels.1 > 0 && indent == labels.0;
            labels = match (opens_bold_label(trimmed), continues) {
                (true, true) => (indent, labels.1 + 1),
                (true, false) => (indent, 1),
                (false, _) => (0, 0),
            };
            if labels.1 == 3 {
                findings.push(Finding {
                    line: line_no,
                    column: indent + 1,
                    rule: RuleId::BoldLabel.into(),
                    message: "3 or more bullets in a row open with a bold label (advisory); use prose or plain bullets unless a template requires the labels".into(),
                    fix: None,
                });
            }
        } else if !list_item && (single_line || !in_list) {
            labels = (0, 0);
        }
        if paragraph.lines.is_empty() {
            // A list item opens a block of its own, so its first line may define. After paragraph
            // text, only a bullet or an item numbered 1 opens a list, unless it is a sibling in a
            // list already open. Indented code defines nothing.
            let in_html = html_end.is_some() || html_to_blank;
            paragraph.can_define = !code_line && (fresh || (list_item && !in_html && opens));
            paragraph.heading = is_atx_heading(opener);
            paragraph.in_alert = alert;
            paragraph.continues_break = after_hard_break;
            after_hard_break = false;
        }
        paragraph.push(raw, line_no);
        paragraph.raw_html = paragraph.raw_html.or(raw_html);
        // A hard line break (two trailing spaces or a backslash) also ends the run, and so, for
        // the opt-in link rules only, does the end of an HTML block.
        let hard_break = raw.ends_with("  ") || raw.trim_end().ends_with('\\');
        if single_line || code_line || (html_ended && include_opt_in) || hard_break {
            paragraph.flush(
                &mut findings,
                &mut document,
                project,
                include_opt_in,
                prose.as_deref_mut(),
            );
            after_hard_break = !single_line && !code_line && raw_html.is_none();
        }
        // A heading, thematic break, setext underline, indented code or a closed HTML block
        // ends here; a table row or paragraph line, hard break included, runs on. Indented
        // code cannot interrupt a paragraph, and a line of `=` with none above is text.
        let block_end = if indented_code || code_line {
            fresh
        } else if is_break_line(trimmed) && trimmed.starts_with('=') {
            !fresh
        } else {
            is_break_line(trimmed) || setext_underline || is_atx_heading(trimmed)
        };
        fresh = html_ended || (html_end.is_none() && block_end);
    }
    paragraph.flush(
        &mut findings,
        &mut document,
        project,
        include_opt_in,
        prose.as_deref_mut(),
    );
    if prose.is_some() {
        return (Vec::new(), 0);
    }
    // Rules that compare paragraphs report once the whole document is read.
    findings.extend(document.findings(include_opt_in));
    if include_opt_in {
        let comments = links::comment_spans(text, &fence_lines);
        findings.retain(|f| {
            f.rule != RuleId::ReferenceShape || !links::in_comment(&comments, (f.line, f.column))
        });
        findings.extend(document.links.findings(text, place, &comments));
    }
    // An indented code line is read as prose, as it may be a paragraph indented by mistake;
    // its code is not for an editor to change, and its links and references are not prose.
    findings.retain(|f| {
        !(code_lines.contains(&f.line)
            && (f.rule == RuleId::BrokenAnchor
                || f.rule == RuleId::BrokenLink
                || f.rule == RuleId::ReferenceShape))
    });
    for finding in &mut findings {
        if code_lines.contains(&finding.line) {
            finding.fix = None;
        }
    }
    let before = findings.len();
    findings.retain(|f| {
        let hit = suppressions
            .iter_mut()
            .filter(|s| s.target == Some(f.line))
            .flat_map(|s| s.rules.iter_mut())
            .find(|(name, known, _)| *known && *name == f.rule.name());
        match hit {
            Some((_, _, used)) => {
                *used = true;
                false
            }
            None => true,
        }
    });
    let suppressed = before - findings.len();
    for s in &suppressions {
        let mut messages: Vec<String> = s
            .rules
            .iter()
            .filter(|(_, _, used)| !used)
            .map(|&(name, known, _)| match (known, s.target) {
                (false, _) => format!("'{name}' is not a rule, so the suppression silences nothing (advisory)"),
                (true, None) => format!("no line follows for the suppression of '{name}' (advisory)"),
                (true, Some(target)) => format!(
                    "no '{name}' finding on line {target} to silence (advisory); remove it from the suppression"
                ),
            })
            .collect();
        if s.rules.is_empty() {
            messages.push("the suppression names no rule (advisory)".into());
        }
        findings.extend(messages.into_iter().map(|message| Finding {
            line: s.line,
            column: s.column,
            rule: RuleId::UnusedSuppression.into(),
            message,
            fix: None,
        }));
    }
    // Report in line order. The sort is stable, so each line keeps the order its findings were
    // added in: line and paragraph rules, then rules that compare paragraphs, then suppressions.
    findings.sort_by_key(|f| f.line);
    (findings, suppressed)
}

/// A suppression comment, `<!-- laconic-check-disable-next-line rule ... -->` on its own line.
struct Suppression<'a> {
    line: usize,
    column: usize,
    /// The next non-blank line that is not itself a suppression; `None` until it is read.
    target: Option<usize>,
    /// Each name, whether it names a rule, and whether it silenced a finding.
    rules: Vec<(&'a str, bool, bool)>,
}

/// The rule names a suppression comment lists, comma or space separated, or `None` when the
/// line is not a suppression comment.
fn suppression_names(trimmed: &str) -> Option<Vec<&str>> {
    let rest = trimmed
        .trim_end()
        .strip_prefix("<!--")?
        .trim_start()
        .strip_prefix("laconic-check-disable-next-line")?;
    // Whitespace or the comment's end follows the keyword, so a comment such as
    // 'disable-next-lineus-spelling' is not a suppression.
    if !(rest == "-->" || rest.starts_with(char::is_whitespace)) {
        return None;
    }
    let names = rest.strip_suffix("-->")?;
    Some(
        names
            .split([',', ' ', '\t'])
            .filter(|n| !n.is_empty())
            .collect(),
    )
}

/// A thematic break or setext underline: 3 or more of one of - * _ =, spaces allowed.
fn is_break_line(trimmed: &str) -> bool {
    let marks: Vec<char> = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    marks.len() >= 3
        && matches!(marks[0], '-' | '*' | '_' | '=')
        && marks.iter().all(|&c| c == marks[0])
}

/// A CommonMark setext heading underline: 1 or more `=` or `-` with no spaces between
/// and optional trailing spaces or tabs.
fn is_setext_underline(trimmed: &str) -> bool {
    let trimmed = trimmed.trim_end_matches([' ', '\t']);
    !trimmed.is_empty()
        && (trimmed.bytes().all(|b| b == b'=') || trimmed.bytes().all(|b| b == b'-'))
}

/// The rest of a quotation's first line after its `>`, when it marks a GitHub alert: `[!NOTE]`,
/// `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]` or `[!CAUTION]`, in any case.
fn is_alert_marker(rest: &str) -> bool {
    let marker = rest.trim();
    [
        "[!NOTE]",
        "[!TIP]",
        "[!IMPORTANT]",
        "[!WARNING]",
        "[!CAUTION]",
    ]
    .iter()
    .any(|kind| marker.eq_ignore_ascii_case(kind))
}

/// An ATX heading: 1 to 6 `#`, then a space, a tab or the end of the line.
fn is_atx_heading(trimmed: &str) -> bool {
    let hashes = trimmed.chars().take_while(|&c| c == '#').count();
    (1..=6).contains(&hashes)
        && trimmed[hashes..]
            .chars()
            .next()
            .is_none_or(|c| c == ' ' || c == '\t')
}

/// The end markers of the HTML block of CommonMark types 1 to 5 that a lower-cased line
/// opens, each with the byte from which the opening line itself is searched for it. Types 6
/// and 7 run to a blank line.
fn html_block_end(lower: &str) -> Option<&'static [(&'static str, usize)]> {
    let raw_text = ["pre", "script", "style", "textarea"].iter().any(|name| {
        lower
            .strip_prefix('<')
            .and_then(|rest| rest.strip_prefix(name))
            .is_some_and(|rest| {
                rest.chars()
                    .next()
                    .is_none_or(|c| c == ' ' || c == '\t' || c == '>')
            })
    });
    if raw_text {
        return Some(&[
            ("</pre>", 0),
            ("</script>", 0),
            ("</style>", 0),
            ("</textarea>", 0),
        ]);
    }
    if lower.starts_with("<![cdata[") {
        return Some(&[("]]>", 9)]);
    }
    if lower.starts_with("<!--") {
        // `<!-->` and `<!--->` close at once; `--!>` needs two dashes after `<!--`.
        return Some(&[("-->", 2), ("--!>", 4)]);
    }
    if lower.starts_with("<?") {
        // `<?>` closes at once.
        return Some(&[("?>", 1)]);
    }
    match lower.strip_prefix("<!") {
        Some(rest) if rest.starts_with(|c: char| c.is_ascii_alphabetic()) => Some(&[(">", 2)]),
        _ => None,
    }
}

/// The tag names that open an HTML block of CommonMark type 6, sorted.
const HTML_BLOCK_NAMES: &[&str] = &[
    "address",
    "article",
    "aside",
    "base",
    "basefont",
    "blockquote",
    "body",
    "caption",
    "center",
    "col",
    "colgroup",
    "dd",
    "details",
    "dialog",
    "dir",
    "div",
    "dl",
    "dt",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "frame",
    "frameset",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "header",
    "hr",
    "html",
    "iframe",
    "legend",
    "li",
    "link",
    "main",
    "menu",
    "menuitem",
    "nav",
    "noframes",
    "ol",
    "optgroup",
    "option",
    "p",
    "param",
    "search",
    "section",
    "summary",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "title",
    "tr",
    "track",
    "ul",
];

/// Whether a lower-cased line opens an HTML block of CommonMark types 1 to 6, which can
/// interrupt a paragraph.
fn opens_html_block(lower: &str) -> bool {
    let name = lower
        .strip_prefix("</")
        .or_else(|| lower.strip_prefix('<'))
        .unwrap_or_default();
    let len = name
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(name.len());
    let after = &name[len..];
    html_block_end(lower).is_some()
        || (HTML_BLOCK_NAMES.binary_search(&&name[..len]).is_ok()
            && (after.is_empty() || after.starts_with([' ', '\t', '>']) || after.starts_with("/>")))
}

/// A line of HTML tags and comments only, such as `<p align="center">` or `</details>`. A tag
/// left open runs on to the next line, so the rest of the line is inside it.
fn is_tag_line(trimmed: &str) -> bool {
    if !trimmed.starts_with('<') {
        return false;
    }
    let chars: Vec<char> = trimmed.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_whitespace() {
            i += 1;
        } else {
            match tag_end(&chars, i, true) {
                Some(end) => i = end,
                None => return false,
            }
        }
    }
    true
}

/// Length in characters of an HTML comment closer (`-->`, or WHATWG `--!>` when `allow_bang`
/// holds) at `at` in `chars`.
fn comment_close_len(chars: &[char], at: usize, allow_bang: bool) -> Option<usize> {
    if starts_with(chars, at, "-->") {
        Some(3)
    } else if allow_bang && starts_with(chars, at, "--!>") {
        Some(4)
    } else {
        None
    }
}

/// The index after the HTML tag, comment or autolink (`<b>`, `</b>`, `<!-- -->`,
/// `<https://...>`) that opens at `i`, following CommonMark's raw HTML syntax (plus WHATWG
/// `--!>` comment closers), or `None` when the `<` there is text, as in 'x<y' or '\<b>'. With
/// `open_at_end`, a tag or comment still open where `chars` ends runs to the end.
fn tag_end(chars: &[char], i: usize, open_at_end: bool) -> Option<usize> {
    let at = |j: usize| chars.get(j).copied();
    // An odd run of backslashes escapes the '<'.
    let backslashes = chars[..i].iter().rev().take_while(|&&c| c == '\\').count();
    if at(i) != Some('<') || backslashes % 2 == 1 {
        return None;
    }
    let open = || open_at_end.then_some(chars.len());
    if starts_with(chars, i, "<!--") {
        return (i + 2..chars.len())
            .find_map(|j| comment_close_len(chars, j, j >= i + 4).map(|len| j + len))
            .or_else(open);
    }
    if let Some(end) = autolink_end(chars, i) {
        return Some(end);
    }
    let closing = at(i + 1) == Some('/');
    let mut j = i + 1 + usize::from(closing);
    if !at(j).is_some_and(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    while at(j).is_some_and(|c| c.is_ascii_alphanumeric() || c == '-') {
        j += 1;
    }
    // Attributes, each after whitespace: a name, then optionally '=' and a value.
    let mut spaced = false;
    loop {
        while at(j).is_some_and(char::is_whitespace) {
            j += 1;
            spaced = true;
        }
        match at(j) {
            None => return open(),
            Some('>') => return Some(j + 1),
            Some('/') if !closing && at(j + 1) == Some('>') => return Some(j + 2),
            Some(c) if closing || !spaced || !(c.is_ascii_alphabetic() || c == '_' || c == ':') => {
                return None;
            }
            Some(_) => {}
        }
        while at(j).is_some_and(|c| c.is_ascii_alphanumeric() || "_.:-".contains(c)) {
            j += 1;
        }
        spaced = false;
        let mut k = j;
        while at(k).is_some_and(char::is_whitespace) {
            k += 1;
        }
        if at(k) != Some('=') {
            continue;
        }
        j = k + 1;
        while at(j).is_some_and(char::is_whitespace) {
            j += 1;
        }
        match at(j) {
            None => return open(),
            Some(quote @ ('"' | '\'')) => match find(chars, j + 1, |c| c == quote) {
                Some(end) => j = end + 1,
                None => return open(),
            },
            Some(_) => {
                let start = j;
                while at(j).is_some_and(|c| !c.is_whitespace() && !"\"'=<>`".contains(c)) {
                    j += 1;
                }
                if j == start {
                    return None;
                }
            }
        }
    }
}

/// The index after a CommonMark autolink opening at `i`: `<scheme:...>`, with a scheme of 2 to
/// 32 characters, or `<user@host>`.
fn autolink_end(chars: &[char], i: usize) -> Option<usize> {
    let end = find(chars, i + 1, |c| {
        c == '<' || c == '>' || c.is_whitespace() || c.is_ascii_control()
    })?;
    if chars[end] != '>' {
        return None;
    }
    let link = &chars[i + 1..end];
    let uri = link.iter().position(|&c| c == ':').is_some_and(|colon| {
        (2..=32).contains(&colon)
            && link[0].is_ascii_alphabetic()
            && link[1..colon]
                .iter()
                .all(|&c| c.is_ascii_alphanumeric() || "+.-".contains(c))
    });
    let email = link.iter().position(|&c| c == '@').is_some_and(|at| {
        let (user, host) = (&link[..at], &link[at + 1..]);
        !user.is_empty()
            && user
                .iter()
                .all(|&c| c.is_ascii_alphanumeric() || ".!#$%&'*+/=?^_`{|}~-".contains(c))
            && host.split(|&c| c == '.').all(|label| {
                (1..=63).contains(&label.len())
                    && label.iter().all(|&c| c.is_ascii_alphanumeric() || c == '-')
                    && label[0] != '-'
                    && label[label.len() - 1] != '-'
            })
    });
    (uri || email).then_some(end + 1)
}

fn indent_columns(whitespace: &str) -> usize {
    whitespace.chars().fold(0, |columns, ch| {
        if ch == '\t' {
            columns + (4 - columns % 4)
        } else {
            columns + 1
        }
    })
}

/// An open CommonMark 4.5 fenced code block, bound to the alert or list item it opened in.
#[derive(Clone, Copy)]
struct Fence {
    ch: u8,
    len: usize,
    in_alert: bool,
    item: Option<usize>,
}

impl Fence {
    /// True when the line leaves the alert or list item holding this fence (CommonMark 4.5, 5.2).
    fn ended_by_container(self, alert: bool, trimmed: &str, columns: usize) -> bool {
        (self.in_alert && !alert)
            || self
                .item
                .is_some_and(|column| !trimmed.is_empty() && columns < column)
    }

    /// True when `trimmed` closes this fence within 3 columns of its container, with at least
    /// `self.len` matching fence bytes and only optional spaces or tabs after them.
    fn closes(self, base: usize, columns: usize, trimmed: &str) -> bool {
        if columns >= self.item.unwrap_or(0).max(base) + 4 {
            return false;
        }
        let run = trimmed.bytes().take_while(|&b| b == self.ch).count();
        run >= self.len
            && trimmed[run..]
                .bytes()
                .all(|b| matches!(b, b' ' | b'\t' | b'\r'))
    }
}

/// Parses an opening code fence at the start of `text`, returning `(fence_byte, run_len)`.
/// Backtick info strings cannot contain backticks (CommonMark 4.5).
fn parse_fence_opener(text: &str) -> Option<(u8, usize)> {
    let ch = *text.as_bytes().first()?;
    if ch != b'`' && ch != b'~' {
        return None;
    }
    let len = text.bytes().take_while(|&b| b == ch).count();
    if len < 3 || (ch == b'`' && text[len..].contains('`')) {
        return None;
    }
    Some((ch, len))
}

/// Marker byte width and whether it is an ordered marker numbered other than 1 (CommonMark 5.2).
fn list_marker_prefix(text: &str) -> Option<(usize, bool)> {
    let bytes = text.as_bytes();
    if matches!(bytes.first(), Some(b'-' | b'*' | b'+')) {
        return Some((1, false));
    }
    let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
    if (1..=9).contains(&digits) && matches!(bytes.get(digits), Some(b'.' | b')')) {
        return Some((digits + 1, text[..digits].parse::<u32>() != Ok(1)));
    }
    None
}

/// Peels one CommonMark 5.2 list marker and its 1..=4 columns of padding at `col`, returning the
/// remaining slice and the new item's content column. Five or more columns start indented code.
fn peel_list_marker(text: &str, col: usize, allow_non_one: bool) -> Option<(&str, usize)> {
    let (marker, non_one) = list_marker_prefix(text)?;
    if non_one && !allow_non_one {
        return None;
    }
    let after = &text[marker..];
    let start_col = col.saturating_add(marker);
    let (mut ws_bytes, mut next_col) = (0, start_col);
    for b in after.bytes() {
        match b {
            b' ' => next_col = next_col.saturating_add(1),
            b'\t' => next_col = next_col.saturating_add(4 - next_col % 4),
            _ => break,
        }
        ws_bytes += 1;
    }
    (1..=4)
        .contains(&(next_col - start_col))
        .then_some((&after[ws_bytes..], next_col))
}

/// Opens a fenced code block directly at `trimmed` or after one or more list markers on the same
/// line, returning `(fence_byte, run_len, pushed_item_columns)`.
fn open_fence(
    trimmed: &str,
    columns: usize,
    item: usize,
    allow_non_one: bool,
) -> Option<(u8, usize, Vec<usize>)> {
    if columns >= item + 4 || (!trimmed.contains("```") && !trimmed.contains("~~~")) {
        return None;
    }
    if let Some((ch, len)) = parse_fence_opener(trimmed) {
        return Some((ch, len, Vec::new()));
    }
    let (mut rest, mut col, mut allow) = (trimmed, columns, allow_non_one);
    let mut pushed = Vec::new();
    while let Some((after, next_col)) = peel_list_marker(rest, col, allow) {
        pushed.push(next_col);
        if let Some((ch, len)) = parse_fence_opener(after) {
            return Some((ch, len, pushed));
        }
        (rest, col, allow) = (after, next_col, true);
    }
    None
}

fn list_marker_width(trimmed: &str) -> Option<usize> {
    let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
    let marker = if ["- ", "* ", "+ "].iter().any(|m| trimmed.starts_with(m)) {
        1
    } else if digits > 0
        && [". ", ") "]
            .iter()
            .any(|m| trimmed[digits..].starts_with(m))
    {
        digits + 1
    } else {
        return None;
    };
    let padding = trimmed[marker..].bytes().take_while(|&b| b == b' ').count();
    Some(marker + if padding > 4 { 1 } else { padding })
}

/// True for a bullet that opens with a bold label: `- **Cause:** ...` or `- **Cause**: ...`.
fn opens_bold_label(trimmed: &str) -> bool {
    ["- ", "* ", "+ "]
        .iter()
        .find_map(|marker| trimmed.strip_prefix(marker))
        .and_then(|item| item.trim_start().strip_prefix("**"))
        .and_then(|bold| bold.split_once("**"))
        .is_some_and(|(label, rest)| {
            !label.trim().is_empty() && (label.ends_with(':') || rest.starts_with(':'))
        })
}

/// Consecutive prose lines joined with single spaces, so a phrase split by a line wrap
/// is still found. `origin` maps each joined character back to its line and column.
#[derive(Default)]
struct Paragraph {
    chars: Vec<char>,
    origin: Vec<(usize, usize)>,
    lines: Vec<(usize, Vec<char>)>,
    /// Whether a link reference definition may open the first line.
    can_define: bool,
    /// Whether this paragraph is an ATX or setext heading.
    heading: bool,
    /// Whether this paragraph opened inside a GitHub alert.
    in_alert: bool,
    /// Whether this run follows a Markdown hard line break inside the same paragraph.
    continues_break: bool,
    /// Whether a line is raw HTML, so the paragraph holds no Markdown links, and if so which of
    /// its HTML tags render.
    raw_html: Option<Html>,
}

/// Which tags of a line of raw HTML render: all, as in `<pre>`; the one that opens a
/// `<script>`, `<style>` or `<textarea>` block, whose body is text; or none.
#[derive(Clone, Copy)]
enum Html {
    Tags,
    OpeningTag,
    Text,
}

impl Html {
    /// The part of `chars`, a line of raw HTML, whose tags render.
    fn rendered(self, chars: &[char]) -> &[char] {
        match self {
            Self::Tags => chars,
            Self::OpeningTag => {
                let end = chars
                    .iter()
                    .position(|&c| c == '<')
                    .and_then(|start| tag_end(chars, start, true));
                &chars[..end.unwrap_or(chars.len())]
            }
            Self::Text => &[],
        }
    }
}

impl Paragraph {
    fn push(&mut self, raw: &str, line: usize) {
        let kept: Vec<char> = raw.trim_end_matches([' ', '\t', '\r']).chars().collect();
        // A continuation line's indent is layout; the first line keeps its columns.
        let indent = if let Some(&(last_line, last_column)) = self.origin.last() {
            self.chars.push(' ');
            self.origin.push((last_line, last_column + 1));
            kept.iter().take_while(|c| c.is_whitespace()).count()
        } else {
            0
        };
        for (k, &c) in kept.iter().enumerate().skip(indent) {
            self.chars.push(c);
            self.origin.push((line, k + 1));
        }
        self.lines.push((line, raw.chars().collect()));
    }

    /// Runs the rules over the joined paragraph, records its words in `document` and clears it.
    fn flush(
        &mut self,
        findings: &mut Vec<Finding>,
        document: &mut Document,
        project: &[Rc<ProjectRule>],
        include_opt_in: bool,
        prose: Option<&mut Vec<String>>,
    ) {
        if self.lines.is_empty() {
            return;
        }
        // The spaces lint joins lines with, read as line breaks for the link syntax.
        let lined: Vec<char> = (0..self.chars.len())
            .map(|k| match self.origin.get(k + 1) {
                Some(next) if self.chars[k] == ' ' && next.0 != self.origin[k].0 => '\n',
                _ => self.chars[k],
            })
            .collect();
        if let Some(out) = prose {
            out.push(mask(&self.chars, &lined, false).0.iter().collect());
            *self = Self::default();
            return;
        }
        let (masked, doubles) = mask(&self.chars, &lined, true);
        if !self.continues_break {
            document.collect_signpost(&self.chars, &masked, |column| self.at(column));
        }
        document.collect(&masked, |column| self.at(column));
        if include_opt_in {
            match self.raw_html {
                None => document
                    .links
                    .collect(&self.chars, self.can_define, |k| self.at(k + 1)),
                Some(html) => document
                    .links
                    .collect_attributes(html.rendered(&self.chars), |k| self.at(k + 1)),
            }
        }
        let mut found = Vec::new();
        // Once a span holds code, an HTML tag or a link, its marks may belong to them, and so
        // may the pairing of every later mark in the paragraph: none of those gets a fix.
        let mut paired = true;
        for (open, close) in doubles {
            let span = &self.chars[open..=close];
            paired &= !span.iter().any(|c| matches!(c, '`' | '<'))
                && !span.windows(2).any(|w| w == [']', '(']);
            found.push(
                self.place(Finding {
                    line: 0,
                    column: open + 1,
                    rule: RuleId::DoubleQuotes.into(),
                    message: "double quotation marks in prose; use single marks".into(),
                    fix: single_marks(span)
                        .filter(|_| paired)
                        .and_then(|new| Fix::of(&self.chars, open, span.len(), new)),
                }),
            );
        }
        for (line, chars) in &self.lines {
            check_residue(chars, *line, &mut found);
        }
        let mut joined = Vec::new();
        check_line(&masked, 0, self.heading, &mut joined);
        proof::check(&masked, &self.chars, &mut joined);
        if include_opt_in {
            substance::check(&masked, &self.chars, &lined, &mut joined);
            refs::check(&self.chars, &mut joined);
        }
        project::check(&masked, project, &mut joined);
        found.extend(joined.into_iter().map(|f| self.place(f)));
        // Report in line order; the sort is stable, so each line keeps its rule order.
        found.sort_by_key(|f| f.line);
        findings.append(&mut found);
        *self = Self::default();
    }

    /// The original line and column of a 1-based column in the joined paragraph.
    fn at(&self, column: usize) -> (usize, usize) {
        let index = column.saturating_sub(1);
        match self.origin.get(index) {
            Some(&at) => at,
            None => {
                let (line, column) = self.origin.last().copied().unwrap_or((0, 0));
                (line, column + index + 1 - self.origin.len())
            }
        }
    }

    /// Moves a finding, and its fix, from joined columns to its original line and column.
    fn place(&self, mut finding: Finding) -> Finding {
        (finding.line, finding.column) = self.at(finding.column);
        finding.fix = finding
            .fix
            .take()
            .and_then(|fix| self.place_fix(finding.line, fix));
        finding
    }

    /// A fix at its column on `line`, or `None` unless every character it replaces lies on
    /// that line, in a row, and reads there as `old`: a fix across a line wrap, or over text
    /// the mask blanked, is dropped.
    fn place_fix(&self, line: usize, fix: Fix) -> Option<Fix> {
        let start = fix.column - 1;
        let len = fix.old.chars().count();
        let origin = self.origin.get(start..start + len)?;
        let column = origin.first()?.1;
        let in_row = origin
            .iter()
            .enumerate()
            .all(|(k, &at)| at == (line, column + k));
        let (_, chars) = self.lines.iter().find(|(l, _)| *l == line)?;
        let here = chars.get(column - 1..column - 1 + len)?;
        (in_row && here.iter().copied().eq(fix.old.chars())).then_some(Fix { column, ..fix })
    }
}

/// A double-quoted span with single marks, straight for straight and curly for curly; `None`
/// when it holds a single quotation mark other than an apostrophe inside a word, as the swap
/// would leave that quotation's marks the same as the outer ones.
fn single_marks(span: &[char]) -> Option<String> {
    let inner = &span[1..span.len() - 1];
    let in_word = |k: usize| {
        k > 0
            && inner[k - 1].is_alphanumeric()
            && inner.get(k + 1).is_some_and(|c| c.is_alphanumeric())
    };
    let nested = inner
        .iter()
        .enumerate()
        .any(|(k, c)| matches!(c, '\'' | '\u{2018}' | '\u{2019}') && !in_word(k));
    let (open, close) = if span[0] == '"' {
        ('\'', '\'')
    } else {
        ('\u{2018}', '\u{2019}')
    };
    (!nested).then(|| {
        std::iter::once(open)
            .chain(inner.iter().copied())
            .chain(std::iter::once(close))
            .collect()
    })
}

/// The words and acronyms of a whole document, for the rules that compare one paragraph with
/// another. Masked text only, so code, links and quotations take no part.
#[derive(Default)]
struct Document {
    /// Each lower-case word's first line and column; a hyphenated word stays whole.
    words: HashMap<String, (usize, usize)>,
    /// Each acronym's first definition in parentheses, as in 'Bureau of Meteorology (BOM)'.
    defined: HashMap<String, (usize, usize)>,
    /// Each acronym's first use outside a definition.
    used: HashMap<String, (usize, usize)>,
    /// Each 3-to-8-capital acronym's first gloss, either 'Full Name (ACR)' or 'ACR (Full Name)'.
    glossed: HashMap<String, (usize, usize)>,
    /// Each unfamiliar 3-to-8-capital acronym's first unglossed use outside all-caps runs.
    term_used: HashMap<String, (usize, usize)>,
    /// Link targets and reference links, for `broken-anchor` and `broken-link`.
    links: links::Links,
    /// Where each paragraph that opens with a transition in SIGNPOSTS opens, and its opener.
    signposts: Vec<((usize, usize), String)>,
    /// Each lower-case word's uses, and where it was first written in lower case with no
    /// letter, digit, underscore or apostrophe joined to it, for `possible-typo`.
    spelled: HashMap<String, (usize, Option<(usize, usize)>)>,
}

impl Document {
    /// Records one masked paragraph; `at` maps a 1-based column to its line and column.
    fn collect(&mut self, masked: &[char], at: impl Fn(usize) -> (usize, usize)) {
        let mut k = 0;
        // The end of the whitespace-delimited token holding the current word, and whether that
        // token is an address. Each token is tested once, however many words it holds.
        let (mut token_end, mut address) = (0, false);
        while k < masked.len() {
            if !masked[k].is_alphabetic() {
                k += 1;
                continue;
            }
            // Letters, with single hyphens between letters kept inside the word.
            let start = k;
            while k < masked.len()
                && (masked[k].is_alphabetic()
                    || (masked[k] == '-' && masked.get(k + 1).is_some_and(|c| c.is_alphabetic())))
            {
                k += 1;
            }
            // A bare domain or path, such as 'planetark.org/cartridges-4-planet-ark', is an
            // address, not prose.
            if start >= token_end {
                let token_start = masked[..start]
                    .iter()
                    .rposition(|c| c.is_whitespace())
                    .map_or(0, |p| p + 1);
                token_end = masked[k..]
                    .iter()
                    .position(|c| c.is_whitespace())
                    .map_or(masked.len(), |p| k + p);
                let token = &masked[token_start..token_end];
                address = token.iter().any(|&c| c == '/' || c == '@')
                    || token
                        .windows(3)
                        .any(|w| w[0].is_alphanumeric() && w[1] == '.' && w[2].is_alphanumeric());
            }
            if address {
                continue;
            }
            let word: String = masked[start..k].iter().collect();
            let place = at(start + 1);
            let pre_glossed = start > 0
                && masked[start - 1] == '('
                && masked.get(k) == Some(&')')
                && spells(&masked[..start - 1], &word);
            if let Some(capitals) = acronym(&word) {
                let first = if pre_glossed {
                    &mut self.defined
                } else {
                    &mut self.used
                };
                // 'NGOs' is a use of 'NGO', and '(NGO)' defines both.
                first.entry(capitals.to_owned()).or_insert(place);
            }
            if let Some(base) = terms::candidate(&word) {
                if pre_glossed
                    || terms::is_post_glossed(&masked[k..], base)
                    || terms::is_named(&masked[..start], &masked[k..])
                {
                    self.glossed.entry(base.to_owned()).or_insert(place);
                } else if !terms::is_exempt(base) && !terms::in_all_caps_run(masked, start, k) {
                    self.term_used.entry(base.to_owned()).or_insert(place);
                }
            }
            let lower = word.to_lowercase();
            let uses = self.spelled.entry(lower.clone()).or_default();
            uses.0 += 1;
            let joined = |c: Option<&char>| {
                c.is_some_and(|&c| c.is_alphanumeric() || matches!(c, '_' | '\'' | '\u{2019}'))
            };
            if uses.1.is_none()
                && word.bytes().all(|b| b.is_ascii_lowercase())
                && !joined(start.checked_sub(1).and_then(|p| masked.get(p)))
                && !joined(masked.get(k))
            {
                uses.1 = Some(place);
            }
            self.words.entry(lower).or_insert(place);
        }
    }

    /// Records an opening signpost for a paragraph that did not follow a hard line break or
    /// masked leading span (quotes, code or links).
    fn collect_signpost(
        &mut self,
        raw: &[char],
        masked: &[char],
        at: impl Fn(usize) -> (usize, usize),
    ) {
        // A list marker, heading mark or item number before the first word is not the opener.
        let is_lead = |c: &char| c.is_whitespace() || c.is_ascii_digit() || "-*+#.)".contains(*c);
        let lead = masked.iter().take_while(|c| is_lead(c)).count();
        let raw_lead = raw.iter().take_while(|c| is_lead(c)).count();
        if lead != raw_lead {
            return;
        }
        let head: String = masked[lead..]
            .iter()
            .take(24)
            .map(|&c| {
                if c == '\u{2019}' {
                    '\''
                } else {
                    c.to_ascii_lowercase()
                }
            })
            .collect();
        if let Some(opener) = SIGNPOSTS.iter().find(|o| head.starts_with(**o)) {
            let written = masked[lead..lead + opener.len()].iter().collect();
            self.signposts.push((at(lead + 1), written));
        }
    }

    /// The findings that need the whole document, in line and column order.
    fn findings(&self, include_opt_in: bool) -> Vec<Finding> {
        let mut found = Vec::new();
        if let [(first, _), later @ ..] = self.signposts.as_slice() {
            found.extend(later.iter().map(|((line, column), opener)| Finding {
                line: *line,
                column: *column,
                rule: RuleId::Signposting.into(),
                message: format!(
                    "'{opener}' opens this paragraph, and a transition opens the one on line {} (advisory); cut each connector the order already shows",
                    first.0
                ),
                fix: None,
            }));
        }
        for (word, &hyphenated) in &self.words {
            let Some((a, b)) = word.split_once('-') else {
                continue;
            };
            let closed = format!("{a}{b}");
            // The hyphen rule already reports the forms in HYPHENATED_FORMS.
            let reported = HYPHENATED_FORMS.iter().any(|(form, _, suffixes)| {
                word.strip_prefix(*form)
                    .is_some_and(|rest| suffixes.contains(&rest))
            });
            if b.contains('-') || a.chars().count() < 2 || b.chars().count() < 2 || reported {
                continue;
            }
            let Some(&closed_at) = self.words.get(&closed) else {
                continue;
            };
            // Report where the second form first appears.
            let (at, here, there, there_at) = if hyphenated > closed_at {
                (hyphenated, word.as_str(), closed.as_str(), closed_at)
            } else {
                (closed_at, closed.as_str(), word.as_str(), hyphenated)
            };
            found.push(Finding {
                line: at.0,
                column: at.1,
                rule: RuleId::HyphenConsistency.into(),
                message: format!(
                    "'{here}' here and '{there}' on line {} (advisory); use one form unless they are different words",
                    there_at.0
                ),
                fix: None,
            });
        }
        for (acronym, &used) in &self.used {
            if let Some(&defined) = self.defined.get(acronym)
                && used < defined
            {
                found.push(Finding {
                    line: used.0,
                    column: used.1,
                    rule: RuleId::AcronymBeforeDefinition.into(),
                    message: format!(
                        "'{acronym}' is used before its definition on line {} (advisory); define it at first use",
                        defined.0
                    ),
                    fix: None,
                });
            }
        }
        if include_opt_in {
            for (term, &used) in &self.term_used {
                // `acronym-before-definition` already flags a term defined later via `Full Name (ACR)`.
                let defined_later = self
                    .defined
                    .get(term)
                    .is_some_and(|&defined| used < defined);
                let glossed_earlier = self
                    .glossed
                    .get(term)
                    .is_some_and(|&glossed| glossed <= used);
                if !defined_later && !glossed_earlier {
                    found.push(Finding {
                        line: used.0,
                        column: used.1,
                        rule: RuleId::UnglossedTerm.into(),
                        message: format!(
                            "'{term}' is used without an earlier gloss (advisory); expand it at first use, as in 'Full Name ({term})' or '{term} (Full Name)'"
                        ),
                        fix: None,
                    });
                }
            }
        }
        if include_opt_in {
            for (word, &(uses, first)) in &self.spelled {
                if let (1, Some((line, column))) = (uses, first)
                    && let Some(right) = spell::correction(word)
                {
                    found.push(Finding {
                        line,
                        column,
                        rule: RuleId::PossibleTypo.into(),
                        message: format!(
                            "'{word}' is not in the dictionary (advisory); did you mean '{right}'?"
                        ),
                        fix: None,
                    });
                }
            }
        }
        found.sort_by_key(|f| (f.line, f.column));
        found
    }
}

/// The capitals of an acronym: 2 to 6 capital letters, with an optional plural 's' ('BOM',
/// 'NGOs').
fn acronym(word: &str) -> Option<&str> {
    let capitals = word.strip_suffix('s').unwrap_or(word);
    ((2..=6).contains(&capitals.len()) && capitals.bytes().all(|b| b.is_ascii_uppercase()))
        .then_some(capitals)
}

/// True when the few words before a parenthesised acronym spell it, as 'Bureau of
/// Meteorology' spells BOM: its letters appear in order, the first at the start of a word.
/// Labels such as 'Ayoub G. (MIT)' and 'Reading level (AAA)' do not. After Schwartz and
/// Hearst's algorithm for finding abbreviation definitions.
fn spells(before: &[char], acronym: &str) -> bool {
    let capitals = acronym.strip_suffix('s').unwrap_or(acronym);
    // The definition lies within min(|A| + 5, 2|A|) words before the parenthesis, after any
    // earlier use of the acronym itself, singular or plural.
    let limit = (capitals.len() + 5).min(capitals.len() * 2);
    // Read back only as far as those words, so each acronym costs the same however long the
    // paragraph before it is.
    let (mut start, mut counted) = (before.len(), 0);
    while start > 0 && counted < limit {
        start -= 1;
        if !before[start].is_whitespace() && (start == 0 || before[start - 1].is_whitespace()) {
            counted += 1;
        }
    }
    let text: String = before[start..].iter().collect();
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut window = &words[..];
    if let Some(last) = window.iter().rposition(|w| {
        let bare = w.trim_matches(|c: char| !c.is_alphanumeric());
        bare.strip_suffix('s').unwrap_or(bare) == capitals
    }) {
        window = &window[last + 1..];
    }
    let long: Vec<char> = window.join(" ").chars().collect();
    let short: Vec<char> = capitals.chars().map(|c| c.to_ascii_lowercase()).collect();
    let mut l = long.len();
    for (s, &letter) in short.iter().enumerate().rev() {
        loop {
            if l == 0 {
                return false;
            }
            l -= 1;
            let word_start = l == 0 || !long[l - 1].is_alphanumeric();
            if long[l].to_ascii_lowercase() == letter && (s > 0 || word_start) {
                break;
            }
        }
    }
    true
}

/// Chat-tool leftovers: citation markers and tracking tags in links.
pub const RESIDUE_MARKERS: &[&str] = &[
    "oaicite",
    "contentreference",
    "utm_source=chatgpt",
    "utm_source=openai",
];

/// Flags zero-width characters and chat-tool markers. Unlike the other rules this
/// reads URLs and quoted text, where the markers usually sit; inline code, which may
/// name a marker on purpose, is skipped.
fn check_residue(chars: &[char], line: usize, findings: &mut Vec<Finding>) {
    let mut text = chars.to_vec();
    let mut i = 0;
    while i < text.len() {
        if text[i] == '`'
            && let Some(end) = find(chars, i + 1, |x| x == '`')
        {
            text[i..=end].iter_mut().for_each(|x| *x = ' ');
            i = end;
        }
        i += 1;
    }
    let is_tag = |c: char| ('\u{e0000}'..='\u{e007f}').contains(&c);
    let mut k = 0;
    while let Some(&c) = text.get(k) {
        if is_tag(c) {
            // Tag characters are invisible and can spell out a whole hidden instruction, so a
            // run is one finding. The 3 subdivision flags Unicode recommends for interchange
            // (England, Scotland and Wales: the black flag, tags spelling the code, CANCEL TAG)
            // are left alone; any other tag text, a short word included, is flagged.
            let end = text[k..]
                .iter()
                .position(|&x| !is_tag(x))
                .map_or(text.len(), |n| k + n);
            let spec: String = text[k..end]
                .iter()
                .map(|&x| char::from_u32(x as u32 - 0xe0000).unwrap_or('\u{fffd}'))
                .collect();
            let flag = k > 0
                && text[k - 1] == '\u{1f3f4}'
                && matches!(spec.as_str(), "gbeng\u{7f}" | "gbsct\u{7f}" | "gbwls\u{7f}");
            if !flag {
                let n = end - k;
                findings.push(Finding {
                    line,
                    column: k + 1,
                    rule: RuleId::Residue.into(),
                    message: format!(
                        "{n} hidden tag character{} (U+E0000 to U+E007F)",
                        if n == 1 { "" } else { "s" }
                    ),
                    fix: Fix::of(&text, k, n, String::new()),
                });
            }
            k = end;
            continue;
        }
        let kind = match c {
            '\u{200b}' | '\u{200c}' | '\u{200d}' | '\u{2060}' | '\u{feff}' => {
                Some("zero-width character")
            }
            // Embeddings, overrides and isolates reorder what a reader sees.
            '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => Some("bidirectional control"),
            _ => None,
        };
        if let Some(kind) = kind {
            findings.push(Finding {
                line,
                column: k + 1,
                rule: RuleId::Residue.into(),
                message: format!("{kind} U+{:04X}", c as u32),
                // A joiner has its uses (inside an emoji sequence, or in Persian and Indic
                // scripts), as does an isolate in mixed-direction text, so deleting one is left
                // to the writer.
                fix: Fix::of(&text, k, 1, String::new())
                    .filter(|_| !matches!(c, '\u{200c}' | '\u{200d}' | '\u{2066}'..='\u{2069}')),
            });
        }
        k += 1;
    }
    let lower = lower_exact(&text.iter().collect::<String>());
    for marker in RESIDUE_MARKERS {
        let mut from = 0;
        while let Some(pos) = lower[from..].find(marker) {
            findings.push(Finding {
                line,
                column: lower[..from + pos].chars().count() + 1,
                rule: RuleId::Residue.into(),
                message: format!("chat-tool residue '{marker}'"),
                fix: None,
            });
            from += pos + marker.len();
        }
    }
}

/// Replaces protected spans with spaces, keeping columns. When `mask_quotes` is true, short
/// quoted spans are also blanked (for style linting); prose metrics keep inline quotes so
/// quoted sentences are counted accurately. Returns the masked line and the 0-based indexes of
/// each double-quoted span's opening and closing marks. `lined` is `chars` with each space that
/// joins 2 lines read as a line break, as the link syntax needs.
fn mask(chars: &[char], lined: &[char], mask_quotes: bool) -> (Vec<char>, Vec<(usize, usize)>) {
    let mut out = chars.to_vec();
    let mut doubles = Vec::new();
    // Each inline link CommonMark reads, found from its `](` in one pass: the target scans stop
    // where another link could begin, so a paragraph of unclosed links is masked in linear
    // time, and text such as '[your name](see below)' is left for the rules to read. A bracket
    // that is escaped or inside a code span opens and closes no link.
    let mut in_code = vec![false; chars.len()];
    for (start, end) in links::code_spans(chars) {
        in_code[start..end].fill(true);
    }
    let openers = links::opening_brackets(chars, &in_code);
    let mut link_of = vec![None; chars.len()];
    let mut end_of = vec![None; chars.len()];
    for (k, &open) in openers.iter().enumerate() {
        if let Some(open) = open
            && chars.get(k + 1) == Some(&'(')
            && let Some((_, _, end)) = links::inline_target(lined, k + 2)
        {
            end_of[k] = Some(end);
            link_of[open] = Some((k, end));
        }
    }
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let blank = |out: &mut Vec<char>, from: usize, to: usize| {
            out[from..to].iter_mut().for_each(|x| *x = ' ')
        };
        // Code spans as the link rules pair them, so masking and links agree on what is code.
        if in_code[i] {
            out[i] = ' ';
            i += 1;
            continue;
        }
        if starts_with(chars, i, "http://") || starts_with(chars, i, "https://") {
            let end = (i..chars.len())
                .find(|&j| chars[j].is_whitespace() || chars[j] == ')' || chars[j] == '>')
                .unwrap_or(chars.len());
            blank(&mut out, i, end);
            i = end;
            continue;
        }
        // Link text that names its own target ([humanizer](https://github.com/x/humanizer))
        // is a name, not prose.
        if c == '['
            && let Some((close, end)) = link_of[i]
        {
            let text: String = chars[i + 1..close]
                .iter()
                .collect::<String>()
                .to_lowercase();
            let url: String = chars[close + 2..end - 1]
                .iter()
                .collect::<String>()
                .to_lowercase();
            if !text.is_empty() && url.contains(&text) {
                blank(&mut out, i, end);
                i = end;
                continue;
            }
            if i > 0 && out[i - 1] == '!' {
                out[i - 1] = ' ';
            }
            out[i] = ' ';
        }
        // A link's `](...)` is markup.
        if c == ']'
            && let Some(end) = end_of[i]
        {
            blank(&mut out, i, end);
            i = end;
            continue;
        }
        // An HTML tag's name and attributes are markup; the text between tags is prose.
        if c == '<'
            && let Some(end) = tag_end(chars, i, false)
        {
            blank(&mut out, i, end);
            i = end;
            continue;
        }
        if mask_quotes && (c == '"' || c == '\u{201c}') {
            let close = if c == '"' { '"' } else { '\u{201d}' };
            if let Some(end) = find(chars, i + 1, |x| x == close)
                && end > i + 1
                && end - i <= 120
            {
                doubles.push((i, end));
                blank(&mut out, i, end + 1);
                i = end + 1;
                continue;
            }
        }
        if mask_quotes
            && (c == '\'' || c == '\u{2018}')
            && opens_quote(chars, i)
            && let Some(end) = (i + 1..chars.len())
                .find(|&j| (chars[j] == '\'' || chars[j] == '\u{2019}') && closes_quote(chars, j))
        {
            blank(&mut out, i, end + 1);
            i = end + 1;
            continue;
        }
        i += 1;
    }
    (out, doubles)
}

fn find(chars: &[char], from: usize, pred: impl Fn(char) -> bool) -> Option<usize> {
    (from..chars.len()).find(|&j| pred(chars[j]))
}

fn starts_with(chars: &[char], at: usize, s: &str) -> bool {
    s.chars()
        .enumerate()
        .all(|(k, c)| chars.get(at + k) == Some(&c))
}

fn opens_quote(chars: &[char], i: usize) -> bool {
    let before = if i == 0 { ' ' } else { chars[i - 1] };
    let after = chars.get(i + 1).copied().unwrap_or(' ');
    !before.is_alphanumeric() && !after.is_whitespace() && !elides(chars, i)
}

/// Whether the apostrophe at `i` stands for the elided start of a year ('90s, '22) or of
/// 'them', 'until', 'it is' or 'it was', so it opens no quotation.
fn elides(chars: &[char], i: usize) -> bool {
    let word: String = chars[i + 1..]
        .iter()
        .take_while(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    let year = word.strip_suffix('s').unwrap_or(&word);
    (year.len() == 2 && year.chars().all(|c| c.is_ascii_digit()))
        || ["em", "til", "tis", "twas"].contains(&word.as_str())
}

fn closes_quote(chars: &[char], j: usize) -> bool {
    let before = chars[j - 1];
    let after = chars.get(j + 1).copied().unwrap_or(' ');
    !before.is_whitespace() && !after.is_alphanumeric()
}

/// Columns (0-based) of clause dashes in a paragraph: an em dash after a word, or an en
/// dash, hyphen or double hyphen spaced between words. Spans ('2017–2019'), compounds,
/// list markers and table rows hold none.
fn clause_dashes(chars: &[char]) -> Vec<usize> {
    if chars.iter().find(|c| !c.is_whitespace()) == Some(&'|') {
        return Vec::new();
    }
    let is_word_before =
        |c: char| c.is_alphanumeric() || matches!(c, ')' | '\'' | '\u{2019}' | '%');
    let is_word_after = |c: char| c.is_alphanumeric() || matches!(c, '(' | '\'' | '\u{2018}' | '$');
    let mut found = Vec::new();
    let mut prev_non_ws = None;
    let mut next_non_ws = 0;
    let mut i = 0;
    while i < chars.len() {
        let width = if chars[i..].starts_with(&['-', '-']) {
            2
        } else {
            1
        };
        let dash = match chars[i] {
            '\u{2014}' => prev_non_ws.is_some_and(is_word_before),
            '\u{2013}' | '-' => {
                let after_idx = i + width;
                let spaced = i > 0
                    && chars[i - 1].is_whitespace()
                    && chars.get(after_idx).is_some_and(|c| c.is_whitespace());
                if spaced {
                    let from = next_non_ws.max(after_idx);
                    next_non_ws = chars[from..]
                        .iter()
                        .position(|c| !c.is_whitespace())
                        .map_or(chars.len(), |off| from + off);
                }
                spaced
                    && prev_non_ws.is_some_and(is_word_before)
                    && chars.get(next_non_ws).copied().is_some_and(is_word_after)
            }
            _ => false,
        };
        if dash {
            found.push(i);
        }
        if !chars[i].is_whitespace() {
            prev_non_ws = Some(chars[i]);
        }
        i += width;
    }
    found
}

/// Exclusive `(char_end, byte_end)` offsets of each sentence ending in `plain`.
/// `plain` maps `masked` one char per char with identical whitespace semantics.
fn sentence_ends_in_plain(plain: &str) -> Vec<(usize, usize)> {
    let mut ends = Vec::new();
    let mut iter = plain.char_indices().peekable();
    let mut char_idx = 0;
    while let Some((byte_idx, c)) = iter.next() {
        char_idx += 1;
        if matches!(c, '.' | '!' | '?') && iter.peek().is_none_or(|&(_, next)| next.is_whitespace())
        {
            ends.push((char_idx, byte_idx + c.len_utf8()));
        }
    }
    ends
}

/// Advances `sent_idx` to the sentence containing `col` given exclusive `(char_end, byte_end)`
/// endings.
fn sentence_at(ends: &[(usize, usize)], col: usize, sent_idx: &mut usize) -> usize {
    *sent_idx += ends[*sent_idx..].partition_point(|&(end, _)| end <= col);
    *sent_idx
}

fn check_clause_dashes(
    masked: &[char],
    ends: &[(usize, usize)],
    line: usize,
    findings: &mut Vec<Finding>,
) {
    // A pair of dashes around one aside is one device; dashes count once per sentence.
    let mut first_start = None;
    let mut sent_idx = 0;
    for at in clause_dashes(masked) {
        let idx = sentence_at(ends, at, &mut sent_idx);
        let start = idx.checked_sub(1).map_or(0, |i| ends[i].0);
        match first_start {
            None => first_start = Some(start),
            Some(first) if first != start => {
                findings.push(Finding {
                    line,
                    column: at + 1,
                    rule: RuleId::ClauseDashes.into(),
                    message: "clause dashes in 2 or more sentences of one paragraph (advisory); use a comma, colon or full stop where one reads as well".into(),
                    fix: None,
                });
                break;
            }
            Some(_) => {}
        }
    }
}

/// Report byte offsets for slicing and character offsets for fixes in one pass.
fn phrase_positions(text: &str, phrase: &str) -> impl Iterator<Item = (usize, usize)> {
    let (mut counted, mut column) = (0, 0);
    text.match_indices(phrase).map(move |(at, _)| {
        column += text[counted..at].chars().count();
        counted = at;
        (at, column)
    })
}

/// Short articles, conjunctions and prepositions kept lower-case in title-case headings.
const TITLE_MINOR_WORDS: &[&str] = &[
    "a", "an", "and", "as", "at", "but", "by", "for", "from", "in", "into", "nor", "of", "on",
    "or", "the", "to", "with",
];

/// True when a leading token before 'Delve' is a Markdown or list-item marker rather than a prose
/// word (for example `#`, `-`, `[x]`, `1)`, `(1)`, `a)`, `(a)`, `iv)` or `**a.**`).
fn is_lead_marker(token: &[char]) -> bool {
    !token.iter().any(|c| c.is_alphabetic())
        || matches!(token, ['[', 'x' | 'X', ']'])
        || matches!(
            token.iter().rev().find(|c| !matches!(c, '*' | '_')),
            Some(')' | '.')
        )
}

/// True when the alphabetic word in `token` is a short function word kept lower-case in title case.
fn is_title_minor_word(token: &[char]) -> bool {
    let letters = token
        .iter()
        .copied()
        .skip_while(|c| !c.is_alphabetic())
        .take_while(|c| c.is_alphabetic());
    TITLE_MINOR_WORDS
        .iter()
        .any(|minor| letters.clone().eq(minor.chars()))
}

/// True when 'Delve' at `rel_col` in `sentence` is capitalised as a proper name (such as the
/// Go debugger) rather than a sentence opening, list item or title-case heading.
fn is_delve_name(sentence: &[char], rel_col: usize, heading: bool) -> bool {
    if sentence.get(rel_col..rel_col + 5) != Some(&['D', 'e', 'l', 'v', 'e']) {
        return false;
    }
    let prefix = &sentence[..rel_col];
    let before = &prefix[..prefix.iter().rposition(|c| c.is_whitespace()).unwrap_or(0)];
    let mut prev = before
        .split(|c| c.is_whitespace())
        .skip_while(|w| is_lead_marker(w));
    if prev.next().is_none()
        || prefix
            .iter()
            .rev()
            .find(|c| !(c.is_whitespace() || matches!(c, '*' | '_')))
            == Some(&':')
    {
        return false;
    }
    let tail = &sentence[rel_col..];
    let after = tail
        .iter()
        .position(|c| c.is_whitespace())
        .map_or(&[][..], |i| &tail[i..]);
    let (mut has_upper, mut has_lower, mut has_lower_content) = (false, false, false);
    let other_tokens = prev.chain(after.split(|c| c.is_whitespace()));
    for token in other_tokens {
        if let Some(first) = token.iter().copied().find(|c| c.is_alphabetic()) {
            if first.is_uppercase() {
                has_upper = true;
            } else {
                has_lower = true;
                if !is_title_minor_word(token) {
                    has_lower_content = true;
                }
            }
        }
    }
    !has_upper || has_lower_content || (!heading && has_lower)
}

fn check_ai_vocabulary(
    masked: &[char],
    plain: &str,
    ends: &[(usize, usize)],
    line: usize,
    heading: bool,
    findings: &mut Vec<Finding>,
) {
    for &(phrase, next, literal) in AI_VOCABULARY {
        let mut sent_idx = 0;
        let mut cached_sent = usize::MAX;
        let mut cached_literal: Option<bool> = None;
        for (at, column) in phrase_positions(plain, phrase) {
            let end = at + phrase.len();
            let whole = !plain[..at].ends_with(|c: char| c.is_alphanumeric())
                && !plain[end..].starts_with(|c: char| c.is_alphanumeric());
            if !whole {
                continue;
            }
            let rest = plain[end..].trim_start();
            // The word that must follow, if any, joins the phrase the message quotes.
            let follows = if next.is_empty() {
                Some(phrase.to_owned())
            } else {
                next.iter()
                    .find(|word| opens_with_word(rest, word))
                    .map(|word| format!("{phrase} {}", word.trim_end_matches(['.', ','])))
            };
            let Some(quoted) = follows else {
                continue;
            };
            let idx = sentence_at(ends, column, &mut sent_idx);
            let (start_char, start_byte) = idx.checked_sub(1).map_or((0, 0), |i| ends[i]);
            let (end_char, end_byte) = ends
                .get(idx)
                .copied()
                .unwrap_or((masked.len(), plain.len()));
            if idx != cached_sent {
                cached_sent = idx;
                cached_literal = None;
            }
            let is_literal = !literal.is_empty()
                && *cached_literal.get_or_insert_with(|| {
                    let sentence = &plain[start_byte..end_byte];
                    literal.iter().any(|word| has_word(sentence, word))
                });
            // 'Delve' capitalised as a mid-sentence proper name (such as the Go debugger) passes.
            let name = phrase == "delve"
                && is_delve_name(&masked[start_char..end_char], column - start_char, heading);
            if !is_literal && !name {
                findings.push(Finding {
                    line,
                    column: column + 1,
                    rule: RuleId::AiVocabulary.into(),
                    message: format!("'{quoted}' (advisory); say what happens in plain words"),
                    fix: None,
                });
            }
        }
    }
}

fn check_line(masked: &[char], line: usize, heading: bool, findings: &mut Vec<Finding>) {
    for (k, &c) in masked.iter().enumerate() {
        if c == '\u{2014}' {
            findings.push(Finding {
                line,
                column: k + 1,
                rule: RuleId::EmDash.into(),
                message: "em dash in original prose".into(),
                fix: None,
            });
        }
    }
    // One output char per input char, so columns stay exact (to_lowercase can expand
    // a character); every listed phrase is ASCII.
    let plain: String = masked
        .iter()
        .map(|&c| {
            if c == '\u{2019}' {
                '\''
            } else {
                c.to_ascii_lowercase()
            }
        })
        .collect();
    let ends = sentence_ends_in_plain(&plain);
    check_clause_dashes(masked, &ends, line, findings);
    let text: String = masked.iter().collect();
    let lower = lower_exact(&text);
    let lower_chars: Vec<char> = lower.chars().collect();
    for phrase in CLOSERS {
        for (_, col) in phrase_positions(&lower, phrase) {
            findings.push(Finding {
                line,
                column: col + 1,
                rule: RuleId::Closer.into(),
                message: format!("chatbot phrase '{phrase}'"),
                fix: None,
            });
        }
    }
    for phrase in STOCK_PHRASES {
        for (at, col) in phrase_positions(&plain, phrase) {
            let end = at + phrase.len();
            let bounded = !plain[..at].ends_with(|c: char| c.is_alphanumeric())
                && (phrase.ends_with(':')
                    || !plain[end..].starts_with(|c: char| c.is_alphanumeric()));
            if bounded {
                findings.push(Finding {
                    line,
                    column: col + 1,
                    rule: RuleId::StockPhrase.into(),
                    message: format!("stock phrase '{phrase}'; state the point directly"),
                    fix: None,
                });
            }
        }
    }
    for phrase in STACKED_HEDGES {
        for (at, col) in phrase_positions(&plain, phrase) {
            let end = at + phrase.len();
            if !plain[..at].ends_with(|c: char| c.is_alphanumeric())
                && !plain[end..].starts_with(|c: char| c.is_alphanumeric())
            {
                findings.push(Finding {
                    line,
                    column: col + 1,
                    rule: RuleId::StackedHedge.into(),
                    message: format!("stacked hedge '{phrase}' (advisory); keep one qualifier at the confidence the source supports"),
                    fix: None,
                });
            }
        }
    }
    check_ai_vocabulary(masked, &plain, &ends, line, heading, findings);
    for (hyphenated, house, suffixes) in HYPHENATED_FORMS {
        for (at, column) in phrase_positions(&plain, hyphenated) {
            if plain[..at].ends_with(|c: char| c.is_alphanumeric() || c == '-') {
                continue;
            }
            let rest = &plain[at + hyphenated.len()..];
            let Some(suffix) = suffixes.iter().find(|s| {
                rest.starts_with(**s) && !rest[s.len()..].starts_with(char::is_alphanumeric)
            }) else {
                continue;
            };
            let len = hyphenated.len() + suffix.len();
            findings.push(Finding {
                line,
                column: column + 1,
                rule: RuleId::Hyphen.into(),
                message: format!("'{hyphenated}{suffix}': write '{house}{suffix}'"),
                fix: Fix::cased(masked, column, len, &format!("{house}{suffix}")),
            });
        }
    }
    check_structure(masked, &plain, line, findings);
    // Words, for spelling.
    let mut start = None;
    for k in 0..=lower_chars.len() {
        let is_word = k < lower_chars.len() && lower_chars[k].is_alphabetic();
        match (start, is_word) {
            (None, true) => start = Some(k),
            (Some(s), false) => {
                let word: String = lower_chars[s..k].iter().collect();
                // A capital inside a sentence marks a proper noun (the Labor Party, Pearl
                // Harbor), whose spelling is not a house-style choice.
                let proper_noun = masked.get(s).is_some_and(|c| c.is_uppercase())
                    && !starts_sentence(&lower_chars, s);
                if let Some(au) = au_form(&word).filter(|_| !proper_noun) {
                    findings.push(Finding {
                        line,
                        column: s + 1,
                        rule: RuleId::UsSpelling.into(),
                        message: format!("'{word}': Australian form is '{au}'"),
                        fix: Fix::cased(masked, s, k - s, &au),
                    });
                }
                let noun_while = word == "while"
                    && (WHILE_NOUN_BEFORE.contains(&word_before(&lower_chars, s).as_str())
                        || word_after(&lower_chars, k) == "away");
                if let Some((_, house)) = WORD_CHOICES.iter().find(|(w, _)| *w == word)
                    && !noun_while
                {
                    findings.push(Finding {
                        line,
                        column: s + 1,
                        rule: RuleId::WordChoice.into(),
                        message: format!("'{word}': the house style prefers '{house}'"),
                        fix: Fix::cased(masked, s, k - s, house),
                    });
                }
                // A number word inside a hyphenated compound (forty-five) is a fixed form.
                if let Some(numeral) = number_word(&word)
                    && !starts_sentence(&lower_chars, s)
                    && !lower_chars.get(k).is_some_and(|c| *c == '-')
                    && !(s > 0 && lower_chars[s - 1] == '-')
                {
                    findings.push(Finding {
                        line,
                        column: s + 1,
                        rule: RuleId::NumberWord.into(),
                        message: format!("'{word}': use the numeral {numeral} (words only at the start of a sentence)"),
                        // A capital marks a name ('the Five Eyes'), which keeps its word.
                        fix: Fix::of(masked, s, k - s, numeral.to_string())
                            .filter(|_| !proper_noun),
                    });
                }
                start = None;
            }
            _ => {}
        }
    }
    check_style_manual_forms(&lower, &text, line, heading, findings);
    // Serial comma candidates: ", and" or ", or" with another comma earlier in the same clause.
    for k in 0..lower_chars.len() {
        let tail = &lower_chars[k..];
        let is_and = tail.starts_with(&[',', ' ', 'a', 'n', 'd', ' ']);
        let is_or = tail.starts_with(&[',', ' ', 'o', 'r', ' ']);
        if !(is_and || is_or) {
            continue;
        }
        // The clause starts after sentence punctuation or the bracket that encloses this
        // comma; a bracket pair that closes before it belongs to the clause.
        let mut depth = 0;
        let mut clause_start = 0;
        for j in (0..k).rev() {
            match lower_chars[j] {
                ')' => depth += 1,
                '(' if depth == 0 => {
                    clause_start = j + 1;
                    break;
                }
                '(' => depth -= 1,
                '.' if j + 1 < lower_chars.len()
                    && lower_chars[j + 1].is_ascii_digit()
                    && j > 0
                    && lower_chars[j - 1].is_ascii_digit() => {}
                '.' | ';' | ':' | '!' | '?' if depth == 0 => {
                    clause_start = j + 1;
                    break;
                }
                _ => {}
            }
        }
        let list_commas = list_commas(&lower_chars, masked, clause_start, k);
        // A final item that itself contains 'and' or 'or' may need the comma.
        let item_start = k + if is_and { 6 } else { 5 };
        let item_end = (item_start..lower_chars.len())
            .find(|&j| matches!(lower_chars[j], '.' | ';' | ':' | '!' | '?' | ','))
            .unwrap_or(lower_chars.len());
        let final_item: String = lower_chars[item_start..item_end].iter().collect();
        let compound_final = final_item.contains(" and ") || final_item.contains(" or ");
        // Contrastive ', and not ...' ('a loan from your brother, and not business income') is no list.
        let not_contrast = is_and && (final_item == "not" || final_item.starts_with("not "));
        // So may a list whose earlier items contain 'and' or 'or'.
        let earlier: String = lower_chars[clause_start..k].iter().collect();
        let compound_earlier = earlier.contains(" and ") || earlier.contains(" or ");
        // 'If it fails, rerun it, and report' joins 2 clauses after an introductory clause.
        let mut earlier_words = earlier
            .split(|c: char| !c.is_alphabetic())
            .filter(|w| !w.is_empty());
        let first_word = earlier_words.next().unwrap_or("");
        let second_word = earlier_words.next().unwrap_or("");
        let noun_given = noun_given(first_word, second_word);
        // So does 'In the original flow, the server sends a code, and the client...'.
        let words_before_first_comma = list_commas.first().map_or(0, |&c| {
            lower_chars[clause_start..c]
                .iter()
                .collect::<String>()
                .split_whitespace()
                .count()
        });
        let trimmed_earlier = earlier.trim_start();
        let intro_phrase = INTRO_OPENER_PHRASES.iter().any(|p| {
            trimmed_earlier
                .strip_prefix(p)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace))
        });
        let introductory = list_commas.len() == 1
            && (SUBORDINATORS.contains(&first_word)
                || (((INTRO_PREPOSITIONS.contains(&first_word) && !noun_given) || intro_phrase)
                    && words_before_first_comma >= 3
                    && starts_sentence_at(&lower_chars, clause_start)));
        // 'We fixed it, as you suggested, and we reran it' joins a clause to a clause. A list
        // of clauses ('it may be gitignored, or the build may be wrong') has a clause in every
        // item, and a list of nouns as subject ('red, green, and blue are') has none.
        let item_clauses: Vec<bool> = list_commas
            .iter()
            .map(|&c| c + 1)
            .chain(std::iter::once(k))
            .scan(clause_start, |from, to| {
                let item = &lower_chars[*from..to];
                *from = to;
                Some(starts_clause(item))
            })
            .collect();
        let clause_join = starts_clause(&lower_chars[item_start..])
            && item_clauses.contains(&true)
            && item_clauses.contains(&false);
        if !list_commas.is_empty()
            && !compound_final
            && !not_contrast
            && !compound_earlier
            && !introductory
            && !clause_join
        {
            findings.push(Finding { line, column: k + 1, rule: RuleId::SerialComma.into(), message: "possible comma before a final 'and' or 'or'; keep it only if it prevents a misreading".into(), fix: None });
        }
    }
}

/// True when `chars` opens an independent clause: a subject pronoun, or a finite verb after
/// a subject of up to 7 words ('the build now passes', 'the FBT rate of 47% applies').
fn starts_clause(chars: &[char]) -> bool {
    let text: String = chars
        .iter()
        .map(|&c| if c == '\u{2019}' { '\'' } else { c })
        .collect();
    // The words up to the first one that ends the item ('audio descriptions*, WebAIM').
    let mut words = Vec::new();
    for raw in text.split_whitespace().take(8) {
        let word = raw.trim_matches(|c: char| !c.is_alphanumeric());
        if !words.is_empty() && SUBORDINATORS.contains(&word) {
            break;
        }
        words.push(word);
        let closed = raw.trim_end_matches(['*', '_', ')', '\'', '"']);
        if closed.ends_with([',', ';', ':', '.', '!', '?']) {
            break;
        }
    }
    let Some(&first) = words.first() else {
        return false;
    };
    if SUBJECT_PRONOUNS.contains(&first) {
        return true;
    }
    if SUBORDINATORS.contains(&first)
        || (INTRO_PREPOSITIONS.contains(&first)
            && !noun_given(first, words.get(1).copied().unwrap_or("")))
        || WH_OPENERS.contains(&first)
        || first == "as"
    {
        return false;
    }
    // Drop a relative pronoun and the verb group after it ('that has failed'), so only a
    // main verb can mark a clause ('the build that failed has been rerun').
    let is_auxiliary = |w: &str| FINITE_VERBS.contains(&w.strip_suffix("n't").unwrap_or(w));
    let is_participle = |w: &str| w.len() > 3 && w.ends_with("ed") && !w.ends_with("eed");
    let mut main = vec![first];
    let mut rest = words[1..].iter().copied().peekable();
    while let Some(word) = rest.next() {
        if RELATIVE_PRONOUNS.contains(&word) {
            while rest.next_if(|w| is_auxiliary(w)).is_some() {}
            rest.next_if(|w| {
                is_participle(w)
                    || IRREGULAR_PAST_VERBS.contains(w)
                    || SINGULAR_PRESENT_VERBS.contains(w)
            });
        } else {
            main.push(word);
        }
    }
    let words = main;
    (1..words.len()).any(|j| {
        let (word, previous) = (words[j], words[j - 1]);
        // An auxiliary after an article or possessive is a noun ('a can of soup'); after
        // 'these' or 'those' it has a subject ('these may fail').
        let noun = DETERMINERS.contains(&previous) && !matches!(previous, "these" | "those");
        let auxiliary = word.strip_suffix("n't").unwrap_or(word);
        !noun && (FINITE_VERBS.contains(&auxiliary) || matches!(word, "can't" | "won't" | "cannot"))
            || (j > 1 && ["now", "still", "also", "never", "already"].contains(&previous))
            || (is_participle(word)
                || IRREGULAR_PAST_VERBS.contains(&word)
                || SINGULAR_PRESENT_VERBS.contains(&word))
                && !DETERMINERS.contains(&previous)
                && previous != "not"
    })
}

/// True when comma `j` opens a parenthetical titled appositive after a lower-case word, such
/// as ', Mr Tobias Renshaw,' after 'brother' or ', Mr Lindqvist,' after 'subcontractor'.
fn titled_appositive(chars: &[char], masked: &[char], from: usize, j: usize, to: usize) -> bool {
    let mut end = j;
    while end > from && chars[end - 1].is_whitespace() {
        end -= 1;
    }
    if end == from || !masked[end - 1].is_alphabetic() {
        return false;
    }
    let mut start = end;
    while start > from && masked[start - 1].is_alphabetic() {
        start -= 1;
    }
    if !masked[start].is_lowercase() {
        return false;
    }
    let mut depth = 0i32;
    let mut close = None;
    for m in j + 1..=to {
        match chars[m] {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                let in_number = chars[m - 1].is_ascii_digit()
                    && chars.get(m + 1).is_some_and(|c| c.is_ascii_digit());
                if !in_number {
                    close = Some(m);
                    break;
                }
            }
            _ => {}
        }
    }
    let Some(close) = close else {
        return false;
    };
    let span: String = masked[j + 1..close].iter().collect();
    let words: Vec<&str> = span.split_whitespace().collect();
    let after = if close < to {
        &masked[close + 1..to]
    } else {
        &masked[close + 1..]
    };
    let after_text: String = after.iter().collect();
    let mut after_words = after_text.split_whitespace().peekable();
    if close == to {
        after_words.next();
    }
    while after_words
        .next_if(|w| {
            let lower = w.to_lowercase();
            DETERMINERS.contains(&lower.as_str()) || matches!(lower.as_str(), "another" | "other")
        })
        .is_some()
    {}
    let next_titled = after_words
        .next()
        .is_some_and(|w| PERSON_TITLES.contains(&w.trim_end_matches('.').to_lowercase().as_str()))
        && after_words
            .next()
            .is_some_and(|w| w.chars().next().is_some_and(char::is_uppercase));
    !next_titled
        && (2..=4).contains(&words.len())
        && PERSON_TITLES.contains(&words[0].trim_end_matches('.').to_lowercase().as_str())
        && words
            .iter()
            .all(|w| w.chars().next().is_some_and(char::is_uppercase))
}

/// True when 'given' modifies 'name' or 'names' as a noun phrase rather than opening a
/// prepositional phrase ('Given the evidence, ...').
fn noun_given(first: &str, second: &str) -> bool {
    first == "given" && matches!(second, "name" | "names")
}

/// Commas in `chars[from..to]` that could separate list items. Skips commas inside numbers
/// (75,000), inside a bracket pair, after markers such as 'for example', and the pair of
/// commas around a 'which', 'not' or titled appositive segment.
fn list_commas(chars: &[char], masked: &[char], from: usize, to: usize) -> Vec<usize> {
    let mut found = Vec::new();
    let mut depth = 0i32;
    let mut closes_parenthetical = false;
    for j in from..to {
        match chars[j] {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                let in_number = j > 0
                    && chars[j - 1].is_ascii_digit()
                    && chars.get(j + 1).is_some_and(|c| c.is_ascii_digit());
                if in_number {
                    continue;
                }
                let before: String = chars[from..j].iter().collect();
                let after_marker = MARKERS_BEFORE_COMMA
                    .iter()
                    .any(|m| before.trim_end().ends_with(m));
                let opens = PARENTHETICAL_OPENERS.contains(&word_after(chars, j + 1).as_str())
                    || titled_appositive(chars, masked, from, j, to);
                if closes_parenthetical {
                    closes_parenthetical = false;
                } else if opens {
                    closes_parenthetical = true;
                } else if !after_marker {
                    found.push(j);
                }
            }
            _ => {}
        }
    }
    found
}

/// End (exclusive) of the sentence starting at `start`: just past a '.', '!' or '?'
/// followed by whitespace or the end of the line, or the end of the line.
fn sentence_end(chars: &[char], start: usize) -> usize {
    let mut stop = start;
    while stop < chars.len()
        && !(matches!(chars[stop], '.' | '!' | '?')
            && chars.get(stop + 1).is_none_or(|c| c.is_whitespace()))
    {
        stop += 1;
    }
    (stop + 1).min(chars.len())
}

/// Start of the sentence holding position `at`, by the ends `sentence_end` finds.
fn sentence_start(chars: &[char], at: usize) -> usize {
    let mut start = 0;
    while sentence_end(chars, start) <= at {
        start = sentence_end(chars, start);
    }
    start
}

/// Structural tells, one finding per sentence at most: a staged contrast ('it's not
/// X, it's Y'; 'not just X but Y') and a reveal question answered by the next
/// sentence ('The result? A 40% cut.'). `plain` is `masked` lowercased char for char.
fn check_structure(masked: &[char], plain: &str, line: usize, findings: &mut Vec<Finding>) {
    let chars: Vec<char> = plain.chars().collect();
    let skip_space = |mut at: usize| {
        while at < chars.len() && chars[at].is_whitespace() {
            at += 1;
        }
        at
    };
    let mut start = skip_space(0);
    while start < chars.len() {
        let stop = sentence_end(&chars, start);
        let sentence: String = chars[start..stop].iter().collect();
        let lead = sentence.len() - sentence.trim_start_matches([' ', '-', '*', '#']).len();
        if let Some((at, message)) = staged_contrast(&sentence, &masked[start..stop], lead) {
            findings.push(Finding {
                line,
                column: start + sentence[..at].chars().count() + 1,
                rule: RuleId::StagedContrast.into(),
                message: message.into(),
                fix: None,
            });
        }
        // The answer is the next sentence on the line, and it must not be a question:
        // no '?' in its closing punctuation ('Did it pass?!') and no auxiliary verb
        // opening it, which also covers a question cut short by 'Mr.' or 'Dr.'.
        let next = skip_space(stop);
        let answer: String = chars[next..sentence_end(&chars, next)].iter().collect();
        let asks = answer
            .trim_end()
            .chars()
            .rev()
            .take_while(|c| matches!(c, '?' | '!' | '.'))
            .any(|c| c == '?')
            || answer
                .split_whitespace()
                .next()
                .is_some_and(|w| QUESTION_OPENERS.contains(&w));
        let answered = answer.contains(char::is_alphanumeric) && !asks;
        let capital = masked.get(start + lead).is_some_and(|c| c.is_uppercase());
        let question = sentence[lead..].trim_end();
        let reveal = question
            .strip_suffix('?')
            .is_some_and(|phrase| REVEAL_PHRASES.contains(&phrase.trim()));
        if reveal && answered && capital {
            findings.push(Finding {
                line,
                column: start + lead + 1,
                rule: RuleId::RevealQuestion.into(),
                message: "question-and-answer reveal; state the answer directly".into(),
                fix: None,
            });
        }
        start = next;
    }
}

/// Byte offset and message of a staged-contrast opener in `sentence`, if its turn follows.
/// Openers beginning 'it's not' or 'this is not' count only at the start of the sentence and
/// only with an 'it's' turn, so 'If it is not listed, it is excluded' and 'This is not
/// a firm rule, but one example' are not findings.
fn staged_contrast(
    sentence: &str,
    original: &[char],
    lead: usize,
) -> Option<(usize, &'static str)> {
    // Negative listing: a sentence that opens 'Not X', lists a second negation ('Not a hobby,
    // not a job, but a calling') or an alternative to a noun phrase ('Not a fee, or a levy, but
    // a tax'), then turns with 'but'. Requiring a capital 'N' keeps lowercased continuations
    // after an abbreviation's full stop ('capital, i.e. not deductible, not even over time, but
    // ...') from reading as sentence openings. For ', or ', the turn after ' but ' must also open
    // a noun phrase so asides like 'Not the first time, or the last, but it hurt.' stay clean.
    if original.get(lead) == Some(&'N')
        && let Some(rest) = sentence[lead..].strip_prefix("not ")
        && !rest.starts_with("only ")
        && let Some((before_but, after_but)) = rest.split_once(" but ")
        && (before_but.contains(", not ")
            || (before_but.contains(", or ")
                && NOUN_OPENERS.iter().any(|w| opens_with_word(before_but, w))
                && NOUN_OPENERS.iter().any(|w| opens_with_word(after_but, w))))
    {
        return Some((
            lead,
            "negative listing ('not X, not Y, but Z'); state what it is",
        ));
    }
    for (index, opener) in CONTRAST_OPENERS.iter().enumerate() {
        let sentence_start_only =
            index >= CONTRAST_OPENERS.iter().position(|o| *o == "it's not ")?;
        let mut from = 0;
        while let Some(pos) = sentence[from..].find(opener) {
            let at = from + pos;
            from = at + opener.len();
            let bounded = !sentence[..at].ends_with(|c: char| c.is_alphanumeric());
            if !bounded || (sentence_start_only && at != lead) {
                continue;
            }
            let rest = &sentence[from..];
            let turned = (!sentence_start_only && rest.contains(" but "))
                || rest
                    .match_indices([',', ';', '\u{2014}', '\u{2013}'])
                    .any(|(i, sep)| {
                        let after = rest[i + sep.len()..].trim_start();
                        CONTRAST_TURNS.iter().any(|t| after.starts_with(t))
                    });
            if turned {
                return Some((at, "staged contrast ('not X, it's Y'); state what it is"));
            }
        }
    }
    None
}

/// True when `text` opens with `word` as a whole word.
fn opens_with_word(text: &str, word: &str) -> bool {
    text.strip_prefix(word)
        .is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric()))
}

/// True when `word` occurs in `text` as a whole word.
fn has_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        !text[..at].ends_with(|c: char| c.is_alphanumeric()) && opens_with_word(&text[at..], word)
    })
}

/// True when position `at` opens a sentence or the line, not a clause after ':' or ';'.
fn starts_sentence_at(chars: &[char], at: usize) -> bool {
    chars[..at]
        .iter()
        .rev()
        .find(|c| !c.is_whitespace())
        .is_none_or(|c| matches!(c, '.' | '!' | '?'))
}

/// True for a year ending in 0 with an apostrophe s, as in `1980's` or `mid-1980's.`.
fn apostrophe_decade(word: &str) -> bool {
    word.split(['-', '\u{2013}']).any(|part| {
        let part = part.trim_end_matches(|c: char| !c.is_alphanumeric());
        part.strip_suffix("'s")
            .or_else(|| part.strip_suffix("\u{2019}s"))
            .is_some_and(|year| {
                year.len() == 4 && year.ends_with('0') && year.chars().all(|c| c.is_ascii_digit())
            })
    })
}

/// Dates, times, number symbols and Latin abbreviations that break the Style Manual forms.
fn check_style_manual_forms(
    lower: &str,
    text: &str,
    line: usize,
    heading: bool,
    findings: &mut Vec<Finding>,
) {
    let tokens: Vec<(usize, &str)> = lower
        .split_whitespace()
        .map(|w| (w.as_ptr() as usize - lower.as_ptr() as usize, w))
        .collect();
    let edge = |c: char| matches!(c, ',' | ';' | '(' | ')' | '*' | '_');
    let core = |w: &str| -> String { w.trim_matches(edge).to_string() };
    // Fixes index `text`, the masked line, by character: `lower` has one character for each
    // of its characters, though not always the same number of bytes.
    let chars: Vec<char> = text.chars().collect();
    let originals: Vec<&str> = text.split_whitespace().collect();
    let column = |at: usize| lower[..at].chars().count();
    // The fix replacing `lower[from..to]`, in bytes, with `new`.
    let edit = |from: usize, to: usize, new: String| {
        Fix::of(&chars, column(from), lower[from..to].chars().count(), new)
    };
    let original =
        |from: usize, to: usize| -> String { chars[column(from)..column(to)].iter().collect() };
    // Where token `i`'s core starts, in bytes.
    let core_at = |i: usize| {
        let (at, raw): (usize, &str) = tokens[i];
        at + raw.len() - raw.trim_start_matches(edge).len()
    };
    // A full stop that ends token `i` may also end its sentence when no word follows or the
    // next word opens with a capital; a fix that drops it then could join 2 sentences.
    let may_end_sentence = |i: usize| {
        originals.get(i + 1).is_none_or(|w| {
            w.chars()
                .find(|c| c.is_alphanumeric())
                .is_some_and(char::is_uppercase)
        })
    };
    let digits = |w: &str| !w.is_empty() && w.chars().all(|c| c.is_ascii_digit());
    let ordinal = |w: &str| {
        ["st", "nd", "rd", "th"]
            .iter()
            .any(|s| w.strip_suffix(s).is_some_and(digits))
    };
    // Whole amounts only ('27.99', '1,000'), so '$ 2x + 1 $' and a closing '$ (1)' in maths
    // are not money.
    let amount = |raw: &str| {
        raw.starts_with(|c: char| c.is_ascii_digit())
            && core(raw)
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, ',' | '.'))
    };
    let mut push = |at: usize, rule: RuleId, message: &str, fix: Option<Fix>| {
        findings.push(Finding {
            line,
            column: column(at) + 1,
            rule: rule.into(),
            message: message.into(),
            fix,
        })
    };
    let trimmed_text = text.trim_start();
    let skip_numeric_date =
        heading || trimmed_text.starts_with('#') || trimmed_text.starts_with('|');
    for (i, &(at, raw)) in tokens.iter().enumerate() {
        let word = core(raw);
        let bare = word.trim_end_matches(['.', ':']);
        let prev = i.checked_sub(1).map(|j| core(tokens[j].1));
        let next = tokens.get(i + 1).map(|t| core(t.1));
        if !skip_numeric_date
            && !raw.contains('|')
            && prev.as_deref() != Some("|")
            && next.as_deref() != Some("|")
            && numeric_date(&word)
        {
            push(
                core_at(i),
                RuleId::Date,
                "no all-numeric dates in body text: write 19 October 2026",
                None,
            );
        }
        if word.starts_with("e.g.") || word.starts_with("i.e.") || bare == "eg" || bare == "ie" {
            // 'e.g.' or 'eg', with the full stop after 'eg' when there is one.
            let len = if word.starts_with("e.g.") || word.starts_with("i.e.") {
                4
            } else {
                2 + usize::from(word[2..].starts_with('.'))
            };
            let start = core_at(i);
            let new = if word.starts_with('e') {
                "for example"
            } else {
                "that is"
            };
            // 'IE' in capitals may be the browser.
            let fix = Fix::cased(&chars, column(start), len, new).filter(|f| {
                f.old.chars().any(char::is_lowercase)
                    && !(f.old.ends_with('.') && may_end_sentence(i))
            });
            push(
                at,
                RuleId::Latin,
                "Latin abbreviation; write 'for example' or 'that is'",
                fix,
            );
        }
        // 9am, 9:30pm, 9.30am, 9 a.m.: write 9:30 am.
        let time = bare
            .strip_suffix("am")
            .or_else(|| bare.strip_suffix("pm"))
            .filter(|t| {
                !t.is_empty()
                    && t.chars()
                        .all(|c| c.is_ascii_digit() || c == ':' || c == '.')
            })
            .is_some_and(|t| t.starts_with(|c: char| c.is_ascii_digit()));
        let dotted = matches!(word.as_str(), "a.m." | "p.m." | "a.m" | "p.m");
        let period_separator = word.contains('.')
            && word.split('.').count() == 2
            && word.split('.').all(digits)
            && next
                .as_deref()
                .is_some_and(|n| matches!(n.trim_end_matches('.'), "am" | "pm"));
        if time || dotted || period_separator {
            let start = core_at(i);
            let fix = if time {
                let (clock, half) = bare.split_at(bare.len() - 2);
                edit(
                    start,
                    start + bare.len(),
                    format!(
                        "{} {half}",
                        clock.trim_end_matches(['.', ':']).replace('.', ":")
                    ),
                )
            } else if dotted {
                edit(start, start + word.len(), format!("{}m", &word[..1]))
                    .filter(|_| !(word.ends_with('.') && may_end_sentence(i)))
            } else {
                edit(start, start + word.len(), word.replace('.', ":"))
            };
            push(at, RuleId::Time, "write times as 9:30 am or 9 am", fix);
        }
        // A digit after the sign is a remainder ('5 % 3'), and a year before it a table
        // heading ('2020 % change').
        let percent_sign = word.starts_with('%') && !word[1..].contains(char::is_alphanumeric);
        if percent_sign
            && prev.as_deref().is_some_and(|p| {
                p.ends_with(|c: char| c.is_ascii_digit())
                    && !p.contains(char::is_alphabetic)
                    && !(digits(p) && p.len() == 4 && (p.starts_with("19") || p.starts_with("20")))
            })
            && !next
                .as_deref()
                .is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()))
        {
            let (before, previous) = tokens[i - 1];
            let fix = (raw.starts_with('%') && previous.ends_with(|c: char| c.is_ascii_digit()))
                .then(|| edit(before + previous.len(), at, String::new()))
                .flatten();
            push(
                at,
                RuleId::SymbolSpace,
                "no space before the percentage sign: write 12%",
                fix,
            );
        }
        let currency = word
            .strip_suffix('$')
            .is_some_and(|code| code.chars().all(char::is_alphabetic));
        if currency && tokens.get(i + 1).is_some_and(|t| amount(t.1)) {
            let fix = raw
                .ends_with('$')
                .then(|| edit(at + raw.len(), tokens[i + 1].0, String::new()))
                .flatten();
            push(
                at,
                RuleId::SymbolSpace,
                "no space after a currency symbol: write $27.99",
                fix,
            );
        }
        // A year's possessive ('2020's budget') has a noun after it and no 'the' before it.
        // shortcut: so a bare decade before a noun ('1980's music') passes; telling the 2 apart
        // needs a parser.
        let noun_follows = next.is_some()
            && !raw
                .trim_end_matches(['*', '_', ')', ']', '\'', '"'])
                .ends_with(['.', ',', ';', ':', '!', '?']);
        let decade_word = word.contains(['-', '\u{2013}'])
            || prev
                .as_deref()
                .is_some_and(|p| matches!(p, "the" | "early" | "mid" | "late" | "those" | "these"));
        if apostrophe_decade(&word) && (decade_word || !noun_follows) {
            let start = core_at(i);
            let old = original(start, start + word.len());
            let new = old.replace("0's", "0s").replace("0\u{2019}s", "0s");
            push(
                at,
                RuleId::Date,
                "decades take no apostrophe: write 1980s",
                edit(start, start + word.len(), new),
            );
        }
        if MONTHS.contains(&word.trim_end_matches('.')) {
            let month = word.trim_end_matches('.');
            // A month that ends a clause ('20 October; 14 new') takes no year or day after it.
            let next = next.as_deref().filter(|_| {
                !raw.trim_end_matches(['*', '_', ')', ']', '\'', '"'])
                    .ends_with(['.', ';', ':', '!', '?'])
            });
            let prev_day = prev.as_deref().filter(|p| digits(p) || ordinal(p));
            let ordinal_of = prev.as_deref() == Some("of")
                && i.checked_sub(2)
                    .is_some_and(|j| ordinal(&core(tokens[j].1)));
            // 'Friday the 13th may be rooted in fear': the month takes a capital, the verb
            // doesn't, so 'the 1st May meeting' is still a date. `lower` has lost the case.
            let modal = month == "may" && originals.get(i).is_some_and(|w| w.contains("may"));
            if (prev_day.is_some_and(ordinal) && !modal) || ordinal_of {
                // '19th' or '19th of' becomes '19'; with 'of', only when nothing (such as an
                // emphasis mark) stands between the 2 words.
                let day = if ordinal_of { i - 2 } else { i - 1 };
                let start = core_at(day);
                let ends_at_core = |j: usize| {
                    tokens[j].0 + tokens[j].1.len() == core_at(j) + core(tokens[j].1).len()
                };
                let plain = !ordinal_of || (ends_at_core(day) && tokens[i - 1].1 == "of");
                let end = if ordinal_of {
                    tokens[i - 1].0 + tokens[i - 1].1.len()
                } else {
                    start + core(tokens[day].1).len()
                };
                let digits = core(tokens[day].1)
                    .trim_end_matches(char::is_alphabetic)
                    .to_owned();
                push(
                    at,
                    RuleId::Date,
                    "no ordinal in dates: write 19 October 2026",
                    edit(start, end, digits).filter(|_| plain),
                );
            }
            if prev_day.is_some()
                && raw.ends_with(',')
                && next.is_some_and(|n| {
                    let n = n.trim_end_matches(['.', ',']);
                    digits(n) && n.len() == 4
                })
            {
                let comma = at + raw.len() - 1;
                push(
                    at,
                    RuleId::Date,
                    "no comma before the year: write 19 October 2026",
                    edit(comma, comma + 1, String::new()),
                );
            }
            // 'Wednesday 22 October 2026' names a weekday the calendar can check.
            let year = next
                .map(|n| n.trim_end_matches(['.', ',']))
                .filter(|n| digits(n) && n.len() == 4)
                .and_then(|n| n.parse::<i32>().ok());
            let day = prev_day
                .filter(|p| digits(p))
                .and_then(|p| p.parse::<u32>().ok());
            let named = i
                .checked_sub(2)
                .map(|j| core(tokens[j].1))
                .and_then(|w| WEEKDAYS.iter().position(|d| *d == w));
            if let (Some(year), Some(day), Some(named)) = (year, day, named) {
                let month_index = MONTHS.iter().position(|m| *m == month).unwrap_or(0) as u32 + 1;
                if let Some(actual) = weekday(year, month_index, day)
                    && actual != named
                {
                    // No fix: the calendar cannot tell whether the weekday or the date is wrong.
                    push(
                        tokens[i - 2].0,
                        RuleId::Weekday,
                        &format!(
                            "{day} {} {year} is a {}, not a {}",
                            capitalise(month),
                            capitalise(WEEKDAYS[actual]),
                            capitalise(WEEKDAYS[named])
                        ),
                        None,
                    );
                }
            }
            if month != "may"
                && next.is_some_and(|n| {
                    let n = n.trim_end_matches(['.', ',']);
                    (digits(n) && n.len() <= 2) || ordinal(n)
                })
            {
                // 'October 19' or 'October 19th' becomes '19 October', when nothing (a comma or
                // an emphasis mark) stands between the 2 words.
                let start = core_at(i);
                let plain =
                    at + raw.len() == start + word.len() && core_at(i + 1) == tokens[i + 1].0;
                let day = core(tokens[i + 1].1);
                let day = day.trim_end_matches(['.', ',']);
                let end = core_at(i + 1) + day.len();
                let new = format!(
                    "{} {}",
                    day.trim_end_matches(char::is_alphabetic),
                    original(start, start + month.len())
                );
                push(
                    at,
                    RuleId::Date,
                    "day before month: write 19 October 2026",
                    edit(start, end, new).filter(|_| plain),
                );
            }
        }
    }
}

const WEEKDAYS: [&str; 7] = [
    "sunday",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
];

/// True for an all-numeric slash date (`d/m/yyyy` or `m/d/yyyy`) that matches the Gregorian
/// calendar, excluding paths (`dir/28/10/2026`), fractions (`3/4`), versions (`1.2.3`) and ISO
/// dates (`2026/10/28`).
fn numeric_date(word: &str) -> bool {
    let clean = word
        .trim_end_matches(['.', '!', '?', ':'])
        .trim_matches(|c: char| matches!(c, ',' | ';' | '(' | ')' | '*' | '_'));
    let mut parts = clean.split('/');
    let (Some(a), Some(b), Some(c), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let is_digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !(is_digits(a)
        && is_digits(b)
        && is_digits(c)
        && a.len() <= 2
        && b.len() <= 2
        && c.len() == 4)
    {
        return false;
    }
    let (va, vb, vy) = (
        a.parse::<u32>().unwrap_or(0),
        b.parse::<u32>().unwrap_or(0),
        c.parse::<i32>().unwrap_or(0),
    );
    (1000..=2999).contains(&vy) && (weekday(vy, vb, va).is_some() || weekday(vy, va, vb).is_some())
}

/// Day of the week (0 is Sunday) for a Gregorian date, or None if the date does not exist.
fn weekday(year: i32, month: u32, day: u32) -> Option<usize> {
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let length = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if !(1..=12).contains(&month) || day == 0 || day > length[month as usize - 1] {
        return None;
    }
    // Sakamoto's method.
    const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let d = y + y / 4 - y / 100 + y / 400 + OFFSETS[month as usize - 1] + day as i32;
    Some(d.rem_euclid(7) as usize)
}

fn capitalise(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// The numbers from 2 to 20 as words, in order. 'Zero' and 'one' stay as words.
pub const NUMBER_WORDS: [&str; 19] = [
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
    "twenty",
];

/// A number from 2 to 20 written as a word, as its value.
fn number_word(word: &str) -> Option<u8> {
    NUMBER_WORDS
        .iter()
        .position(|w| *w == word)
        .map(|i| i as u8 + 2)
}

/// The word before position `s`, lower case, or an empty string.
fn word_before(chars: &[char], s: usize) -> String {
    let end = chars[..s]
        .iter()
        .rposition(|c| c.is_alphabetic())
        .map_or(0, |e| e + 1);
    let gap = &chars[end..s];
    if !gap.iter().all(|c| c.is_whitespace()) {
        return String::new();
    }
    let start = chars[..end]
        .iter()
        .rposition(|c| !c.is_alphabetic())
        .map_or(0, |b| b + 1);
    chars[start..end].iter().collect()
}

/// The word starting after position `k` past spaces, lower case, or an empty string.
fn word_after(chars: &[char], k: usize) -> String {
    let start = (k..chars.len())
        .find(|&j| !chars[j].is_whitespace())
        .unwrap_or(chars.len());
    chars[start..]
        .iter()
        .take_while(|c| c.is_alphabetic())
        .collect()
}

/// True when the word at `s` begins a sentence (or the line).
fn starts_sentence(chars: &[char], s: usize) -> bool {
    // Skip spaces and Markdown markers (list bullets, emphasis, headings, table pipes).
    let previous = chars[..s]
        .iter()
        .rev()
        .find(|c| !(c.is_whitespace() || matches!(c, '*' | '_' | '#' | '-' | '|' | '(')));
    previous.is_none_or(|c| matches!(c, '.' | '!' | '?' | ':'))
}

/// US forms with their Australian spelling, generated from the English Speller Database
/// by `laconic-tools gen-au-words`, one "us au" pair per line.
const ESDB_US_WORDS: &str = include_str!("us_words.txt");

/// The generated US forms and their Australian spelling, keyed by the US form.
pub fn esdb_us_words() -> &'static HashMap<&'static str, &'static str> {
    static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    MAP.get_or_init(|| {
        ESDB_US_WORDS
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| l.split_once(' '))
            .collect()
    })
}

fn au_form(word: &str) -> Option<String> {
    if let Some((_, au)) = US_WORDS.iter().find(|(us, _)| *us == word) {
        return Some((*au).to_string());
    }
    if let Some(au) = esdb_us_words().get(word) {
        return Some((*au).to_string());
    }
    if word.len() < 6 || ize_is_part_of_word(word) {
        return None;
    }
    for (us, au) in [
        ("ization", "isation"),
        ("izations", "isations"),
        ("izing", "ising"),
        ("ized", "ised"),
        ("izes", "ises"),
        ("ize", "ise"),
        ("yzing", "ysing"),
        ("yzed", "ysed"),
        ("yzes", "yses"),
        ("yze", "yse"),
    ] {
        if let Some(stem) = word.strip_suffix(us) {
            return Some(format!("{stem}{au}"));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(text: &str) -> Vec<&'static str> {
        lint(text)
            .into_iter()
            .map(|f| f.rule.house().unwrap().name())
            .collect()
    }

    #[test]
    fn html_block_names_are_sorted_and_unique() {
        // `opens_html_block` searches the table by halves.
        assert!(HTML_BLOCK_NAMES.windows(2).all(|w| w[0] < w[1]));
        assert!(opens_html_block("<hr/>") && opens_html_block("<td\tclass=\"x\">"));
        assert!(!opens_html_block("<hrx>") && !opens_html_block("<span>"));
    }

    #[test]
    fn flags_unnecessary_hyphens_but_keeps_meaningful_ones() {
        let f = &lint("We e-mailed the open-source maintainers.")[..];
        assert_eq!(
            f.iter().map(|f| f.message.as_str()).collect::<Vec<_>>(),
            vec![
                "'open-source': write 'open source'",
                "'e-mailed': write 'emailed'"
            ]
        );
        assert_eq!(
            rules("Co-ordination of the data-sets"),
            vec!["hyphen", "hyphen"]
        );
        for text in [
            "The code-base, code-bases, data-set and e-mail-based forms.",
            "They co-ordinated it.",
        ] {
            assert!(rules(text).iter().all(|r| *r == "hyphen"), "{text}");
        }
        assert_eq!(
            rules("The code-base, code-bases, data-set and e-mail-based forms.").len(),
            4
        );
        for text in [
            "Re-sign the up-to-date co-op agreement.",
            "Reopen-source is not a word, nor is pre-e-mail.",
            "See https://example.com/open-source and `e-mail`.",
            "We use code-based authentication.",
            "The data-setting step is complete.",
            "Decode code-base64 strings.",
            "The co-ordinatorship lapsed.",
        ] {
            assert!(rules(text).is_empty(), "{text}: {:?}", rules(text));
        }
        assert_eq!(lint("Caf\u{e9} e-mail.")[0].column, 6);
    }

    #[test]
    fn flags_staged_contrasts_but_not_ordinary_negation() {
        for text in [
            "It's not a tool, it's a platform.",
            "It\u{2019}s not a tool; it\u{2019}s a platform.",
            "The deadline isn't just a date, it's a milestone.",
            "We ship not just code but working software.",
            "This isn't about speed. It is about trust, and this is not just about speed but trust.",
        ] {
            assert_eq!(rules(text), vec!["staged-contrast"], "{text}");
        }
        for text in [
            "If it is not listed, it is excluded.",
            "This is not a firm rule, but one example of how things can change.",
            "Not only the family but the carers attended.",
            "It's not ready yet.",
            "The fix is not just a restart.",
            "She said 'it's not a tool, it's a platform' twice.",
        ] {
            assert!(rules(text).is_empty(), "{text}: {:?}", rules(text));
        }
        let f = &lint("Read this. It's not X, it's Y.")[0];
        assert_eq!((f.column, f.rule.name()), (12, "staged-contrast"));
    }

    #[test]
    fn flags_verbless_reveal_questions_followed_by_their_answer() {
        for text in [
            "The root cause? A misconfigured pool.",
            "- Our secret? Testing.",
            "Why? Because the cache was cold.",
        ] {
            assert_eq!(rules(text), vec!["reveal-question"], "{text}");
        }
        for text in [
            "Who's still there? A few staff.",
            "Did it pass? Yes.",
            "Is the build ready?",
            "the result? a cut, on a wrapped line.",
            "What does the 401 mean in this request? It means no token.",
            "Your payment cleared? Check the account.",
            "The dog died? I had no idea.",
            "Really? Did it pass?",
            "The result? Did it pass?",
            "The result? Did Mr. Smith pass?",
            "The result? Did it pass?!",
            "The result? Is it ready.",
        ] {
            assert!(rules(text).is_empty(), "{text}: {:?}", rules(text));
        }
        assert_eq!(lint("Done. The result? A cut.")[0].column, 7);
        // Columns count characters, not bytes.
        assert_eq!(lint("Caf\u{e9}. The result? A cut.")[0].column, 7);
    }

    #[test]
    fn any_whitespace_ends_a_sentence() {
        for gap in [" ", "\t", "\u{a0}"] {
            let text = format!("The fix is not just a restart.{gap}It is slow, but it works.");
            assert!(rules(&text).is_empty(), "{gap:?}: {:?}", rules(&text));
            let text = format!("Done.{gap}It's not a tool, it's a platform.");
            assert_eq!(rules(&text), vec!["staged-contrast"], "{gap:?}");
        }
        let f = &lint("Caf\u{e9}. It\u{2019}s not X, it\u{2019}s Y.")[0];
        assert_eq!((f.column, f.rule.name()), (7, "staged-contrast"));
    }

    #[test]
    fn flags_house_style_candidates_in_prose() {
        assert_eq!(
            rules("We will organize the colors \u{2014} soon."),
            vec!["em-dash", "us-spelling", "us-spelling"]
        );
        assert_eq!(rules("He said \"approved\" today."), vec!["double-quotes"]);
        assert_eq!(
            rules(
                "They prized the resized, outsized and capsized boats, seizing them whilst downsizing."
            ),
            Vec::<&str>::new()
        );
        assert_eq!(
            rules("We emphasized and synthesized it."),
            vec!["us-spelling", "us-spelling"]
        );
        assert_eq!(
            rules("Bring apples, pears, and plums."),
            vec!["serial-comma"]
        );
        assert_eq!(rules("Hope this helps!"), vec!["closer"]);
    }

    #[test]
    fn flags_stock_phrases_as_whole_words_only() {
        assert_eq!(
            rules("Here\u{2019}s the thing: we should circle back."),
            vec!["stock-phrase", "stock-phrase"]
        );
        assert_eq!(rules("Bottom line: it works."), vec!["stock-phrase"]);
        assert!(rules("Draw a circle backwards. The deep diver surfaced.").is_empty());
        assert!(rules("Avoid 'circle back' and `deep dive` in reports.").is_empty());
        assert!(
            rules("Reconcile the till at the end of the day. The load-bearing wall is cracked.")
                .is_empty()
        );
        assert_eq!(
            rules("Recircle back. Bottom line:works."),
            vec!["stock-phrase"]
        );
    }

    #[test]
    fn flags_timeless_openers_and_vague_praise() {
        assert_eq!(
            rules("Tax has fascinated people for centuries. We offer practical solutions."),
            vec!["stock-phrase", "stock-phrase"]
        );
        assert_eq!(rules("An innovative, timely fix."), vec!["stock-phrase"]);
        assert!(rules("Innovation grants open in March. The comet fascinated people.").is_empty());
    }

    #[test]
    fn flags_clause_dashes_in_two_sentences_of_a_paragraph() {
        // One aside in a pair of dashes is one device, as in the Style Manual.
        assert!(
            rules("The manual is for the people \u{2013} our audience \u{2013} who read it.")
                .is_empty()
        );
        assert!(rules("It failed \u{2013} twice. Then it passed.").is_empty());
        for dash in ["\u{2014}", " \u{2013} ", " - ", " -- "] {
            let text = format!("It failed{dash}twice. Then it{dash}passed.");
            let found = lint(&text);
            let rules: Vec<_> = found
                .iter()
                .map(|f| f.rule.name())
                .filter(|r| *r != "em-dash")
                .collect();
            assert_eq!(rules, vec!["clause-dashes"], "{dash:?}");
            let at = found
                .iter()
                .find(|f| f.rule == RuleId::ClauseDashes)
                .unwrap()
                .column;
            assert_eq!(
                at,
                text.rfind(dash.trim())
                    .map(|b| text[..b].chars().count() + 1)
                    .unwrap(),
                "{dash:?}"
            );
        }
        // Wrapped lines join into one paragraph; a blank line separates two.
        assert_eq!(
            rules("It failed - twice.\nThen it - passed."),
            vec!["clause-dashes"]
        );
        assert!(rules("It failed - twice.\n\nThen it - passed.").is_empty());
        // Spans, compounds, list markers, table rows and code are not clause dashes.
        assert!(rules("Run 2017\u{2013}2019 and 2026-27. The well-known go-ahead.").is_empty());
        assert!(rules("- First item. - Second item.").is_empty());
        assert!(rules("| a - b. | c - d. |").is_empty());
        assert!(rules("Use `a - b`. Then `c - d`.").is_empty());
    }

    #[test]
    fn stock_phrase_columns_count_characters() {
        let f = &lint("We\u{2019}ll circle back.")[0];
        assert_eq!((f.column, f.rule.name()), (7, "stock-phrase"));
        let f = &lint("\u{130} circle back.")[0];
        assert_eq!((f.column, f.rule.name()), (3, "stock-phrase"));
    }

    #[test]
    fn leaves_protected_and_correct_text_alone() {
        let clean = "Set `color: red` and quote 'Choose a color' at https://example.com/color.\n\
                     Bring apples, pears and plums. The size is fine; we organise and analyse.\n\
                     ```\nbehavior = \"organize\"\n```\n> A quoted line with \"double\" marks.";
        assert!(lint(clean).is_empty(), "{:?}", lint(clean));
    }

    #[test]
    fn numbers_from_2_take_numerals_except_at_a_sentence_start() {
        assert_eq!(rules("We made two commits."), vec!["number-word"]);
        assert!(rules("Two commits landed. One more is due. A two-thirds share.").is_empty());
        assert!(rules("- Three items remain.").is_empty());
    }

    #[test]
    fn skips_frontmatter_and_compound_final_items() {
        assert!(lint("---\ntags: \"A, B\"\n---\nFine text.").is_empty());
        assert!(rules("Read the draft, the notes, and the facts or figures.").is_empty());
    }

    #[test]
    fn a_byte_order_mark_does_not_hide_a_block_on_line_1() {
        for text in [
            "\u{feff}---\ntags: \"A, B\"\n---\nFine text.\n",
            "\u{feff}---\r\ntags: \"A, B\"\r\n---\r\nFine text.\r\n",
            "\u{feff}```\nThe color is red.\n```\n",
        ] {
            assert_eq!(lint(text), [], "{text:?}");
        }
        assert_eq!(rules("\u{feff}---\nThe color is red.\n"), ["us-spelling"]);
    }

    #[test]
    fn columns_on_line_1_count_the_byte_order_mark() {
        let found = lint("\u{feff}The color is red.\nThe flavor is sweet.\n");
        let columns: Vec<_> = found
            .iter()
            .map(|f| (f.line, f.column, f.fix.as_ref().map(|fix| fix.column)))
            .collect();
        assert_eq!(columns, [(1, 6, Some(6)), (2, 5, Some(5))]);
        // Only the first mark is the file's; a second is hidden text.
        let second = lint("\u{feff}\u{feff}Fine text.\n");
        assert_eq!(
            second.iter().map(|f| f.column).collect::<Vec<_>>(),
            [2],
            "{second:?}"
        );
    }

    #[test]
    fn lints_a_file_whose_frontmatter_never_closes() {
        assert_eq!(rules("---\nThe color is red.\n"), ["us-spelling"]);
        assert_eq!(
            rules("---\r\ntitle: x\r\nThe color is red.\r\n"),
            ["us-spelling"]
        );
    }

    #[test]
    fn lints_the_text_between_html_tags_but_not_the_tags() {
        assert_eq!(rules("<sub>The color is red.</sub>\n"), ["us-spelling"]);
        let found = lint("<p align=\"center\"><b>The</b> color is red.</p>\n");
        assert_eq!(
            found
                .iter()
                .map(|f| (f.column, f.rule.name()))
                .collect::<Vec<_>>(),
            [(30, "us-spelling")]
        );
        assert_eq!(rules("See <a href=\"x\">the color</a>.\n"), ["us-spelling"]);
        assert_eq!(rules("<3 the color.\n"), ["us-spelling"]);
        // Only CommonMark's tag syntax is markup: a comparison, an escaped '<' and a '>' in a
        // quoted attribute leave the prose visible and the attribute masked.
        for text in [
            "If x<y, the color is y>z.\n",
            "Type \\<b the color> here.\n",
            "See <a title=\"x > y\">the color</a>.\n",
            "See <a title='x > color'>the color</a>.\n",
            // Neither an email address nor a scheme of 2 or more characters.
            "<color@>\n",
            "<c:color>\n",
        ] {
            assert_eq!(rules(text), ["us-spelling"], "{text:?}");
        }
        // An odd run of backslashes escapes the '<'; an even run escapes only itself.
        assert_eq!(rules("\\<img alt=\"color\">\n"), ["double-quotes"]);
        assert!(rules("\\\\<img alt=\"color\">\n").is_empty());
        // An email autolink may hold a slash before its '@'.
        assert!(rules("Mail <colour/color@example.com> now.\n").is_empty());
        // A line that opens with a tag stands alone, as a heading does.
        assert_eq!(
            rules(
                "<b>Isoflavones and Anthocyanins</b>\nIsoflavones, sometimes called \
                 phytoestrogens, are found in soy, lentils, and legumes.\n"
            ),
            ["serial-comma"]
        );
        for tags in [
            "<p align=\"center\">\n",
            "<img src=\"a.png\" alt=\"A color chart\">\n",
            "  </details> <br>\n",
            "<!-- -->\n",
            "<!-- the color -->\n",
            "<https://example.com/color>\n",
            "<img src=\"a.png\"\n",
            "<img alt=\"a > b\" title=\"color\" />\n",
        ] {
            assert!(lint(tags).is_empty(), "{tags:?}: {:?}", lint(tags));
        }
    }

    #[test]
    fn lints_the_body_of_a_github_alert_but_not_other_quotations() {
        let found = lint("> [!Note]\n> The color is red.\n>\n> - The flavor is sweet.\n");
        assert_eq!(
            found
                .iter()
                .map(|f| (f.line, f.column, f.rule.name()))
                .collect::<Vec<_>>(),
            [(2, 7, "us-spelling"), (4, 9, "us-spelling")]
        );
        // A plain quotation, one nested in an alert, a marker that does not open its
        // quotation and a quotation after the alert's end are not the author's prose.
        for quoted in [
            "> The color is red.\n",
            "> [!TIP]\n> > The color is red.\n",
            "> Quoted.\n> [!NOTE]\n> The color is red.\n",
            "> [!WARNING]\n> Fine.\n\n> The color is red.\n",
        ] {
            assert!(lint(quoted).is_empty(), "{quoted:?}: {:?}", lint(quoted));
        }
    }

    #[test]
    fn a_comma_joining_two_clauses_is_not_a_serial_comma() {
        assert!(rules("The build passed, and the deploy started.").is_empty());
        // An earlier comma that does not separate clauses leaves the final join a clause
        // join (the first 2 adapted from agent output, 30 October 2026).
        let joins = [
            "As planned, all 3 release runs passed, and au-fpa-pack 0.4.0 is on PyPI.",
            "The backup started overnight, finished within an hour, and recovery couldn't confirm it.",
            "The job retried twice, as expected, and it failed.",
            "We fixed the lockfile, as you suggested, and we reran it.",
            "Thanks to the new runner, the tests are green, and the build now passes.",
            "As expected, the job retried, and these may fail.",
            "As expected, the job retried, and the build that failed has been rerun.",
        ];
        for sentence in joins {
            assert!(rules(sentence).is_empty(), "should not flag: {sentence}");
        }
        for list in [
            "Collect logs, metrics, and traces.",
            "Pick red, green, or blue.",
            "Review logs, the build that failed, and the test that passed.",
            "Review logs, the build that has failed, and the test that has passed.",
            "Buy bread, a can of soup, and a can of beans.",
            "The +, \u{2212}, \u{d7}, and \u{f7} symbols are called operators.",
        ] {
            assert_eq!(rules(list), vec!["serial-comma"], "should flag: {list}");
        }
    }

    #[test]
    fn flags_style_manual_word_choices_dates_times_and_latin() {
        assert_eq!(
            rules("While among friends."),
            vec!["word-choice", "word-choice"]
        );
        assert!(
            rules("Whilst amongst friends we waited a while. It was worth your while to while away an hour.")
                .is_empty()
        );
        assert_eq!(
            rules("Leave at 9.30am on 5th October, 2026."),
            vec!["time", "date", "date"]
        );
        assert_eq!(
            rules("Due October 5 at 9 a.m. today."),
            vec!["date", "time"]
        );
    }

    /// Labelled from the serial-comma findings on 164 eval responses (20 October 2026):
    /// real serial commas, then sentences the rule used to flag wrongly.
    #[test]
    fn serial_comma_rule_matches_labelled_eval_responses() {
        let real = [
            "Risks include `id > :cursor` pagination, sharding by `id % n`, and integer-typed fields in clients.",
            "It's your gross business income, excluding GST, input-taxed sales such as residential rent, and sales not connected to an enterprise.",
            "The client creates a random secret, sends a hash of it when the login starts, and reveals the secret itself when it redeems the code.",
            "The file may never have been created, it may be gitignored, or the build may be resolving the path wrongly.",
            "Re-key caches with a dual-read: try the UUID key first, then the integer key, and write the UUID key.",
            "It excludes GST-free sales such as basic food, input-taxed sales, and sales not connected with your business.",
            "It's expired, revoked, mistyped, or issued for a different environment.",
            "Use whatever your other tests use, such as a fixture, a test helper that signs a JWT, or a seeded test user's login.",
            "Add the UUID next to the integer, write both, move readers one at a time behind flags, and remove the integer at the end.",
            "So I assumed PostgreSQL, a Kafka-style stream with a schema registry, and a REST API with external clients.",
            "Wait until the gate has passed, v1 is sunset, event retention has expired, and the longest token lifetime has passed.",
            // A list after a colon, and a list of 'wh' clauses, are lists (held-out responses).
            "Store the nonce locally: in session storage for an SPA, secure storage for a mobile app, or the server-side session.",
            "The paragraph never says what the platform does, who it's for, or what result it produces.",
        ];
        for sentence in real {
            assert_eq!(
                rules(sentence),
                vec!["serial-comma"],
                "should flag: {sentence}"
            );
        }
        let not_lists = [
            "In Australia you must register once your GST turnover reaches $75,000, and $68,000 is under that.",
            "This includes taxi and ride-sourcing drivers (for example, Uber), and anyone claiming fuel tax credits.",
            "Find the entry from just before the operation (for example, `feature@{2}`, or the line before it).",
            "The working directory is an empty temporary folder, not a git repository, and nothing names a project.",
            "Without a secret, the authorisation code is the only protection, and the code can leak in several ways.",
            "The authorisation server signs the user in, which may include multi-factor authentication, and asks them to approve.",
            "It is a single file. 10,000 notes is a small load for it, and its FTS5 extension gives you fast search.",
            "For example, a payment entered twice in the ledger, or a receipt left out.",
            "You made 2 commits (C, D), and meanwhile someone added E to `main`.",
            "In the original flow, the AS returns a short-lived code via redirect, and the client exchanges it for tokens.",
            "They do not have the verifier, which was never sent anywhere until step 6, and step 6 goes straight to the AS.",
            "Use base64url, not standard base64, and strip the padding.",
            "Which project should I deploy (for example, `site`), and how do you normally deploy it?",
            "Check for standard base64 (`+`, `/`, `=`) instead of base64url, or hashing a hex string.",
            "The threshold is $75,000 ($150,000 for non-profit organisations), and $68,000 is below it.",
            "For public clients, the code itself was the only credential, and it travels through the browser.",
            // Accounting brief regressions (R7425): clauses and titled appositives.
            "The FBT year for Corbel Street Bakery Pty Ltd ends on 31 March 2027. Based on the car logbook, we estimate the taxable value of Ms Ngata's car benefit at $6,418, and the FBT rate of 47% applies to the grossed-up value.",
            "The $2,400 Aurelio Plastering paid to its subcontractor, Mr Lindqvist, in October 2026 did not have PAYG withheld from it, and our review found the invoice quoted his ABN, 12 345 678 901.",
            "The deposit of $6,000 from Coraki Smallgoods on 2 October 2026 is a loan from your brother, Mr Tobias Renshaw, and not business income; please send us the loan note so we can record it correctly.",
            "In 2026, Mr Lindqvist paid $2,400, and our review found his ABN.",
            "The deposit is from your brother, a sole trader, and not business income.",
            "This is from your brother, Mr Tobias Renshaw",
            "Given the evidence, the test passes, and the check stays green.",
            "We wrote to our client, Dr Smith, and the accountant.",
            "We wrote to our client, Dr Smith, and the accountant. Later Dr Patel replied.",
            "We wrote to our client, Dr Smith, and another accountant.",
            "I wrote to my client, 1) Dr Smith, and the team signed it.",
            "In 2026, the team met, and given names appeared on every form.",
            "In 2026, the team met, and given name appeared on the form.",
        ];
        for sentence in not_lists {
            assert!(rules(sentence).is_empty(), "should not flag: {sentence}");
        }
        for titled_list in [
            "Invite Mr Smith, Ms Jones, and Dr Patel.",
            "Invite John, Ms Jones, and Dr Patel.",
            "Invite the children, Mr Smith, and Dr Patel.",
            "Invite the children, Mr Smith, and another Dr Patel.",
            "Invite the children, Mr Smith, and the other Dr. Patel.",
            "Invite the children, Mr Smith, another Ms Jones, and Dr Patel.",
            "Invite the children, Mr Smith, Ms Jones, and Dr Patel.",
            "Given names of directors, job titles, and dates of birth.",
            "Given name of the director, job title, and date of birth.",
            "I told your brother, Mr Tobias Renshaw, to bring logs, metrics, and traces.",
            "The team reviewed the budget, Mr Smith wrote the notes, and Ms Jones checked the total.",
            "Reveal the secret, check the hash when it is redeemed, and log it.",
            "Wait until the gate passes, the build fails, and the test runs.",
        ] {
            assert_eq!(
                rules(titled_list),
                vec!["serial-comma"],
                "should flag: {titled_list}"
            );
        }
    }

    #[test]
    fn flags_a_space_beside_a_number_symbol() {
        for text in [
            "Prices rose 5 %.",
            "A rise of 0.4 % over the year.",
            "Up by 5\u{a0}%, then down.",
            "Costs (up 1,000 %) rose.",
            "A band of 5-10 % applies.",
            "| 12 % |",
            "It fell -3 %!",
            "It cost $ 27.99.",
            "It cost $ 1,000, then rose.",
            "It cost US$ 20,000 in all.",
            "It cost **$ 5** at most.",
            "A 1200 % rise.",
        ] {
            assert_eq!(rules(text), vec!["symbol-space"], "{text}");
        }
        assert_eq!(rules("From 5 % to $ 27.99."), vec!["symbol-space"; 2]);
        let found = lint("Caf\u{e9} rose 5 %.");
        assert_eq!((found[0].line, found[0].column), (1, 13));
        assert_eq!(
            found[0].message,
            "no space before the percentage sign: write 12%"
        );
        assert_eq!(
            lint("It cost $ 27.99.")[0].message,
            "no space after a currency symbol: write $27.99"
        );
        for text in [
            "Prices rose 5% to $27.99, or US$20,000 for 20c.",
            "The remainder of 5 % 3 is 2.",
            "The 2020 % change was small.",
            "The Q4 % column and the CPU % column.",
            "Print 5 %d items.",
            "A $ sign, the US$ and $ signs.",
            "Solve $ 2x + 1 = 3 $ for x.",
            "Close the sum with $ (1) as its number.",
            "Set `x = 5 %` and `$ 27.99`.",
            "She quoted '5 %' and '$ 27.99' as faults.",
        ] {
            assert!(rules(text).is_empty(), "{text}: {:?}", rules(text));
        }
    }

    #[test]
    fn an_elided_year_or_word_opens_no_quotation() {
        for text in [
            "In the '90s, organized teams' work was good.",
            "In the \u{2018}90s, organized teams\u{2019} work was good.",
            "The class of '22 organized the teams' work.",
            "Tell 'em the organized teams' work is good.",
            "Wait 'til the organized teams' work is done.",
            "'Tis organized, and the teams' work is good.",
            "'Twas organized, and the teams' work was good.",
        ] {
            assert_eq!(rules(text), vec!["us-spelling"], "{text}");
        }
        for text in [
            "She said 'the organized teams' work.",
            "Quote '1980's organized' in the guide.",
            "She quoted '5 organized' as a fault.",
        ] {
            assert!(rules(text).is_empty(), "{text}: {:?}", rules(text));
        }
    }

    #[test]
    fn flags_decades_with_an_apostrophe_but_not_a_year_possessive() {
        for text in [
            "The 1980's were loud.",
            "In the 1980\u{2019}s music was loud.",
            "It began in the mid-1980's.",
            "A 1980's-style fit.",
            "By the late 1990's prices fell.",
            "It dates from 1980's.",
            "After 1980's, it changed.",
        ] {
            assert_eq!(rules(text), vec!["date"], "{text}");
        }
        assert_eq!(
            lint("The 1980's were loud.")[0].message,
            "decades take no apostrophe: write 1980s"
        );
        for text in [
            "The 1980s were loud.",
            "In the mid-1980s and the '80s, it was loud.",
            "2020's budget raised the rate.",
            "It matched 1990's growth.",
            "The 2021's total is wrong, but not in this rule.",
            "The 198's and 19800's are not years.",
            "Quote '1980's' in the guide.",
        ] {
            assert!(rules(text).is_empty(), "{text}: {:?}", rules(text));
        }
    }

    #[test]
    fn flags_an_ordinal_joined_to_its_month_by_of() {
        for text in [
            "Lodge it by the 21st of September.",
            "Lodge it by the **21st** of September 2026.",
            "The 1st of May was a Friday.",
            "It fell on the 1st May.",
            "It fell on 1st May 2026.",
            "The 1st May meeting went ahead.",
        ] {
            assert_eq!(rules(text), vec!["date"], "{text}");
        }
        for text in [
            "Lodge it by 21 September.",
            "She will leave by the 20th.",
            "On the 21st of the month.",
            "A 3rd of them may fail.",
            "Fear of Friday the 13th may be rooted in belief.",
            "The 13th may not come.",
            "The 13th may fall on a Friday.",
            "The 2nd of 3 reports came in September.",
            "Of the 21 of us, 5 left in September.",
        ] {
            assert!(rules(text).is_empty(), "{text}: {:?}", rules(text));
        }
    }

    /// Findings of one rule as (line, column, message).
    fn of(rule: RuleId, text: &str) -> Vec<(usize, usize, String)> {
        lint(text)
            .into_iter()
            .filter(|f| f.rule == rule)
            .map(|f| (f.line, f.column, f.message))
            .collect()
    }

    #[test]
    fn flags_a_compound_written_closed_and_hyphenated_in_one_document() {
        let found = |text: &str| of(RuleId::HyphenConsistency, text);
        assert!(RuleId::HyphenConsistency.rule().advisory);
        // Across paragraphs, once, where the second form first appears.
        assert_eq!(
            found("A healthcare plan.\n\nA health-care card and a health-care fund."),
            vec![(
                3,
                3,
                "'health-care' here and 'healthcare' on line 1 (advisory); use one form unless they are different words".to_owned()
            )]
        );
        assert_eq!(
            found("Health-care first.\n\nThen Healthcare.")[0].0,
            3,
            "either order, any case"
        );
        // The hyphen rule keeps its own forms.
        assert_eq!(rules("We e-mailed and then emailed."), ["hyphen"]);
        for clean in [
            "A health-care card and a health-care fund.",
            "Long-term plans for the long term.",
            "An e-book and an ebook.",
            "An up-to-date list and an upto list.",
            "The `health-care` key in code and healthcare in prose.",
            "She said 'health-care' once; we write healthcare.",
            "Cartridges 4 Planet Ark, planetark.org/programs/cartridges-4-planet-ark.",
            "Write to planet-ark@example.org or planetark@example.org.",
            "See docs/health-care for healthcare.",
            "Follow @health-care for healthcare news.",
        ] {
            assert!(found(clean).is_empty(), "{clean}: {:?}", found(clean));
        }
    }

    #[test]
    fn flags_an_acronym_used_before_its_definition() {
        let found = |text: &str| of(RuleId::AcronymBeforeDefinition, text);
        assert!(RuleId::AcronymBeforeDefinition.rule().advisory);
        assert_eq!(
            found("The BOM issued a warning.\n\nThe Bureau of Meteorology (BOM) said so."),
            vec![(
                1,
                5,
                "'BOM' is used before its definition on line 3 (advisory); define it at first use"
                    .to_owned()
            )]
        );
        assert_eq!(
            found("BOM and BOM. The Bureau of Meteorology (BOM).").len(),
            1,
            "one finding however often it is used first"
        );
        // Singular and plural are one acronym, whichever comes first.
        for plural in [
            "NGOs met. Non-government organisations (NGOs) met.",
            "NGOs were consulted. The non-government organisation (NGO) responded.",
            "The NGO met. Non-government organisations (NGOs) met.",
        ] {
            assert_eq!(found(plural).len(), 1, "{plural}");
        }
        assert_eq!(
            found("The ABS counts. The Australian Bureau of Statistics (ABS) counts.").len(),
            1
        );
        for clean in [
            "The Bureau of Meteorology (BOM) said so. The BOM agreed.",
            "The BOM agreed.",
            "DNA (deoxyribonucleic acid) is a molecule.",
            "The `BOM` key, then the Bureau of Meteorology (BOM).",
            // An earlier use of the acronym ends the words that may spell it.
            "BOM was mentioned. It was discussed (BOM).",
            "NGOs were mentioned. It was discussed (NGO).",
            "Plan A. The Australian (A) league.",
            // A parenthesised label the words before it do not spell is not a definition.
            "Vale is MIT. The fork is by Ayoub G. (MIT).",
            "Level AAA applies. Reading level (AAA) is stricter.",
        ] {
            assert!(found(clean).is_empty(), "{clean}: {:?}", found(clean));
        }
    }

    #[test]
    fn a_suppression_silences_its_rules_on_the_next_non_blank_line_only() {
        let text = "<!-- laconic-check-disable-next-line us-spelling, em-dash -->\n\n\
                    The color changed \u{2014} slowly, e.g. today.\n\nThe color stayed.";
        assert_eq!(rules(text), ["latin", "us-spelling"]);
        assert_eq!(lint_counting(text, &[]).1, 2);
        // Stacked suppressions share the next line; space-separated names work too.
        let stacked = "<!-- laconic-check-disable-next-line us-spelling -->\n\
                       <!--laconic-check-disable-next-line latin em-dash-->\n\
                       The color changed \u{2014} slowly, e.g. today.";
        assert_eq!(lint_counting(stacked, &[]), (Vec::new(), 3));
        // Paragraph and document findings are silenced on the line they are reported on.
        let later = "The BOM met.\n\n\
                     <!-- laconic-check-disable-next-line acronym-before-definition -->\n\
                     The Bureau of Meteorology (BOM) met.";
        assert_eq!(
            rules(later),
            ["acronym-before-definition", "unused-suppression"]
        );
        // In code it is an example, not a suppression.
        let code = "```\n<!-- laconic-check-disable-next-line us-spelling -->\n```\nThe color.";
        assert_eq!(rules(code), ["us-spelling"]);
        // Without a space after the keyword it is an ordinary comment.
        let joined = "<!-- laconic-check-disable-next-lineus-spelling -->\nThe color.";
        assert_eq!(rules(joined), ["us-spelling"]);
    }

    #[test]
    fn suppression_examples_in_indented_code_do_not_silence_prose() {
        for indent in ["    ", "        ", "\t", "  \t"] {
            let text = format!(
                "{indent}<!-- laconic-check-disable-next-line us-spelling -->\n\nThe color is red."
            );
            let (findings, suppressed) = lint_counting(&text, &[]);
            assert_eq!(suppressed, 0, "{indent:?}");
            assert_eq!(findings.len(), 1, "{indent:?}: {findings:?}");
            assert_eq!(findings[0].rule, RuleId::UsSpelling);
            assert_eq!(findings[0].line, 3);
        }
        // Up to 3 spaces leave a comment outside a code block.
        let text = "   <!-- laconic-check-disable-next-line us-spelling -->\nThe color is red.";
        assert_eq!(lint_counting(text, &[]), (Vec::new(), 1));
        // An indented comment within a list remains a suppression.
        let text = "- The colour is red.\n\n    <!-- laconic-check-disable-next-line us-spelling -->\n    The color is red.";
        assert_eq!(lint_counting(text, &[]), (Vec::new(), 1));
        for (item, content_indent) in [("- ", 2), ("12. ", 4)] {
            let code = " ".repeat(content_indent + 4);
            let prose = " ".repeat(content_indent);
            let text = format!(
                "{item}The colour is red.\n\n{code}<!-- laconic-check-disable-next-line us-spelling -->\n\n{prose}The color is red."
            );
            let (findings, suppressed) = lint_counting(&text, &[]);
            assert_eq!(suppressed, 0, "{item:?}");
            assert_eq!(findings.len(), 1, "{item:?}: {findings:?}");
            assert_eq!(findings[0].rule, RuleId::UsSpelling);
            assert_eq!(findings[0].line, 5);
        }
    }

    #[test]
    fn flags_a_suppression_that_silences_nothing() {
        let unused = |text: &str| of(RuleId::UnusedSuppression, text);
        assert!(RuleId::UnusedSuppression.rule().advisory);
        assert_eq!(
            unused("  <!-- laconic-check-disable-next-line us-spellings em-dash -->\nThe color."),
            [
                (1, 3, "'us-spellings' is not a rule, so the suppression silences nothing (advisory)".to_owned()),
                (1, 3, "no 'em-dash' finding on line 2 to silence (advisory); remove it from the suppression".to_owned()),
            ]
        );
        assert_eq!(
            rules("<!-- laconic-check-disable-next-line us-spellings -->\nThe color."),
            ["unused-suppression", "us-spelling"]
        );
        assert_eq!(
            unused("Text.\n\n<!-- laconic-check-disable-next-line -->\nThe colour."),
            [(3, 1, "the suppression names no rule (advisory)".to_owned())]
        );
        assert_eq!(
            unused("<!-- laconic-check-disable-next-line latin -->\n"),
            [(
                1,
                1,
                "no line follows for the suppression of 'latin' (advisory)".to_owned()
            )]
        );
        // Other comments are not suppressions.
        assert!(unused("<!-- laconic-check-disable-next-line latin\nThe colour.").is_empty());
        assert!(unused("<!-- prettier-ignore -->\nThe colour.").is_empty());
    }

    #[test]
    fn document_findings_follow_the_findings_on_their_line() {
        assert_eq!(
            rules("The BOM color.\n\nThe Bureau of Meteorology (BOM)."),
            ["us-spelling", "acronym-before-definition"]
        );
        assert_eq!(
            rules("The BOM.\n\nThe color.\n\nThe Bureau of Meteorology (BOM)."),
            ["acronym-before-definition", "us-spelling"]
        );
    }

    #[test]
    fn flags_a_run_of_3_bold_label_bullets_as_advice() {
        let at = |text: &str| -> Vec<(usize, usize, &'static str)> {
            lint(text)
                .into_iter()
                .map(|f| (f.line, f.column, f.rule.house().unwrap().name()))
                .collect()
        };
        assert!(RuleId::BoldLabel.rule().advisory);
        let three = "- **Cause:** a bad key.\n- **Fix:** replace it.\n- **Risk:** low.";
        assert_eq!(at(three), vec![(3, 1, "bold-label")]);
        // Each marker, the colon outside the bold, and one finding however long the run.
        assert_eq!(
            at("* **A**: x\n+ **B**: y\n- **C:** z\n- **D:** w\n- **E:** v"),
            vec![(3, 1, "bold-label")]
        );
        // Wrapped lines, blank lines, indented paragraphs and nested bullets stay in the run.
        assert_eq!(
            at("- **A:** x\n  wrapped\n\n- **B:** y\n\n  More on B.\n\n  - detail\n- **C:** z"),
            vec![(9, 1, "bold-label")]
        );
        // A nested list has its own run, and each list its own finding.
        assert_eq!(
            at("- Parent\n  - **A:** x\n  - **B:** y\n  - **C:** z"),
            vec![(4, 3, "bold-label")]
        );
        assert_eq!(at(&format!("{three}\n\nBetween.\n\n{three}")).len(), 2);
        for text in [
            "- **A:** x\n- **B:** y",
            "- **A** x\n- **B** y\n- **C** z",
            "- A: x\n- B: y\n- C: z",
            "- ****: x\n- **  **: y\n- ****: z",
            "1. **A:** x\n2. **B:** y\n3. **C:** z",
            "**A:** x\n\n**B:** y\n\n**C:** z",
            "- **A:** x\n- **B:** y\n- plain\n- **C:** z",
            "- **A:** x\n- **B:** y\n\nBetween.\n\n- **C:** z",
            "- **A:** x\n- **B:** y\n# Heading\n- **C:** z",
            "> - **A:** x\n> - **B:** y\n> - **C:** z",
            "```\n- **A:** x\n- **B:** y\n- **C:** z\n```",
        ] {
            assert!(rules(text).is_empty(), "{text}: {:?}", rules(text));
        }
    }

    #[test]
    fn flags_a_weekday_that_does_not_match_its_date() {
        let found = lint("Reply by Wednesday 22 October 2026, please.");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].rule, RuleId::Weekday);
        assert_eq!(found[0].column, 10);
        assert_eq!(
            found[0].message,
            "22 October 2026 is a Thursday, not a Wednesday"
        );
        assert_eq!(rules("Lodge by Friday, 31 October 2026."), vec!["weekday"]);
        // Correct weekdays, leap days and dates without a year or weekday pass.
        assert!(rules("Reply by Thursday 22 October 2026.").is_empty());
        assert!(rules("It was Tuesday 29 February 2028.").is_empty());
        assert!(rules("Reply by Wednesday 22 October.").is_empty());
        assert!(rules("Reply by 22 October 2026.").is_empty());
        // A date that does not exist is not checked against a weekday.
        assert!(rules("Monday 30 February 2026 is not a date.").is_empty());
    }

    #[test]
    fn a_date_ends_at_clause_punctuation() {
        for sentence in [
            "Peers were rechecked since 20 October; 14 new.",
            "It shipped in October: 12 fixes.",
            "We met in October. 3 of us stayed.",
            "Was it October? 2 people thought so.",
            "Not in October! 2 weeks later.",
            "Reply by Wednesday 22 October; 2026 will be busy.",
            "Since 20 **October;** 14 new.",
            "(Since 20 October;) 14 new.",
        ] {
            assert!(rules(sentence).is_empty(), "should not flag: {sentence}");
        }
        let found = lint("Peers since October 20; 14 new.");
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].rule.name(), found[0].column), ("date", 13));
    }

    #[test]
    fn flags_all_numeric_dates_in_body_prose_only() {
        for text in [
            "The next instalment is due on 28/10/2026.",
            "Start on 1/7/2020.",
            "Due (28/10/2026).",
            "Due **28/10/2026**.",
            "US style 10/28/2026 in prose.",
            "Meeting 28/10/2026\n\n---",
            "Meeting 28/10/2026\n***",
            "Meeting 28/10/2026\n- - -",
            "Meeting 28/10/2026\n    ===",
            "- Meeting 28/10/2026\n---",
            "- a\n  - Meeting 28/10/2026\n  ---",
            "> [!NOTE]\n> Meeting 28/10/2026\n---",
        ] {
            assert_eq!(rules(text), vec!["date"], "should flag: {text}");
        }
        for clean in [
            "| Due | 28/10/2026 |",
            "Due | 28/10/2026",
            "# Schedule 28/10/2026",
            "Meeting 28/10/2026\n==================",
            "Meeting 28/10/2026\n------------------",
            "Meeting 28/10/2026\n==",
            "Meeting 28/10/2026\n---   ",
            "Meeting 28/10/2026\n===\t ",
            "- Meeting 28/10/2026\n  ---",
            "> [!NOTE]\n> Meeting 28/10/2026\n> ---",
            "Quarterly review\n28/10/2026\n==========",
            "Use `28/10/2026` in the CSV.",
            "See https://example.com/28/10/2026/report.",
            "See bgr.com/2015/09/09/post/ for details.",
            "Read docs/28/10/2026/note.md or /28/10/2026.",
            "See docs/archive-28/10/2026 and version 28/10/2026.1.",
            "About 3/4 of the total, v1/2/3 and version 1.2.3.",
            "The path 2026/10/28 and date 31/02/2026.",
            "The field says '28/10/2026' on the form.",
            "Year 0999 is out: 28/10/0999.",
        ] {
            assert!(
                !rules(clean).contains(&"date"),
                "should not flag date: {clean}: {:?}",
                rules(clean)
            );
        }
    }

    #[test]
    fn weekday_follows_the_gregorian_calendar() {
        assert_eq!(weekday(2026, 10, 19), Some(1));
        assert_eq!(weekday(2000, 1, 1), Some(6));
        assert_eq!(weekday(1900, 3, 1), Some(4));
        assert_eq!(weekday(2024, 2, 29), Some(4));
        assert_eq!(weekday(2025, 2, 29), None);
        assert_eq!(weekday(2026, 13, 1), None);
        assert_eq!(
            rules("Use e.g. a token, i.e. the key."),
            vec!["latin", "latin"]
        );
        assert!(
            rules("Meet on 19 October 2026 at 9:30 am or 5 pm. It may 5 times fail.").is_empty()
        );
    }

    #[test]
    fn hyphenated_numbers_and_introductory_clauses_are_not_findings() {
        assert!(rules("We funded forty-five places.").is_empty());
        assert!(rules("If the tool is available, run it, and fix each finding.").is_empty());
    }

    #[test]
    fn flags_chat_tool_residue_but_not_markers_named_in_code() {
        assert_eq!(
            rules("See [the guide](https://example.com/?utm_source=chatgpt.com) now."),
            vec!["residue"]
        );
        assert_eq!(rules("Done\u{200b} today."), vec!["residue"]);
        assert_eq!(
            rules("Cited :contentReference[oaicite:0] here."),
            vec!["residue", "residue"]
        );
        assert!(rules("\u{feff}Scan for `oaicite` and `utm_source=` before sending.").is_empty());
    }

    #[test]
    fn flags_hidden_tag_runs_and_bidi_controls_but_not_subdivision_flags() {
        // 'ignore' spelt in tag characters: one finding for the run.
        let hidden: String = "ignore"
            .chars()
            .map(|c| char::from_u32(0xe0000 + c as u32).unwrap())
            .collect();
        let found = lint(&format!("Approve it.{hidden} Thanks."));
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].column, 12);
        assert_eq!(
            found[0].message,
            "6 hidden tag characters (U+E0000 to U+E007F)"
        );
        assert_eq!(
            rules("Total \u{202e}cba\u{202c} due."),
            vec!["residue", "residue"]
        );
        assert_eq!(
            rules("Name: \u{2067}abc\u{2069}."),
            vec!["residue", "residue"]
        );
        // England's flag, and the same flag carrying a longer hidden message.
        let england = "\u{1f3f4}\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f}";
        let scotland = "\u{1f3f4}\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e0074}\u{e007f}";
        assert!(rules(&format!("Go {england} or {scotland} today.")).is_empty());
        // A hidden word in the shape of a flag is still flagged, however short.
        for smuggled in [
            format!("\u{1f3f4}{hidden}\u{e007f}"),
            format!("\u{1f3f4}{hidden}{hidden}\u{e007f}"),
        ] {
            assert_eq!(rules(&format!("Go {smuggled} today.")), vec!["residue"]);
        }
        assert_eq!(rules("A lone \u{e007f} cancel tag."), vec!["residue"]);
    }

    #[test]
    fn reports_line_and_column() {
        let f = &lint("ok\nThe color.")[0];
        assert_eq!((f.line, f.column, f.rule.name()), (2, 5, "us-spelling"));
    }

    #[test]
    fn columns_hold_after_a_character_whose_lower_case_is_longer() {
        // 'İ' lower-cases to 2 characters.
        let columns = |text: &str| -> Vec<(usize, &'static str)> {
            lint(text)
                .iter()
                .map(|f| (f.column, f.rule.house().unwrap().name()))
                .collect()
        };
        assert_eq!(
            columns("\u{130} color, e.g. 9am."),
            [(3, "us-spelling"), (10, "latin"), (15, "time")]
        );
        assert_eq!(columns("\u{130} oaicite"), [(3, "residue")]);
    }

    #[test]
    fn a_fix_replaces_text_the_line_holds() {
        let fix = |text: &str| lint(text).into_iter().find_map(|f| f.fix);
        let wanted = |column, old: &str, new: &str| {
            Some(Fix {
                column,
                old: old.into(),
                new: new.into(),
            })
        };
        assert_eq!(fix("ok\n  The color."), wanted(7, "color", "colour"));
        assert_eq!(fix("Café E-MAILED."), wanted(6, "E-MAILED", "EMAILED"));
        assert_eq!(
            fix("Co-ordinators."),
            wanted(1, "Co-ordinators", "Coordinators")
        );
        // Columns on a wrapped line count from that line's start.
        assert_eq!(fix("The road\n   is five."), wanted(7, "five", "5"));
        assert_eq!(fix("No `color` here."), None);
    }

    #[test]
    fn a_paragraph_after_a_nested_item_keeps_its_fixes() {
        // CommonMark 5.2: after a blank line, a line sits in the deepest open item whose content
        // its indent reaches, so each pair of lines is one paragraph of an outer item.
        let fixes = |text: &str| -> Vec<String> {
            lint(text)
                .into_iter()
                .filter_map(|f| f.fix.map(|fix| fix.new))
                .collect()
        };
        assert_eq!(
            fixes("- a\n  - b\n    - c\n\n    We will organize the\n    colors soon.\n"),
            ["organise", "colours"]
        );
        assert_eq!(
            fixes("- Outer\n    - nested\n\n    Continuation\n    wraps the colors.\n"),
            ["colours"]
        );
    }

    #[test]
    fn finds_phrases_split_by_a_line_wrap() {
        let at = |text: &str| -> Vec<(usize, usize, &'static str)> {
            lint(text)
                .into_iter()
                .map(|f| (f.line, f.column, f.rule.house().unwrap().name()))
                .collect()
        };
        // Present day, present time: the wrap falls inside each phrase.
        assert_eq!(
            at("Present day, present time. Hope this\nhelps."),
            vec![(1, 28, "closer")]
        );
        assert_eq!(
            at("The logs, metrics,\n  and traces."),
            vec![(1, 18, "serial-comma")]
        );
        assert_eq!(
            at("Ship it\non\n\"Friday\"."),
            vec![(3, 1, "double-quotes")]
        );
        assert_eq!(at("A game\nchanger."), vec![(1, 3, "stock-phrase")]);
        // Blank lines, list items, headings, table rows and fences end a paragraph.
        for text in [
            "Hope this\n\nhelps.",
            "- logs, metrics\n- and traces",
            "# Hope this\nhelps",
            "Hope this\n# helps",
            "| logs, metrics |\n| and traces |",
            "Hope this\n```\nhelps\n```",
            // Hard breaks, thematic breaks, setext underlines and indented code too.
            "Hope this  \nhelps.",
            "Hope this\\\nhelps.",
            "Hope this\n***\nhelps.",
            "A heading\n=========\nhelps.",
            "A heading\n==\nhelps.",
            "Prose.\n\n    Hope this\n    helps.",
        ] {
            assert!(rules(text).is_empty(), "{text}: {:?}", rules(text));
        }
        // Indented code is still checked line by line, as before; list continuations,
        // nested or after a blank line, still join.
        assert_eq!(at("Prose.\n\n    color"), vec![(3, 5, "us-spelling")]);
        assert_eq!(at("- Hope this\n  helps."), vec![(1, 3, "closer")]);
        assert_eq!(
            at("- item\n\n    Hope this\n    helps."),
            vec![(3, 5, "closer")]
        );
        assert_eq!(
            at("- item\n  - Hope this\n    helps."),
            vec![(2, 5, "closer")]
        );
    }

    #[test]
    fn lints_a_paragraph_without_whitespace_in_linear_time() {
        // Each word once rescanned its whole whitespace-free token, so 8 times the text took
        // about 64 times as long. Linear time gives about 8 times; the fastest of 3 runs
        // keeps a busy machine from deciding the ratio.
        let fastest = |words: usize| {
            let text = "a,".repeat(words);
            (0..3)
                .map(|_| {
                    let start = std::time::Instant::now();
                    lint(&text);
                    start.elapsed()
                })
                .min()
                .unwrap()
        };
        let (small, large) = (fastest(2_500), fastest(20_000));
        assert!(
            large < small * 24,
            "8 times the words took {:.1} times as long ({small:?} to {large:?})",
            large.as_secs_f64() / small.as_secs_f64()
        );
    }

    #[test]
    fn each_rule_constructor_sets_its_kind() {
        let made = [
            rule("a", Confidence::High, SPELLING, "a"),
            advisory("b", Confidence::Medium, SPELLING, "b"),
            opt_in("c", Confidence::Low, "c"),
            opt_in_advisory("d", Confidence::High, SPELLING, "d"),
        ];
        let kinds: Vec<_> = made
            .iter()
            .map(|r| (r.name, r.advisory, r.opt_in, r.section, r.checks))
            .collect();
        assert_eq!(
            kinds,
            [
                ("a", false, false, SPELLING, "a"),
                ("b", true, false, SPELLING, "b"),
                ("c", false, true, None, "c"),
                ("d", true, true, SPELLING, "d"),
            ]
        );
        assert!(matches!(made[2].confidence, Confidence::Low));
    }

    #[test]
    fn a_rule_id_displays_as_its_name() {
        assert_eq!(RuleId::StackedHedge.to_string(), "stacked-hedge");
        assert_eq!(format!("{}", RuleId::UsSpelling), "us-spelling");
    }

    #[test]
    fn tag_attributes_take_spaced_unquoted_and_unfinished_values() {
        let end = |text: &str, open_at_end| {
            let chars: Vec<char> = text.chars().collect();
            tag_end(&chars, 0, open_at_end)
        };
        assert_eq!(end("<a href = \"x\">", false), Some(14));
        assert_eq!(end("<a b=c d>", false), Some(9));
        // An '=' with no value is not a tag.
        assert_eq!(end("<a b=>", false), None);
        // A tag still open where the text ends runs to the end only when asked to.
        assert_eq!(end("<a b= ", true), Some(6));
        assert_eq!(end("<a b= ", false), None);
        assert_eq!(end("<a b=\"x", true), Some(7));
        assert_eq!(end("<a b=\"x", false), None);
    }

    #[test]
    fn html_comments_close_on_standard_and_whatwg_bang_markers() {
        let end = |text: &str, open_at_end| {
            let chars: Vec<char> = text.chars().collect();
            tag_end(&chars, 0, open_at_end)
        };
        // Standard, abrupt-empty, empty and WHATWG `--!>` comment closers.
        assert_eq!(end("<!-->", false), Some(5));
        assert_eq!(end("<!--->", false), Some(6));
        assert_eq!(end("<!---->", false), Some(7));
        assert_eq!(end("<!----!>", false), Some(8));
        assert_eq!(end("<!-- note --!>", false), Some(14));
        assert_eq!(end("<!-- note -->", false), Some(13));
        // Earliest closer wins; HTML comments do not nest.
        assert_eq!(end("<!-- a --!> b -->", false), Some(11));
        assert_eq!(end("<!-- a --> b --!>", false), Some(10));
        assert_eq!(end("<!-- <!-- inner --!> tail", false), Some(20));
        assert_eq!(end("<!-- <!--!> tail", false), Some(11));
        // Under WHATWG §13.2.5.43–44, `<!--!>` and `<!---!>` do not close; only 4+ dashes do.
        for unclosed in [
            "<!--!>",
            "<!---!>",
            "<!-- unclosed",
            "<!-- unclosed --!",
            "<!-- -!>",
        ] {
            assert_eq!(end(unclosed, false), None, "{unclosed}");
            assert_eq!(end(unclosed, true), Some(unclosed.chars().count()));
        }
        assert_eq!(end("<!--!> color --!> tail", false), Some(17));
        assert_eq!(end("<!---!> color --> tail", false), Some(17));
        // Inline `--!>` masks commented words and leaves prose immediately after it visible.
        assert_eq!(
            rules("The <!-- color --!> flavor is sweet.\n"),
            ["us-spelling"]
        );
        assert_eq!(
            rules("The <!-- color --!>flavor is sweet.\n"),
            ["us-spelling"]
        );
        assert_eq!(
            rules("<!-- color --!> The flavor is sweet.\n"),
            ["us-spelling"]
        );
        assert_eq!(rules("<!-- color --!>flavor\n"), ["us-spelling"]);
        assert_eq!(rules("<!----!>The flavor is sweet.\n"), ["us-spelling"]);
        assert_eq!(rules("<!-->The flavor is sweet.\n"), ["us-spelling"]);
        assert_eq!(rules("<!--->The flavor is sweet.\n"), ["us-spelling"]);
        assert_eq!(rules("<!-- <!-- inner --!> The flavor.\n"), ["us-spelling"]);
        assert_eq!(rules("<!---!> color --!> The flavor.\n"), ["us-spelling"]);
        // Wrapped inline comments and standalone `--!>` comment lines, with LF and CRLF.
        assert_eq!(
            rules("See <!-- color\r\nmore color --!> the flavor.\r\n"),
            ["us-spelling"]
        );
        for clean in [
            "<!-- the color --!>\n",
            "<!-- the color --!>\r\n",
            "<!-- the color --!> <b>\n",
            "<!-- note --!>\n\n```\nThe color is red.\n\n```\n",
            "<!-- note --!>\r\n\r\n```\r\nThe color is red.\r\n\r\n```\r\n",
            "<!--\nnote\n--!>\n```\nThe color is red.\n\n```\n",
            "<!--\r\nnote\r\n--!>\r\n```\r\nThe color is red.\r\n\r\n```\r\n",
            "<!----!>\n```\nThe color is red.\n\n```\n",
        ] {
            assert!(lint(clean).is_empty(), "{clean:?}");
        }
        // Unclosed `<!--!>` / `<!---!>` stay open as HTML blocks (so fences inside do not open),
        // while a later `--!>` closes them.
        assert_eq!(
            rules("<!---!>\n```\nThe color is red.\n\n```\n"),
            ["us-spelling"]
        );
        assert!(lint("<!---!>\nstill open\n--!>\n```\nThe color is red.\n\n```\n").is_empty());
        // Opt-in reference-shape skips inside `--!>` comments and resumes after them.
        let refs = lint_all("<!-- ISBN 978-0-306-40615-8 --!>\n\nISBN 978-0-306-40615-8\n");
        assert_eq!(refs.len(), 1);
        assert_eq!((refs[0].line, refs[0].rule.name()), (3, "reference-shape"));
    }

    #[test]
    fn a_stacked_hedge_inside_a_longer_word_is_not_flagged() {
        assert_eq!(of(RuleId::StackedHedge, "It could possibly rain.").len(), 1);
        assert!(of(RuleId::StackedHedge, "Itcould possibly rain.").is_empty());
        assert!(of(RuleId::StackedHedge, "It could possiblyx rain.").is_empty());
    }

    #[test]
    fn flags_favoured_vocabulary_and_passes_literal_uses() {
        let found = |text: &str| -> Vec<String> {
            of(RuleId::AiVocabulary, text)
                .into_iter()
                .map(|(_, column, message)| format!("{column} {message}"))
                .collect()
        };
        assert!(RuleId::AiVocabulary.rule().advisory);
        assert_eq!(
            found("We delved into it. Let's unpack this. They navigate the complexities."),
            [
                "4 'delved' (advisory); say what happens in plain words",
                "26 'unpack this' (advisory); say what happens in plain words",
                "44 'navigate the complexities' (advisory); say what happens in plain words",
            ]
        );
        for flagged in [
            "Unpacking what it means takes time.",
            "Synergies follow.",
            "Take a holistic approach.",
            "Plan holistically.",
            "In an ever-changing landscape, plan.",
            "This signals a change in how clients pay.",
            "It underscores the need for care.",
            "Leveraging our network wins clients.",
            "The firm leans into its history.",
            "Foster a culture of care.",
            "The audit powerfully illustrates the gap.",
        ] {
            assert_eq!(found(flagged).len(), 1, "{flagged}");
        }
        for literal in [
            "Unpack the boxes and the archive.",
            "Cost synergies of $4 million.",
            "A holistic legal sphere.",
            "The dunes form an ever-changing landscape.",
            "When a child exits, this signals the handler.",
            "Python underscores the name.",
            "We leverage our balance sheet with a loan.",
            "Lean into the wind.",
            "A powerfully built horse.",
            "Undelved and delveless stay.",
            "Avoid 'delve' and `synergies` in reports.",
            "At 3.5 times EBITDA we leverage our position with $2.5 million of new debt.",
            "Goodwill reflects expected synergies from combining the two practices.",
            "The merger's synergies and the acquisition's synergies differ.",
            "Attach Delve to the running process.",
        ] {
            assert!(found(literal).is_empty(), "{literal}: {:?}", found(literal));
        }
    }

    #[test]
    fn flags_a_sentence_that_lists_negations() {
        let hobby = lint("Not a hobby, not a job, but a calling.");
        assert_eq!(hobby.len(), 1);
        assert_eq!(hobby[0].rule.name(), "staged-contrast");
        assert!(hobby[0].message.starts_with("negative listing"));
        let staged = lint("It's not a tool, it's a platform.");
        assert!(staged[0].message.starts_with("staged contrast"));
        assert_eq!(
            rules("We tried. Not a fee, or a levy, but a tax."),
            ["staged-contrast"]
        );
        for clean in [
            "Not only the fee, not the levy, rose.",
            "Not all members voted, but most paid.",
            "Not a fee, or a levy, either.",
            "Not surprisingly, the lessor, not the lessee, bears the repair cost.",
            "Not all members voted, not even the chair.",
            "- Not deductible, not depreciable: private use.",
            "Not many firms lodge early, or at all, but those that do avoid the penalty.",
            "Not everyone agrees, or even cares, but the rule stands.",
            "Not the first time, or the last, but it hurt.",
            "Not a question but a fact, or a myth.",
            "Not a question but a fact, not a guess.",
            "We did not stop, not once.",
        ] {
            assert!(rules(clean).is_empty(), "{clean}: {:?}", rules(clean));
        }
    }

    #[test]
    fn staged_contrast_requires_capital_not_at_sentence_start() {
        for clean in [
            "The outlay is capital, i.e. not deductible, not even over time, but added to the cost base.",
            "See s. 8-1, e.g. not a fee, or a levy, but a tax.",
        ] {
            assert!(
                of(RuleId::StagedContrast, clean).is_empty(),
                "{clean}: {:?}",
                of(RuleId::StagedContrast, clean)
            );
        }
        assert_eq!(
            of(
                RuleId::StagedContrast,
                "- Not a hobby, not a job, but a calling."
            )
            .len(),
            1
        );
        let after_non_ascii = of(
            RuleId::StagedContrast,
            "Caf\u{e9}. Not a hobby, not a job, but a calling.",
        );
        assert_eq!(after_non_ascii.len(), 1);
        assert_eq!(after_non_ascii[0].1, 7);
    }

    #[test]
    fn delve_name_exemption_flags_headings_list_items_and_non_names() {
        let found = |text: &str| of(RuleId::AiVocabulary, text);
        for flagged in [
            "## Let Us Delve Into The Details",
            "## Let Us Delve into the Details",
            "- ## Let Us Delve into the Details",
            "Let Us Delve Into The Details\n=============================",
            "Let Us Delve into the Details\n=============================",
            "a) Delve into the logs.",
            "(a) Delve into the logs.",
            "1) Delve into the logs.",
            "- **a)** Delve into the logs.",
            "- **a.** Delve into the logs.",
            "**a.** Delve into the logs.",
            "- [x] Delve into the logs.",
            "- [X] Delve into the logs.",
            "Step 1: Delve into the logs.",
            "- **Next:** Delve into the logs.",
            "WE DELVE INTO THE LOGS.",
            "We Delved into the details.",
            "**Let Us Delve Into The Details**",
            "(Delve) into the logs.",
        ] {
            assert_eq!(found(flagged).len(), 1, "{flagged}: {:?}", found(flagged));
        }
        for exempt in [
            "Attach Delve to the running process.",
            "Ready. Attach Delve to the running process.",
            "Run Delve on Linux.",
            "Use Microsoft Delve on Windows.",
            "Try Delve.",
            "a) Attach Delve to the running process.",
            "- [x] Attach Delve to the running process.",
            "- **a.** Attach Delve to the running process.",
            "## How to attach Delve to a running process",
            "## Attach Delve to a Go process",
            "## How to attach Delve to a Go process",
            "## Use Microsoft Delve to search files",
            "## Debug Go using Delve",
            "- ## Quick Start\n  Run Delve on Linux.",
            "`code` # Run Delve on Linux.",
            "Use Delve's breakpoints to pause execution.",
            "The debugger (Delve) attaches to Go processes.",
        ] {
            assert!(found(exempt).is_empty(), "{exempt}: {:?}", found(exempt));
        }
        assert_eq!(
            of(RuleId::Date, "- ## Quick Start\n  31/12/2026 was the date.").len(),
            1
        );
    }

    #[test]
    fn flags_transitions_opening_2_or_more_paragraphs() {
        assert!(RuleId::Signposting.rule().advisory);
        assert_eq!(
            of(
                RuleId::Signposting,
                "Moreover, it rained.\n\nIt cleared.\n\n- Furthermore, it snowed.\n\n1. Let\u{2019}s take a look at hail."
            ),
            [
                (
                    5,
                    3,
                    "'Furthermore,' opens this paragraph, and a transition opens the one on line 1 (advisory); cut each connector the order already shows".to_owned()
                ),
                (
                    7,
                    4,
                    "'Let\u{2019}s take a look at' opens this paragraph, and a transition opens the one on line 1 (advisory); cut each connector the order already shows".to_owned()
                ),
            ]
        );
        for clean in [
            "That said, it rained.\n\nThat said, it cleared.",
            "Moreover, it rained.\n\n> Furthermore, it snowed.\n\n```\nNotably, code.\n```",
            "Moreover, it rained, and moreover, it snowed.\n\nIt cleared. Furthermore, it hailed.",
            "Moreover, it rained.\n\n`Importantly`, it is code.",
            "\"Stop.\" Moreover, he left.\n\n\"Go.\" Furthermore, he ran.",
            "`cmd` Moreover, it ran.\n\n`arg` Furthermore, it stopped.",
            "Line one.  \nMoreover, line two.  \nFurthermore, line three.",
            "Line one.\\\nMoreover, line two.\\\nFurthermore, line three.",
            "> [!NOTE]\n> Line one.  \n> Moreover, line two.  \n> Furthermore, line three.",
        ] {
            assert!(of(RuleId::Signposting, clean).is_empty(), "{clean}");
        }
        // Headings, indented code, HTML blocks, fences, alert exits, blank lines and list items
        // after a hard break still start fresh paragraphs for signposting.
        for flagged in [
            "# Heading  \nMoreover, it rained.\n\nFurthermore, it snowed.",
            "Line one.  \n\nMoreover, it rained.\nLine two.  \n- Furthermore, it snowed.",
            "- item\n\n      code  \nMoreover, it rained.\n\nFurthermore, it snowed.",
            "- <div>\n  html  \nMoreover, it rained.\n\nFurthermore, it snowed.",
            "Line one.  \n```\ncode\n```\nMoreover, it rained.\n\nFurthermore, it snowed.",
            "> [!NOTE]\n> Line one.  \nMoreover, it rained.\n\nFurthermore, it snowed.",
        ] {
            assert_eq!(of(RuleId::Signposting, flagged).len(), 1, "{flagged:?}");
        }
    }

    #[test]
    fn masks_a_paragraph_of_unclosed_links_in_linear_time() {
        // Each `[` and `](` once scanned to the paragraph's end for its `]` or `)`, so 16 times
        // a paragraph of unclosed links took about 256 times as long. Linear time gives about
        // 16, under the 64 allowed, which leaves a slow runner 4 times headroom; each shape is
        // timed alone, so a fast shape cannot hide a slow one.
        let slow: Vec<_> = ["[a", "](a", "[a](b c ", "](a(", "[a](b "]
            .iter()
            .filter_map(|unit| {
                let fastest = |chars: usize| {
                    let text = unit.repeat(chars / unit.len());
                    (0..3)
                        .map(|_| {
                            let start = std::time::Instant::now();
                            prose_paragraphs(&text);
                            start.elapsed()
                        })
                        .min()
                        .unwrap()
                };
                let (small, large) = (fastest(16_000), fastest(256_000));
                (large >= small * 64).then_some((unit, small, large))
            })
            .collect();
        assert!(
            slow.is_empty(),
            "16 times the input took 64 times as long or more (shape, small, large): {slow:#?}"
        );
    }

    #[test]
    fn masks_only_the_links_commonmark_reads() {
        // A valid link's brackets and destination are markup; text that only looks like a link
        // stays prose for the rules to read.
        let masked = |text: &str| prose_paragraphs(text).concat();
        let gap = |n: usize| " ".repeat(n);
        assert_eq!(
            masked("See [a](b.md) now."),
            format!("See  a{}now.", gap(8))
        );
        assert_eq!(masked("See ![a](b.png)."), format!("See   a{}.", gap(8)));
        assert_eq!(masked("Read [docs](docs.md)."), format!("Read{}.", gap(16)));
        assert_eq!(masked("Your [name](see below)."), "Your [name](see below).");
        assert_eq!(masked("Use [a](<#b\nc>)."), "Use [a](<#b c>).");
        assert_eq!(
            masked("Use [a [b] c](d)."),
            format!("Use  a [b] c{}.", gap(4))
        );
    }

    #[test]
    fn an_escaped_bracket_or_a_bare_close_opens_no_link() {
        // The title after `\]` or a `](` with no `[` is prose, so `us-spelling` reads 'color'.
        let escaped = r"See \[note\](x (the color chart)).";
        assert_eq!(prose_paragraphs(escaped).concat(), escaped);
        assert!(
            rules(escaped).contains(&"us-spelling"),
            "{:?}",
            rules(escaped)
        );
        assert_eq!(
            prose_paragraphs("Then x](b.md) y.").concat(),
            "Then x](b.md) y."
        );
    }

    #[test]
    fn a_bracket_inside_a_code_span_opens_and_closes_no_link() {
        // Code spans bind tighter than link brackets (CommonMark 6.3).
        let masked = |text: &str| prose_paragraphs(text).concat();
        let gap = |n: usize| " ".repeat(n);
        assert_eq!(
            masked("Press [the `[` key](keys.md) now."),
            format!("Press  the{}key{}now.", gap(5), gap(11))
        );
        assert_eq!(masked("See [a `b](c)` d."), format!("See [a {} d.", gap(7)));
        // A double-backtick span is code to its closing run, so the link inside it is masked and
        // `us-spelling` never reads 'color'.
        assert_eq!(
            masked("Use ``[x](color.md)`` here."),
            format!("Use {} here.", gap(17))
        );
    }

    #[test]
    fn checks_acronym_definitions_in_linear_time() {
        // Each '(ACRONYM)' once read its whole paragraph back to the start, so 8 times the
        // definitions in one paragraph took about 64 times as long.
        let fastest = |repeats: usize| {
            let text = "The Bureau of Meteorology (BOM) reports. ".repeat(repeats);
            (0..3)
                .map(|_| {
                    let start = std::time::Instant::now();
                    lint(&text);
                    start.elapsed()
                })
                .min()
                .unwrap()
        };
        let (small, large) = (fastest(500), fastest(4_000));
        assert!(
            large < small * 24,
            "8 times the definitions took {:.1} times as long ({small:?} to {large:?})",
            large.as_secs_f64() / small.as_secs_f64()
        );
    }

    #[test]
    fn flags_unglossed_acronyms_only_when_opt_in_is_enabled() {
        let found = |text: &str| -> Vec<(usize, usize, String)> {
            lint_all(text)
                .into_iter()
                .filter(|f| f.rule == RuleId::UnglossedTerm)
                .map(|f| (f.line, f.column, f.message))
                .collect()
        };
        assert!(RuleId::UnglossedTerm.rule().advisory);
        assert!(RuleId::UnglossedTerm.rule().opt_in);
        // Default `lint` skips opt-in rules.
        assert!(lint("We reviewed the QBR.").is_empty());
        // Opt-in flags unfamiliar acronyms once at first use.
        let hits = found("We reviewed the QBR.\nThe QBRs passed.");
        assert_eq!(hits.len(), 1);
        assert_eq!((hits[0].0, hits[0].1), (1, 17));
        assert!(hits[0].2.contains("'QBR'"), "{}", hits[0].2);
        // Common allowlist, 2-letter acronyms, Roman numerals, code spans and all-caps runs pass.
        assert!(
            found("The API returns JSON over HTTPS via CLI, MCP and LSP for ATO GST.").is_empty()
        );
        assert!(found("AI and UI run in CI on OS.").is_empty());
        assert!(found("Part III covers `QBR`.").is_empty());
        assert!(found("Chapter XXII begins.").is_empty());
        assert!(found("DO NOT EDIT THIS FILE.").is_empty());
        // Pre-gloss `Full Name (ACR)` and post-gloss `ACR (Full Name)` both silence it.
        assert!(found("The Quarterly Business Review (QBR) ran. QBR actions followed.").is_empty());
        assert!(found("The QBR (Quarterly Business Review) ran. QBR actions followed.").is_empty());
        // Used before a `Full Name (ACR)` definition is owned by `acronym-before-definition`.
        let before_def = lint_all("The QBR ran.\nThe Quarterly Business Review (QBR) closed.");
        assert_eq!(before_def.len(), 1);
        assert_eq!(before_def[0].rule, RuleId::AcronymBeforeDefinition);
        // Used before a post-gloss `ACR (Full Name)` is flagged at first use.
        assert_eq!(
            found("The QBR ran.\nLater QBR (Quarterly Business Review) closed.").len(),
            1
        );
    }

    #[test]
    fn passes_australian_forms_explained_terms_and_shouted_words() {
        let found = |text: &str| -> Vec<String> {
            lint_all(text)
                .into_iter()
                .filter(|f| f.rule == RuleId::UnglossedTerm)
                .map(|f| f.message)
                .collect()
        };
        for clean in [
            // The Style Manual's own examples of forms needing no definition, and Australian
            // forms readers know.
            "BHP and the ACT agreed.",
            "The ABC, the CSIRO and the AFL and NRL reported. ANZAC forces landed in 1915.",
            // Repository files named in prose.
            "Read the README, the LICENSE and the NOTICE, then the TODO list.",
            // A phrase that names it.
            "The log format is called SARIF.",
            "The format, known as SARIF, is common.",
            "SARIF stands for Static Analysis Results Interchange Format.",
            "SARIF is short for Static Analysis Results Interchange Format.",
            "SLSA, short for Supply-chain Levels for Software Artifacts, is a framework.",
            // Ordinary words in capitals for emphasis, alone or inflected.
            "Do NOT change it. NOTE the date. It MUST pass and NEVER fail.",
            "The build FAILED, so it is MAINLY fine and still TESTING.",
            "DON'T merge it. It must ALWAYS pass.",
        ] {
            assert!(found(clean).is_empty(), "{clean}: {:?}", found(clean));
        }
        // A label in brackets, an acronym with a year, 'called' as an ordinary verb, and
        // capitals that are not a Roman numeral.
        for flagged in [
            "The fork is by Ayoub G. (QBR).",
            "The QBR (2026) ran.",
            "We called the QBR team.",
            "We called QBR yesterday.",
            "The committee reviewed the report, called QBR on Monday, and adjourned.",
            "We need an acronym for QBR.",
            "The report (QBR) was published.",
            "The minister called ASIC on Monday. ASIC has not replied.",
            "The report named ACCC as the lead.",
            "The NDIS means families pay less.",
            "Unemployment rose to 4.1 per cent (ABS). The ABS revised it.",
            "The car's CAN bus failed.",
            "The LCD panel failed.",
        ] {
            assert_eq!(found(flagged).len(), 1, "{flagged}");
        }
    }

    #[test]
    fn list_item_code_fences_open_after_headings_indented_code_and_breaks() {
        let spellings = |text: &str| -> Vec<usize> {
            lint(text)
                .into_iter()
                .filter(|f| f.rule == RuleId::UsSpelling)
                .map(|f| f.line)
                .collect()
        };
        for (text, expected) in [
            ("# Heading\n2. ```\n   The color.\n   ```\nThe flavor.\n", 5),
            ("## Heading\n- ~~~\n  The color.\n  ~~~\nThe flavor.\n", 5),
            (
                "    echo hi\n2. ~~~\n   The color.\n   ~~~\nThe flavor.\n",
                5,
            ),
            ("\techo hi\n2. ~~~\n   The color.\n   ~~~\nThe flavor.\n", 5),
            ("# Heading\n* ```\n  The color.\n  ```\nThe flavor.\n", 5),
            ("# Heading\n+ ~~~\n  The color.\n  ~~~\nThe flavor.\n", 5),
            (
                "# Heading\n10) ```\n    The color.\n    ```\nThe flavor.\n",
                5,
            ),
            ("  - ```\n    The color.\n    ```\nThe flavor.\n", 4),
            ("- - ```\n    The color.\n    ```\nThe flavor.\n", 4),
            ("-\t~~~\n\tThe color.\n\t~~~\nThe flavor.\n", 4),
            ("-\t```\n\tThe color.\n\n\t```\nThe flavor.\n", 5),
            (
                "A paragraph.\n1. ```\n   The color.\n   ```\nThe flavor.\n",
                5,
            ),
            ("A paragraph.\n- ~~~\n  The color.\n  ~~~\nThe flavor.\n", 5),
            (
                "# Heading\r\n2. ```\r\n   The color.\r\n   ```\r\nThe flavor.\r\n",
                5,
            ),
            (
                "- item\n\n      echo hi\n  2. ~~~\n     The color.\n     ~~~\n  The flavor.\n",
                7,
            ),
        ] {
            assert_eq!(spellings(text), [expected], "{text:?}");
        }
        assert!(rules("- **A:** x\n- **B:** y\n- ```\n  x\n  ```\n- **C:** z").is_empty());
        assert_eq!(
            rules("- **A:** x\n- **B:** y\n\n  ```\n  x\n  ```\n\n- **C:** z"),
            ["bold-label"]
        );
    }

    #[test]
    fn fenced_code_closing_matches_indent_length_char_and_container() {
        let spellings = |text: &str| -> Vec<usize> {
            lint(text)
                .into_iter()
                .filter(|f| f.rule == RuleId::UsSpelling)
                .map(|f| f.line)
                .collect()
        };
        for (text, expected) in [
            (
                "# Heading\n2. ```\n   The color.\n       ```\n   The behavior.\n      ```\nThe flavor.\n",
                7,
            ),
            (
                "  - ```\n    The color.\n        ```\n    The behavior.\n       ```\nThe flavor.\n",
                6,
            ),
            (
                "```\nThe color.\n    ```\nThe behavior.\n   ```  \t\nThe flavor.\n",
                6,
            ),
            (
                "````\nThe color.\n```\n   ```foo\n~~~~\n`````\nThe flavor.\n",
                7,
            ),
            (
                "# Heading\n2. ```\n   The color.\n\n   The behavior.\n   ```\nThe flavor.\n",
                7,
            ),
            ("# Heading\n2. ```\n   The color.\nThe flavor.\n", 4),
            (
                "- ```\n  The color.\n- ```\n  The behavior.\n  ```\nThe flavor.\n",
                6,
            ),
            ("> [!NOTE]\n> ```\n> The color.\nThe flavor.\n", 4),
            (
                "> [!NOTE]\n> - ```\n>   The color.\n>   ```\n> The flavor.\n",
                5,
            ),
            ("> [!NOTE]\n> - ```\n>   The color.\n> The flavor.\n", 4),
            ("# Heading\n2. ```\nThe flavor.\n", 3),
        ] {
            assert_eq!(spellings(text), [expected], "{text:?}");
        }
        let refs =
            lint_all("# Heading\n2. ```\n   <!-- not a comment\n   ```\nISBN 978-0-306-40615-8\n");
        assert_eq!(refs.len(), 1);
        assert_eq!((refs[0].line, refs[0].rule.name()), (5, "reference-shape"));
        assert!(lint_all("```\nx\n```\nNote <!-- ISBN 978-0-306-40615-8 --> here.\n").is_empty());
    }

    #[test]
    fn non_fence_list_and_prose_lines_do_not_falsely_open_fences() {
        let spellings = |text: &str| -> Vec<usize> {
            lint(text)
                .into_iter()
                .filter(|f| f.rule == RuleId::UsSpelling)
                .map(|f| f.line)
                .collect()
        };
        for (text, expected) in [
            ("A paragraph.\n2. ```\nThe color.\n", vec![3]),
            (
                "A paragraph.\n2. ```\n   The color.\n   ```\nThe flavor.\n",
                vec![3],
            ),
            ("# Heading\n- ```inline``` color\nThe flavor.\n", vec![2, 3]),
            ("# Heading\n-     ```\n  The color.\n", vec![3]),
            ("# Heading\n10)     ~~~\n        The color.\n", vec![3]),
            ("# Heading\n-\t  ```\n  The color.\n", vec![3]),
            ("# Heading\n-```\nThe color.\n", vec![3]),
            ("# Heading\n1 ```\n  The color.\n", vec![3]),
            ("# Heading\n. ```\n  The color.\n", vec![3]),
            ("# Heading\nx ```\n  The color.\n", vec![3]),
            ("# Heading\n1234567890. ```\nThe color.\n", vec![3]),
            ("    ```\nThe color.\n", vec![2]),
            ("# Heading\n- ~~not a fence~~\nThe color.\n", vec![3]),
            (
                "# Heading\n- ~~~info~~~ text\n  The color.\n  ~~~\nThe flavor.\n",
                vec![5],
            ),
            ("# Heading\n- text ```not a fence```\nThe color.\n", vec![3]),
            ("<div>\n- ```\n  The color.\n\nThe flavor.\n", vec![3, 5]),
        ] {
            assert_eq!(spellings(text), expected, "{text:?}");
        }
    }

    #[test]
    fn sentence_at_and_cached_scans_match_reference_semantics() {
        // Direct boundary checks kill <= vs < and < vs <= mutants in sentence_at and
        // sentence_ends_in_plain.
        assert_eq!(sentence_ends_in_plain("a. b!"), [(2, 2), (5, 5)]);
        let ends = [(4, 4), (9, 10)];
        let mut cursor = 0;
        assert_eq!(sentence_at(&[], 0, &mut cursor), 0);
        assert_eq!(sentence_at(&ends, 3, &mut cursor), 0);
        assert_eq!(sentence_at(&ends, 4, &mut cursor), 1);
        assert_eq!(sentence_at(&ends, 8, &mut cursor), 1);
        assert_eq!(sentence_at(&ends, 9, &mut cursor), 2);
        assert_eq!(sentence_at(&ends, 20, &mut cursor), 2);

        // Multiple spaces around dashes, consecutive dashes and trailing whitespace match
        // the original rescanning definition byte for byte.
        let ref_clause_dashes = |chars: &[char]| -> Vec<usize> {
            if chars.iter().find(|c| !c.is_whitespace()) == Some(&'|') {
                return Vec::new();
            }
            let word_before = |i: usize| {
                chars[..i]
                    .iter()
                    .rev()
                    .find(|c| !c.is_whitespace())
                    .is_some_and(|&c| {
                        c.is_alphanumeric() || matches!(c, ')' | '\'' | '\u{2019}' | '%')
                    })
            };
            let word_after = |i: usize| {
                chars[i..]
                    .iter()
                    .find(|c| !c.is_whitespace())
                    .is_some_and(|&c| {
                        c.is_alphanumeric() || matches!(c, '(' | '\'' | '\u{2018}' | '$')
                    })
            };
            let mut found = Vec::new();
            let mut i = 0;
            while i < chars.len() {
                let width = if chars[i..].starts_with(&['-', '-']) {
                    2
                } else {
                    1
                };
                let dash = match chars[i] {
                    '\u{2014}' => word_before(i),
                    '\u{2013}' | '-' => {
                        i > 0
                            && chars[i - 1].is_whitespace()
                            && chars.get(i + width).is_some_and(|c| c.is_whitespace())
                            && word_before(i)
                            && word_after(i + width)
                    }
                    _ => false,
                };
                if dash {
                    found.push(i);
                }
                i += width;
            }
            found
        };
        for sample in [
            "",
            "| a - b |",
            "a  -  b. c  -  d.",
            "a - - b",
            "a  --  b",
            "a  \u{2013}  b",
            "a  \u{2014}  b",
            "a  -   ",
            "a- b",
            " - b",
            "a --- b",
            "(a)  -  'b' and 5%  \u{2013}  $2",
        ] {
            let chars: Vec<char> = sample.chars().collect();
            assert_eq!(
                clause_dashes(&chars),
                ref_clause_dashes(&chars),
                "{sample:?}"
            );
        }

        // Literal-guard caching handles repeated hits inside one sentence (both literal and
        // non-literal) and invalidates when moving to the next sentence.
        let ai_found = |text: &str| {
            of(RuleId::AiVocabulary, text)
                .into_iter()
                .map(|(_, col, msg)| (col, msg))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            ai_found(
                "Synergies grow and synergies compound. Cost synergies stay. Synergies return."
            ),
            [
                (
                    1,
                    "'synergies' (advisory); say what happens in plain words".to_owned()
                ),
                (
                    20,
                    "'synergies' (advisory); say what happens in plain words".to_owned()
                ),
                (
                    61,
                    "'synergies' (advisory); say what happens in plain words".to_owned()
                ),
            ]
        );
        // UTF-8 prefix before repeated matches keeps incremental columns exact across rules.
        let utf8 = "\u{130} feel free to ask and feel free to ask. Circle back and circle back. Could possibly and could possibly. Open-source and open-source.";
        let got = lint(utf8);
        let cols_for = |rule: RuleId| -> Vec<usize> {
            got.iter()
                .filter(|f| f.rule == rule)
                .map(|f| f.column)
                .collect()
        };
        assert_eq!(cols_for(RuleId::Closer), [3, 24]);
        assert_eq!(cols_for(RuleId::StockPhrase), [42, 58]);
        assert_eq!(cols_for(RuleId::StackedHedge), [71, 90]);
        assert_eq!(cols_for(RuleId::Hyphen), [106, 122]);
    }
}
