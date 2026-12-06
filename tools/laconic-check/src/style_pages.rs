// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! The Australian Government Style Manual sections behind the mapped rules, for the rule
//! reference. The repository links to a page and names its section; it does not copy the text.
//! Read from the live pages on 6 December 2026.
//!
//! A rule missing here has no Style Manual basis: the AI-tell and link rules, `weekday` (the
//! Style Manual does not state it) and `word-choice` (the house rule writes 'whilst' and
//! 'amongst'; the Style Manual's word list prefers 'while' and 'among').

/// Where every cited page lives.
pub const HOST: &str = "https://www.stylemanual.gov.au/grammar-punctuation-and-conventions/";

/// A Style Manual page: its title and its path under `HOST`.
pub struct Page {
    pub title: &'static str,
    pub path: &'static str,
}

impl Page {
    /// The page's address on stylemanual.gov.au.
    pub fn url(&self) -> String {
        format!("{HOST}{}", self.path)
    }
}

const SPELLING: Page = Page {
    title: "Spelling",
    path: "spelling",
};
const PERCENTAGES: Page = Page {
    title: "Percentages",
    path: "numbers-and-measurements/percentages",
};
const CURRENCY: Page = Page {
    title: "Currency",
    path: "numbers-and-measurements/currency",
};
const QUOTES: Page = Page {
    title: "Quotation marks",
    path: "punctuation/quotation-marks",
};
const COMMAS: Page = Page {
    title: "Commas",
    path: "punctuation/commas",
};
const DASHES: Page = Page {
    title: "Dashes",
    path: "punctuation/dashes",
};
const HYPHENS: Page = Page {
    title: "Hyphens",
    path: "punctuation/hyphens",
};
const NUMERALS: Page = Page {
    title: "Choosing numerals or words",
    path: "numbers-and-measurements/choosing-numerals-or-words",
};
const DATES: Page = Page {
    title: "Dates and time",
    path: "numbers-and-measurements/dates-and-time",
};
const LATIN: Page = Page {
    title: "Latin shortened forms",
    path: "shortened-words-and-phrases/latin-shortened-forms",
};
const ACRONYMS: Page = Page {
    title: "Acronyms and initialisms",
    path: "shortened-words-and-phrases/acronyms-and-initialisms",
};

/// Rule name, page and the section heading on it, in the order of the rule reference.
pub const STYLE_PAGES: &[(&str, &Page, &str)] = &[
    (
        "us-spelling",
        &SPELLING,
        "Dictionaries describe language usages",
    ),
    (
        "us-spelling",
        &PERCENTAGES,
        "Use the correct form of the noun (percentage)",
    ),
    (
        "double-quotes",
        &QUOTES,
        "Quote direct speech in single quote marks",
    ),
    (
        "symbol-space",
        &PERCENTAGES,
        "Use numerals with the percentage sign",
    ),
    (
        "symbol-space",
        &CURRENCY,
        "Quantify an amount of money with a symbol and numeral",
    ),
    (
        "serial-comma",
        &COMMAS,
        "Separate items in lists of nouns or adjectives with commas",
    ),
    (
        "serial-comma",
        &COMMAS,
        "Restrict the use of the Oxford comma",
    ),
    ("em-dash", &DASHES, "Em dash"),
    (
        "clause-dashes",
        &DASHES,
        "Space en dashes in sentences to set off non-essential information",
    ),
    (
        "hyphen",
        &HYPHENS,
        "Hyphenate some but not all compound words",
    ),
    (
        "hyphen-consistency",
        &HYPHENS,
        "Follow hyphenation rules in the dictionary your organisation uses",
    ),
    (
        "number-word",
        &NUMERALS,
        "Use numerals for 2 and above in text",
    ),
    (
        "date",
        &DATES,
        "Combine numerals and words for dates in body text",
    ),
    ("date", &DATES, "Don’t use an apostrophe for decades"),
    ("time", &DATES, "Use numerals for times of day"),
    (
        "latin",
        &LATIN,
        "Avoid using Latin shortened forms in most content",
    ),
    (
        "acronym-before-definition",
        &ACRONYMS,
        "Spell out most acronyms on first use",
    ),
    (
        "unglossed-term",
        &ACRONYMS,
        "Explain acronyms and initialisms to all users",
    ),
];

/// The mapped rules that are the project's own choice rather than what the cited section
/// states: the Style Manual allows em dashes under another style, sets no count for clause
/// dashes and leaves hyphenation to the organisation's dictionary.
pub const DERIVED: &[&str] = &["em-dash", "clause-dashes", "hyphen-consistency"];

/// How a rule relates to the Style Manual sections cited for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    /// The cited section states the rule.
    Direct,
    /// The rule is derived house style; the cited section is background.
    Derived,
}

impl Relation {
    /// The value of the SARIF `sourceRelation` property.
    pub fn as_str(self) -> &'static str {
        match self {
            Relation::Direct => "direct",
            Relation::Derived => "derived",
        }
    }

    /// The relation in words, for help text and the rule reference.
    pub fn label(self) -> &'static str {
        match self {
            Relation::Direct => "direct: the section states the rule",
            Relation::Derived => "derived house style: the section is background",
        }
    }
}

/// How a rule relates to its Style Manual sections, or `None` when it has no Style Manual basis.
pub fn relation(rule: &str) -> Option<Relation> {
    style_pages(rule).next()?;
    Some(if DERIVED.contains(&rule) {
        Relation::Derived
    } else {
        Relation::Direct
    })
}

/// The page and section pairs for a rule; none when it has no Style Manual basis.
pub fn style_pages<'a>(rule: &'a str) -> impl Iterator<Item = (&'static Page, &'static str)> + 'a {
    STYLE_PAGES
        .iter()
        .filter(move |(name, _, _)| *name == rule)
        .map(|&(_, page, heading)| (page, heading))
}

/// The sections for a rule as plain text for a tool that shows help, or `None` when it has no
/// Style Manual basis.
pub fn citation(rule: &str) -> Option<String> {
    let relation = relation(rule)?;
    let cited: Vec<String> = style_pages(rule)
        .map(|(page, heading)| format!("{}: {heading} ({})", page.title, page.url()))
        .collect();
    Some(format!(
        "Style Manual ({}): {}.",
        relation.label(),
        cited.join("; ")
    ))
}
