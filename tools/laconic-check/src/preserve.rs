// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Protected items an edit must keep: numbers, quantities, dated months, day names, inline code,
//! URLs, quotations and the words that carry negation, modality, certainty, condition, order and
//! scope. Reports what the original had and the edit lost, and what the edit added. A
//! clean result does not prove the meaning survived; it only rules out these losses. An
//! addition is a reason to check the edit invented nothing, not proof that it did.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::OnceLock;

mod changed;
mod reversal;

pub use changed::changed;

const MEANING_WORDS: &[&str] = &[
    "not",
    "never",
    "no",
    "none",
    "nothing",
    "nor",
    "neither",
    "without",
    "must",
    "may",
    "only",
    "except",
    "unless",
    "some",
    "all",
    "any",
    "every",
    "most",
    "should",
    "might",
    "can",
    "could",
    "always",
    "will",
    "shall",
    "if",
    "until",
    "because",
    "before",
    "after",
    "likely",
    "probably",
    "possibly",
    "perhaps",
    "usually",
    "generally",
    "often",
    "sometimes",
    "approximately",
    "roughly",
];

/// Meaning words whose loss `report` lists to check under `--loose`, without failing: frequency,
/// quantifiers, ability, 'should', prediction, cause and hedges. A heavy paraphrase often drops
/// one without changing a fact, but a lost hedge can turn a qualified claim into a categorical
/// one, so the default fails on them. Negation, conditions, 'only', 'every', order, 'must',
/// 'shall', 'may', 'might', 'could' and bounds fail either way.
const CHECK_WORDS: &[&str] = &[
    "some",
    "all",
    "any",
    "most",
    "should",
    "can",
    "always",
    "will",
    "because",
    "likely",
    "probably",
    "possibly",
    "perhaps",
    "usually",
    "generally",
    "often",
    "sometimes",
    "approximately",
    "roughly",
];

/// Bounds and comparisons; `N` matches a number, so 'over the weekend' is not a bound.
const MEANING_PHRASES: &[&str] = &[
    "up to",
    "at least",
    "at most",
    "more than",
    "less than",
    "fewer than",
    "over N",
    "under N",
    "about N",
    "nearly N",
    "almost N",
    "subject to",
];

/// Attached or following words that give a number its size or unit, with the form a
/// quantity reports. Upper-case `M` is million and lower-case `m` is metres, SI prefixes
/// (`mHz`/`MHz`, `mW`/`MW`, `mWh`/`MWh`, `mV`, `mA`), bit-vs-byte symbols (`Kb`/`KB`..`Pb`/`PB`,
/// `Kib`/`KiB`..`Pib`/`PiB`, `bps`/`Bps`..`Tbps`/`TBps`), `g`, `L` and `ms` match case-sensitively;
/// every other spelling matches in any case.
const QUANTITY_WORDS: &[(&[&str], &str)] = &[
    (&["k", "thousand"], "thousand"),
    (&["mn", "million", "millions"], "million"),
    (&["b", "bn", "billion", "billions"], "billion"),
    (&["trillion", "trillions"], "trillion"),
    (
        &[
            "km",
            "kms",
            "kilometre",
            "kilometres",
            "kilometer",
            "kilometers",
        ],
        "km",
    ),
    (&["metre", "metres", "meter", "meters"], "m"),
    (&["cm", "centimetre", "centimetres"], "cm"),
    (&["mm", "millimetre", "millimetres"], "mm"),
    (&["mile", "miles"], "mile"),
    (&["kg", "kgs", "kilogram", "kilograms"], "kg"),
    (&["tonne", "tonnes"], "tonne"),
    (&["lb", "lbs", "pound", "pounds"], "lb"),
    (&["mg", "milligram", "milligrams"], "mg"),
    (&["gram", "grams"], "g"),
    (
        &[
            "ml",
            "millilitre",
            "millilitres",
            "milliliter",
            "milliliters",
        ],
        "mL",
    ),
    (&["litre", "litres", "liter", "liters"], "L"),
    (&["°c", "celsius"], "°C"),
    (&["°f", "fahrenheit"], "°F"),
    (&["hour", "hours", "hr", "hrs"], "hour"),
    (&["minute", "minutes", "min", "mins"], "minute"),
    (&["second", "seconds", "sec", "secs"], "second"),
    (&["millisecond", "milliseconds"], "ms"),
    (&["ns", "nanosecond", "nanoseconds"], "ns"),
    (&["µs", "μs", "microsecond", "microseconds"], "µs"),
    (&["day", "days"], "day"),
    (&["week", "weeks"], "week"),
    (&["month", "months"], "month"),
    (&["year", "years"], "year"),
    (&["kb", "kilobyte", "kilobytes"], "KB"),
    (&["mb", "megabyte", "megabytes"], "MB"),
    (&["gb", "gigabyte", "gigabytes"], "GB"),
    (&["tb", "terabyte", "terabytes"], "TB"),
    (&["pb", "petabyte", "petabytes"], "PB"),
    (&["kibibyte", "kibibytes"], "KiB"),
    (&["mebibyte", "mebibytes"], "MiB"),
    (&["gibibyte", "gibibytes"], "GiB"),
    (&["tebibyte", "tebibytes"], "TiB"),
    (&["pebibyte", "pebibytes"], "PiB"),
    (&["kibibit", "kibibits"], "Kib"),
    (&["mebibit", "mebibits"], "Mib"),
    (&["gibibit", "gibibits"], "Gib"),
    (&["tebibit", "tebibits"], "Tib"),
    (&["pebibit", "pebibits"], "Pib"),
    (&["kilobit", "kilobits"], "Kb"),
    (&["megabit", "megabits"], "Mb"),
    (&["gigabit", "gigabits"], "Gb"),
    (&["terabit", "terabits"], "Tb"),
    (&["petabit", "petabits"], "Pb"),
    (&["hz", "hertz"], "Hz"),
    (&["khz", "kilohertz"], "kHz"),
    (&["megahertz"], "MHz"),
    (&["millihertz"], "mHz"),
    (&["ghz", "gigahertz"], "GHz"),
    (&["kw", "kilowatt", "kilowatts"], "kW"),
    (&["megawatt", "megawatts"], "MW"),
    (&["milliwatt", "milliwatts"], "mW"),
    (&["kwh", "kilowatt-hour", "kilowatt-hours"], "kWh"),
    (&["megawatt-hour", "megawatt-hours"], "MWh"),
    (&["milliwatt-hour", "milliwatt-hours"], "mWh"),
    (&["millivolt", "millivolts"], "mV"),
    (
        &["milliamp", "milliamps", "milliampere", "milliamperes"],
        "mA",
    ),
    (&["px", "pixel", "pixels"], "px"),
    (&["dpi"], "dpi"),
    (&["fps"], "fps"),
];

const MONTHS: &[(&[&str], &str)] = &[
    (&["January", "Jan"], "January"),
    (&["February", "Feb"], "February"),
    (&["March", "Mar"], "March"),
    (&["April", "Apr"], "April"),
    (&["May"], "May"),
    (&["June", "Jun"], "June"),
    (&["July", "Jul"], "July"),
    (&["August", "Aug"], "August"),
    (&["September", "Sept", "Sep"], "September"),
    (&["October", "Oct"], "October"),
    (&["November", "Nov"], "November"),
    (&["December", "Dec"], "December"),
];

/// Day names, capitalised as written, with their plurals: 'on Sundays' keeps Sunday.
const WEEKDAYS: &[&str] = &[
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// Capitalised words that are not part of a name, so 'May I' and 'The Board' read right.
const NOT_NAME_WORDS: &[&str] = &[
    "A", "An", "And", "As", "At", "But", "By", "For", "From", "He", "Her", "His", "I", "If", "In",
    "It", "Its", "My", "No", "Not", "Of", "On", "Or", "Our", "She", "So", "The", "Their", "These",
    "They", "This", "Those", "To", "We", "When", "With", "You", "Your",
];

/// Number words count as their numerals, so 'three' to '3' is not a change.
/// 'one' is left out because it is also a pronoun. shortcut: compounds such as
/// 'twenty-five' read as 20 and 5; spell out a parser if edits hit them.
const NUMBER_WORDS: &[(&str, &str)] = &[
    ("two", "2"),
    ("three", "3"),
    ("four", "4"),
    ("five", "5"),
    ("six", "6"),
    ("seven", "7"),
    ("eight", "8"),
    ("nine", "9"),
    ("ten", "10"),
    ("eleven", "11"),
    ("twelve", "12"),
    ("thirteen", "13"),
    ("fourteen", "14"),
    ("fifteen", "15"),
    ("sixteen", "16"),
    ("seventeen", "17"),
    ("eighteen", "18"),
    ("nineteen", "19"),
    ("twenty", "20"),
    ("thirty", "30"),
    ("forty", "40"),
    ("fifty", "50"),
    ("sixty", "60"),
    ("seventy", "70"),
    ("eighty", "80"),
    ("ninety", "90"),
];

/// Capitalised names in the original that the edit no longer contains. Advisory only:
/// capitals also mark titles, so a hit is a reason to look. Headings and bold labels are
/// skipped, and a run of more than 3 words reads as a title. shortcut: a lone 'Priya' is
/// not seen; catching it needs a sentence splitter.
pub fn names(original: &str, edited: &str) -> Vec<String> {
    names_from_runs(name_runs(original), &prose(edited))
}

fn names_from_runs(candidates: Vec<String>, edited_prose: &str) -> Vec<String> {
    let candidates = dedup(candidates);
    if candidates.is_empty() {
        return candidates;
    }
    let kept = word_runs(&edited_prose.replace('*', ""));
    candidates
        .into_iter()
        .filter(|name| !kept.contains(name))
        .collect()
}

/// Ignore trailing numeric notes when locating the end of a name or styled label.
fn without_notes(mut token: &str) -> &str {
    while let Some((before, note)) = token.strip_suffix(')').and_then(|s| s.rsplit_once('('))
        && !note.is_empty()
        && note.bytes().all(|b| b.is_ascii_digit())
    {
        token = before;
    }
    token
}

/// Strip paired emphasis around a whole qualifier, retaining literal punctuation.
fn qualifier_text(mut value: &str) -> &str {
    while let Some(mark @ ('*' | '_')) = value.chars().next()
        && let Some(inner) = value[1..].strip_suffix(mark)
    {
        value = inner;
    }
    value
}

/// Keep a single parenthesised word attached to a name, including its closing mark.
fn name_word(token: &str) -> Cow<'_, str> {
    if let Some((base, tail)) = token.split_once('(')
        && let stem = base.trim_end_matches(['*', '_'])
        && stem.ends_with(char::is_alphanumeric)
        && let Some((raw, rest)) = tail.split_once(')')
        && let value = qualifier_text(raw)
        && !value.eq_ignore_ascii_case("s")
        && value.chars().any(char::is_alphabetic)
        && value.chars().all(char::is_alphanumeric)
    {
        let suffix = rest.trim_start_matches(['*', '_']);
        let marks = suffix
            .strip_prefix("'s")
            .or_else(|| suffix.strip_prefix("\u{2019}s"))
            .unwrap_or(suffix)
            .trim_end_matches(|c: char| !c.is_alphanumeric() && c != ')');
        if marks
            .split(['*', '_'])
            .all(|s| !without_notes(s).contains(char::is_alphanumeric))
        {
            return if value == raw && stem == base {
                token.strip_suffix(rest).unwrap_or(token).into()
            } else {
                format!("{stem}({value})").into()
            };
        }
    }
    token
        .trim_end_matches(|c: char| !c.is_alphanumeric())
        .into()
}

/// Every run of 2 or 3 words in `text` as a name in it would read, so looking up a name
/// takes constant time: the first word without opening marks, as in '(Priya', and the last
/// without closing marks or what follows a mark inside it, as in 'Nair's' and 'Nair-Smith'.
/// A run does not span a word that ends in a mark, such as 'Priya,'.
fn word_runs(text: &str) -> HashSet<String> {
    fn initial(word: &str) -> Option<&str> {
        let word = word.trim_start_matches(|c: char| !c.is_alphanumeric());
        word.starts_with(char::is_uppercase).then_some(word)
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut runs = HashSet::new();
    for (i, last) in words.iter().enumerate() {
        let normalized = name_word(last.trim_start_matches(['*', '_']));
        let whole = normalized.as_ref();
        let stem = &whole[..whole
            .find(|c: char| !c.is_alphanumeric())
            .unwrap_or(whole.len())];
        let possessive = whole
            .strip_suffix("'s")
            .or_else(|| whole.strip_suffix("\u{2019}s"))
            .unwrap_or(whole);
        // A new qualifier still keeps the original stem. Losing one drops the qualified name.
        let lasts = [whole, stem, possessive];
        if let [.., word] = &words[..i]
            && let Some(first) = initial(word)
        {
            runs.extend(lasts.map(|end| format!("{first} {end}")));
        }
        if let [.., word, middle] = &words[..i]
            && let Some(first) = initial(word)
        {
            runs.extend(lasts.map(|end| format!("{first} {middle} {end}")));
        }
    }
    runs
}

/// Runs of 2 or 3 capitalised words outside headings and bold labels.
fn name_runs(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let is_label = |line: &&str| {
        let line = line.trim_start();
        line.starts_with('#') || line.starts_with("**") || line.starts_with("- **")
    };
    for line in text.lines().filter(|line| !is_label(line)) {
        let owned_prose;
        let line = if line.contains('`') || line.contains("http") {
            owned_prose = prose(line);
            owned_prose.as_str()
        } else {
            line
        };
        let mut run: Vec<Cow<'_, str>> = Vec::new();
        let mut tokens = line.split_whitespace().peekable();
        while let Some(token) = tokens.next() {
            let word = name_word(token.trim_start_matches(|c: char| !c.is_alphanumeric()));
            let capital =
                word.starts_with(char::is_uppercase) && !NOT_NAME_WORDS.contains(&word.as_ref());
            if capital {
                run.push(word);
            }
            let closes = token.ends_with(|c: char| !c.is_alphanumeric() && c != '*');
            if !capital || closes || tokens.peek().is_none() {
                if (2..=3).contains(&run.len()) {
                    out.push(run.join(" "));
                }
                run.clear();
            }
        }
    }
    out
}

/// What `preserve` reports, as the CLI prints it.
pub struct Report {
    /// A line for each item the edit dropped, then each it changed in place, each it added and
    /// each name to check, after a clean line when nothing was dropped or changed, and last the
    /// change in length.
    pub lines: Vec<String>,
    /// The edit dropped a protected item or changed one in place, which fails by default.
    pub dropped: bool,
    /// The edit added a protected item, which fails only under `--strict`.
    pub added: bool,
}

/// `loose` is `--loose`: a lost word of `CHECK_WORDS` is listed to check, as a lost name is, and
/// does not fail. A swap such as 'all' to 'some' also adds a word, which `--strict` fails on.
pub fn report(original: &str, edited: &str, loose: bool) -> Report {
    let orig = Extracted::new(original);
    let edit = Extracted::new(edited);
    let mut missing = missing_extracted(&orig, &edit);
    let mut loosened = Vec::new();
    if loose && let Some(words) = missing.remove("meaning word") {
        let (check, fail): (Vec<String>, Vec<String>) =
            words.into_iter().partition(|item| to_check(item));
        loosened = check;
        if !fail.is_empty() {
            missing.insert("meaning word", fail);
        }
    }
    let added = added_extracted(&orig, &edit);
    let mut changed = changed_extracted(&orig, &edit);
    // Under `--loose` a narrowed quantifier is listed to check, as a lost one is.
    let narrowed = if loose {
        changed.remove("quantifier").unwrap_or_default()
    } else {
        Vec::new()
    };
    let mut lines = Vec::new();
    if missing.is_empty() && changed.is_empty() {
        lines.push("No tracked items dropped; meaning not checked.".to_string());
    }
    for (kind, items) in &missing {
        lines.extend(items.iter().map(|item| format!("dropped {kind}: {item}")));
    }
    for (kind, items) in &changed {
        lines.extend(items.iter().map(|item| format!("changed {kind}: {item}")));
    }
    for (kind, items) in &added {
        lines.extend(items.iter().map(|item| format!("added {kind}: {item}")));
    }
    lines.extend(
        loosened
            .iter()
            .map(|item| format!("check meaning word: {item}")),
    );
    lines.extend(
        narrowed
            .iter()
            .map(|item| format!("check quantifier: {item}")),
    );
    // Like a lost name, a possible reversal is advice and never fails.
    lines.extend(
        reversal::reversals(&orig.prose_no_code, &edit.prose_no_code)
            .into_iter()
            .map(|item| format!("check reversal: {item}")),
    );
    let orig_prose = strip_urls(&orig.prose_no_code);
    let edit_prose = strip_urls(&edit.prose_no_code);
    lines.extend(
        names_from_runs(orig.name_runs, &edit_prose)
            .into_iter()
            .map(|name| format!("check name: {name}")),
    );
    // A name only the edit has may be invented; like a lost name, it never fails.
    lines.extend(
        names_from_runs(edit.name_runs, &orig_prose)
            .into_iter()
            .map(|name| format!("check added name: {name}")),
    );
    lines.push(length(original, edited));
    Report {
        lines,
        dropped: !missing.is_empty() || !changed.is_empty(),
        added: !added.is_empty(),
    }
}

/// Whether a meaning-word item, such as `'can' (5 before, 4 after)`, names a word of `CHECK_WORDS`.
fn to_check(item: &str) -> bool {
    meaning_word_name(item).is_some_and(|word| CHECK_WORDS.contains(&word))
}

/// The edit's length in whitespace-separated words against the original's, as a rounded
/// share of it.
fn length(original: &str, edited: &str) -> String {
    let (before, after) = (
        original.split_whitespace().count(),
        edited.split_whitespace().count(),
    );
    if before == 0 {
        return format!("length: 0 to {after} words");
    }
    let share = share(before, after);
    format!("length: {before} to {after} words ({share}% of the original)")
}

/// `after` as a percentage of a non-zero `before`, rounded half up; u128 keeps any count
/// from overflowing, including on 32-bit targets.
fn share(before: usize, after: usize) -> u128 {
    let (before, after) = (before as u128, after as u128);
    (after * 100 + before / 2) / before
}

const MEANING_COUNT: usize = MEANING_WORDS.len() + MEANING_PHRASES.len();

struct MeaningIndex {
    words: HashMap<&'static str, usize>,
    phrases: HashMap<(&'static str, &'static str), usize>,
}

/// Pre-extracted protected items for one text, reused across `missing`, `added` and `diff` hunks.
pub(crate) struct Extracted<'a> {
    text: &'a str,
    pub(crate) prose_no_code: String,
    pub(crate) code_ranges: Vec<(usize, usize)>,
    has_unmatched_backticks: bool,
    raw_numbers: Vec<String>,
    pound_amounts: HashSet<String>,
    raw_quantities: Vec<String>,
    months: Vec<String>,
    weekdays: Vec<String>,
    code_spans: Vec<String>,
    urls: Vec<String>,
    quotations: Vec<String>,
    name_runs: Vec<String>,
    meaning_counts: [usize; MEANING_COUNT],
    not_modal_may: usize,
    not_modal_will: usize,
}

impl<'a> Extracted<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        Self::new_with_pounds(text, None)
    }

    pub(crate) fn new_with_pounds(text: &'a str, fixed_pounds: Option<&HashSet<String>>) -> Self {
        let (code_spans, code_ranges, has_unmatched_backticks, prose_no_code) =
            split_code_with_meta(text);
        let prose_text = strip_urls(&prose_no_code);
        let empty = HashSet::new();
        let pounds = fixed_pounds.unwrap_or(&empty);
        let raw_numbers = numbers_with_prose(text, &prose_text, pounds);
        let pound_amounts = match fixed_pounds {
            Some(p) => p.clone(),
            None => raw_numbers
                .iter()
                .filter(|n| n.contains('£'))
                .map(|n| unsigned(n))
                .collect(),
        };
        let raw_quantities = quantities_from_prose(&prose_text, pounds);
        let months = months_from_prose(&prose_text);
        let runs = name_runs(text);
        let not_modal_may = not_modal_from(&months, &runs, "may");
        let not_modal_will = not_modal_from(&months, &runs, "will");
        let meaning_tokens = meaning_tokens_from_prose(&prose_text);
        Self {
            text,
            quotations: quotations_from_outside(&prose_no_code),
            prose_no_code,
            code_ranges,
            has_unmatched_backticks,
            raw_numbers,
            pound_amounts,
            raw_quantities,
            months,
            weekdays: weekdays_from_prose(&prose_text),
            code_spans,
            urls: urls(text),
            name_runs: runs,
            meaning_counts: count_meaning(&meaning_tokens),
            not_modal_may,
            not_modal_will,
        }
    }

    pub(crate) fn has_unmatched_backticks(&self) -> bool {
        self.has_unmatched_backticks
    }

    pub(crate) fn code_span(&self, idx: usize) -> &str {
        &self.code_spans[idx]
    }

    pub(crate) fn pound_amounts(&self) -> &HashSet<String> {
        &self.pound_amounts
    }

    /// Key counts for `kind`, resolving `number`/`quantity` with `pounds` when non-empty.
    pub(crate) fn key_counts_with_pounds(
        &self,
        kind: &'static str,
        pounds: &HashSet<String>,
    ) -> HashMap<String, usize> {
        if pounds.is_empty() || !matches!(kind, "number" | "quantity") {
            return self.key_counts(kind);
        }
        let prose_text = strip_urls(&self.prose_no_code);
        let items = if kind == "number" {
            numbers_with_prose(self.text, &prose_text, pounds)
        } else {
            quantities_from_prose(&prose_text, pounds)
        };
        let mut counts = HashMap::with_capacity(items.len());
        for item in &items {
            *counts.entry(item_key(kind, item)).or_insert(0) += 1;
        }
        counts
    }

    /// Unsigned number counts, resolving with `pounds` when non-empty.
    pub(crate) fn unsigned_number_counts_with_pounds(
        &self,
        pounds: &HashSet<String>,
    ) -> HashMap<String, usize> {
        if pounds.is_empty() {
            return self.unsigned_number_counts();
        }
        let prose_text = strip_urls(&self.prose_no_code);
        let items = numbers_with_prose(self.text, &prose_text, pounds);
        let mut counts = HashMap::with_capacity(items.len());
        for num in &items {
            *counts.entry(unsigned(num)).or_insert(0) += 1;
        }
        counts
    }

    fn not_modal(&self, word: &str) -> usize {
        if word == "may" {
            self.not_modal_may
        } else {
            self.not_modal_will
        }
    }

    pub(crate) fn raw_meaning_count(&self, idx: usize) -> usize {
        self.meaning_counts[idx]
    }

    pub(crate) fn not_modal_count(&self, word: &str) -> usize {
        if matches!(word, "may" | "will") {
            self.not_modal(word)
        } else {
            0
        }
    }

    pub(crate) fn item_position(&self, kind: &'static str, item: &str) -> Option<usize> {
        self.kind_items(kind).iter().position(|x| x == item)
    }

    fn kind_items(&self, kind: &'static str) -> &[String] {
        match kind {
            "number" => &self.raw_numbers,
            "quantity" => &self.raw_quantities,
            "month" => &self.months,
            "weekday" => &self.weekdays,
            "code" => &self.code_spans,
            "url" => &self.urls,
            _ => &self.quotations,
        }
    }

    /// Count of each set-based key in `kind`, used by `diff` to test local hunks without
    /// re-extracting the whole document.
    pub(crate) fn key_counts(&self, kind: &'static str) -> HashMap<String, usize> {
        let items = self.kind_items(kind);
        let mut counts = HashMap::with_capacity(items.len());
        for item in items {
            *counts.entry(item_key(kind, item)).or_insert(0) += 1;
        }
        counts
    }

    /// Count of each unsigned number value, used by `diff` for local `quantity` checks.
    pub(crate) fn unsigned_number_counts(&self) -> HashMap<String, usize> {
        let mut counts = HashMap::with_capacity(self.raw_numbers.len());
        for num in &self.raw_numbers {
            *counts.entry(unsigned(num)).or_insert(0) += 1;
        }
        counts
    }
}

pub(crate) fn meaning_entry_index(word: &str) -> Option<usize> {
    MEANING_WORDS
        .iter()
        .chain(MEANING_PHRASES)
        .position(|&w| w == word)
}

pub(crate) fn meaning_word_name(item: &str) -> Option<&str> {
    item.strip_prefix('\'')
        .and_then(|rest| rest.split_once("' ("))
        .map(|(word, _)| word)
}

pub(crate) fn item_key(kind: &'static str, item: &str) -> String {
    match kind {
        "number" => number_value(item),
        "quotation" => quotation_key(item),
        _ => item.to_owned(),
    }
}

/// Items the original had and the edit lost.
pub fn missing(original: &str, edited: &str) -> BTreeMap<&'static str, Vec<String>> {
    missing_extracted(&Extracted::new(original), &Extracted::new(edited))
}

/// Items the edit has and the original did not, such as an invented figure or `must`.
/// Numbers, quantities, months, code, URLs and quotations count as added only when the value is
/// new, not when an existing one repeats; a meaning word counts when it appears more often.
pub fn added(original: &str, edited: &str) -> BTreeMap<&'static str, Vec<String>> {
    added_extracted(&Extracted::new(original), &Extracted::new(edited))
}

/// Pre-extracted counterpart to [`missing`].
pub(crate) fn missing_extracted(
    orig: &Extracted<'_>,
    edit: &Extracted<'_>,
) -> BTreeMap<&'static str, Vec<String>> {
    only_in(orig, edit, |had, has| (had, has))
}

/// Pre-extracted counterpart to [`added`].
pub(crate) fn added_extracted(
    orig: &Extracted<'_>,
    edit: &Extracted<'_>,
) -> BTreeMap<&'static str, Vec<String>> {
    only_in(edit, orig, |had, has| (has, had))
}

/// Pre-extracted counterpart to [`changed::changed`].
pub(crate) fn changed_extracted(
    orig: &Extracted<'_>,
    edit: &Extracted<'_>,
) -> BTreeMap<&'static str, Vec<String>> {
    changed::changed_prose(&orig.prose_no_code, &edit.prose_no_code)
}

fn diff_kind(
    kind: &'static str,
    from_items: &[String],
    to_items: &[String],
    values_to: &HashSet<String>,
) -> Vec<String> {
    let kept: HashSet<String> = to_items.iter().map(|x| item_key(kind, x)).collect();
    dedup(from_items.to_vec())
        .into_iter()
        .filter(|x| !kept.contains(&item_key(kind, x)))
        // A lost number already reports itself; a quantity adds only a changed size or unit.
        .filter(|x| {
            kind != "quantity" || x.split(' ').next().is_some_and(|n| values_to.contains(n))
        })
        .collect()
}

type Items<'a> = Cow<'a, [String]>;

/// Resolve numbers and quantities between `from` and `to`, re-parsing with shared `£` amounts
/// only when either text writes a pound currency figure.
fn numbers_and_quantities<'a>(from: &'a Extracted<'_>, to: &'a Extracted<'_>) -> [Items<'a>; 4] {
    // 'pound' names money or a weight: 'N pounds' is money when either text writes '£N'.
    // shortcut: a weight of 5 pounds beside a '£5' amount then reads as money; telling them
    // apart needs each sentence's sense.
    if from.pound_amounts.is_empty() && to.pound_amounts.is_empty() {
        [
            Cow::Borrowed(from.raw_numbers.as_slice()),
            Cow::Borrowed(to.raw_numbers.as_slice()),
            Cow::Borrowed(from.raw_quantities.as_slice()),
            Cow::Borrowed(to.raw_quantities.as_slice()),
        ]
    } else {
        let pounds: HashSet<String> = from
            .pound_amounts
            .union(&to.pound_amounts)
            .cloned()
            .collect();
        let from_prose = strip_urls(&from.prose_no_code);
        let to_prose = strip_urls(&to.prose_no_code);
        [
            Cow::Owned(numbers_with_prose(from.text, &from_prose, &pounds)),
            Cow::Owned(numbers_with_prose(to.text, &to_prose, &pounds)),
            Cow::Owned(quantities_from_prose(&from_prose, &pounds)),
            Cow::Owned(quantities_from_prose(&to_prose, &pounds)),
        ]
    }
}

/// Items in `from` that `to` lacks; `order` maps the 2 meaning-word counts to
/// (before, after) for the report.
fn only_in(
    from: &Extracted<'_>,
    to: &Extracted<'_>,
    order: fn(usize, usize) -> (usize, usize),
) -> BTreeMap<&'static str, Vec<String>> {
    let mut out: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    let [from_nums, to_nums, from_qtys, to_qtys] = numbers_and_quantities(from, to);
    // Unsigned values, as a quantity carries no sign or currency.
    let values_to: HashSet<String> = to_nums.iter().map(|n| unsigned(n)).collect();
    let pairs: [(&'static str, &[String], &[String]); 7] = [
        ("number", &from_nums, &to_nums),
        ("quantity", &from_qtys, &to_qtys),
        ("month", &from.months, &to.months),
        ("weekday", &from.weekdays, &to.weekdays),
        ("code", &from.code_spans, &to.code_spans),
        ("url", &from.urls, &to.urls),
        ("quotation", &from.quotations, &to.quotations),
    ];
    for (kind, f_items, t_items) in pairs {
        let lost = diff_kind(kind, f_items, t_items, &values_to);
        if !lost.is_empty() {
            out.insert(kind, lost);
        }
    }
    let lost: Vec<String> = MEANING_WORDS
        .iter()
        .chain(MEANING_PHRASES)
        .enumerate()
        .filter_map(|(i, w)| {
            let (mut f, mut t) = (from.meaning_counts[i], to.meaning_counts[i]);
            if matches!(*w, "may" | "will") {
                f = f.saturating_sub(from.not_modal(w));
                t = t.saturating_sub(to.not_modal(w));
            }
            let (b, a) = order(f, t);
            (t < f).then(|| format!("'{w}' ({b} before, {a} after)"))
        })
        .collect();
    if !lost.is_empty() {
        out.insert("meaning word", lost);
    }
    out
}

/// Words for meaning counts, with hedges on a number read as one: 'approximately 50' to
/// 'about 50' is not a change.
fn meaning_tokens(text: &str) -> Vec<String> {
    meaning_tokens_from_prose(&prose(text))
}

fn meaning_tokens_from_prose(prose_text: &str) -> Vec<String> {
    let mut tokens: Vec<String> = words(prose_text)
        .into_iter()
        .flat_map(uncontracted)
        .collect();
    for i in 1..tokens.len() {
        if matches!(
            tokens[i - 1].as_str(),
            "approximately" | "roughly" | "around"
        ) && is_number(&tokens[i])
        {
            tokens[i - 1] = "about".to_string();
        }
    }
    tokens
}

/// A negative contraction or 'cannot' as its auxiliary and 'not', so 'don't' and 'do not'
/// match, as do 'won't' and 'will not', but 'can't' to 'won't' drops 'can'.
fn uncontracted(word: String) -> Vec<String> {
    let auxiliary = match word.strip_suffix("n't") {
        Some("wo") => "will",
        Some("ca") => "can",
        Some("sha") => "shall",
        Some(stem) => stem,
        None if word == "cannot" => "can",
        None => return vec![word],
    };
    [auxiliary, "not"]
        .into_iter()
        .filter(|w| !w.is_empty())
        .map(String::from)
        .collect()
}

/// Uses of 'may' or 'will' that are a month or part of a name, such as 'Will Smith'.
/// shortcut: 'Will Priya sign?' reads as a name, so its modal is listed as a name to check
/// and not counted; telling them apart needs a parser.
fn not_modal_from(months: &[String], runs: &[String], word: &str) -> usize {
    let dated = months
        .iter()
        .filter(|month| month.eq_ignore_ascii_case(word))
        .count();
    let named = runs
        .iter()
        .filter(|name| name.split(' ').any(|part| part.eq_ignore_ascii_case(word)))
        .count();
    dated + named
}

/// The items in their first order, each once.
fn dedup(mut v: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    v.retain(|x| seen.insert(x.clone()));
    v
}

/// A number's value, so a required edit such as 1000 to 1,000 or 1E+6 to 1e6 is not a change.
/// Only commas that group thousands go; '1,2,3' stays a list. A sign or currency stays.
fn number_value(token: &str) -> String {
    let digits = token.find(|c: char| c.is_ascii_digit()).unwrap_or(0);
    let (prefix, token) = token.split_at(digits);
    let (mantissa, exp) = match token.find(['e', 'E']) {
        Some(at) => {
            let exp_raw = &token[at + 1..];
            let exp_norm = exp_raw.replace('\u{2212}', "-");
            let exp_norm = exp_norm.strip_prefix('+').unwrap_or(&exp_norm);
            (&token[..at], format!("e{exp_norm}"))
        }
        None => (token, String::new()),
    };
    let whole = mantissa
        .split('.')
        .next()
        .unwrap_or(mantissa)
        .trim_end_matches('%');
    let mut groups = whole.split(',');
    let first_fits = groups.next().is_some_and(|g| (1..=3).contains(&g.len()));
    if whole.contains(',') && first_fits && groups.all(|g| g.len() == 3) {
        format!("{prefix}{}{exp}", mantissa.replace(',', ""))
    } else {
        format!("{prefix}{mantissa}{exp}")
    }
}

/// End char index of a numeric span starting at `start`: digits, commas and dots (plus `%` when
/// `allow_percent`), followed by an optional scientific exponent only when the mantissa ends in an
/// ASCII digit (plus optional trailing `%` when `allow_percent`).
fn numeric_span_end(chars: &[char], start: usize, allow_percent: bool) -> usize {
    let mut j = start;
    while j < chars.len()
        && (chars[j].is_ascii_digit()
            || matches!(chars[j], ',' | '.')
            || (allow_percent && chars[j] == '%'))
    {
        j += 1;
    }
    if j > start && chars[j - 1].is_ascii_digit() {
        let exp_len = scientific_exponent_len(chars, j);
        if exp_len > 0 {
            j += exp_len;
            if allow_percent && chars.get(j) == Some(&'%') {
                j += 1;
            }
        }
    }
    j
}

/// Length of an optional scientific-notation exponent (`[eE][+-−]?[0-9]+`) starting at `pos`.
fn scientific_exponent_len(chars: &[char], pos: usize) -> usize {
    if !chars.get(pos).is_some_and(|c| matches!(c, 'e' | 'E')) {
        return 0;
    }
    let mut k = pos + 1;
    if chars
        .get(k)
        .is_some_and(|c| matches!(c, '+' | '-' | '\u{2212}'))
    {
        k += 1;
    }
    let digit_start = k;
    while chars.get(k).is_some_and(char::is_ascii_digit) {
        k += 1;
    }
    if k > digit_start { k - pos } else { 0 }
}

/// A number's value without its sign or currency.
fn unsigned(token: &str) -> String {
    number_value(token)
        .trim_start_matches(|c: char| !c.is_ascii_digit())
        .to_string()
}

/// The text without ordered list markers, which number the layout and not the content,
/// including a marker inside bold or strong emphasis ('**1. Plan**', '**1.** Plan').
/// shortcut: a hard-wrapped line starting '12. ' reads as a marker, so markers stop at
/// 2 digits; a longer list reports its later markers as numbers.
fn without_list_markers(text: &str) -> (String, bool) {
    let mut removed = false;
    let text = text
        .lines()
        .map(|line| {
            let body = line.trim_start();
            let (body, close) = ["**", "__"]
                .iter()
                .find_map(|mark| Some((body.strip_prefix(mark)?, *mark)))
                .unwrap_or((body, ""));
            let digits = body.len() - body.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            let text = body[digits..]
                .strip_prefix(['.', ')'])
                .map(|rest| rest.strip_prefix(close).unwrap_or(rest))
                .and_then(|rest| rest.strip_prefix([' ', '\t']));
            match text {
                Some(text) if (1..=2).contains(&digits) => {
                    removed = true;
                    text
                }
                _ => line,
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    (text, removed)
}

/// Whether a percentage word follows, so '5 per cent' and '5%' are the same value.
fn starts_with_percent(text: &str) -> bool {
    let mut next = text.split_whitespace().map(str::to_lowercase);
    match next.next().as_deref() {
        Some(w) if w.trim_end_matches(['.', ',', ';', ':', ')']) == "percent" => true,
        Some("per") => next
            .next()
            .is_some_and(|w| w.trim_end_matches(['.', ',', ';', ':', ')']) == "cent"),
        _ => false,
    }
}

/// A number with the size or unit it carries, attached or as the next word: '$47.3M',
/// '150 km', 'three days', '25 degrees Celsius'. Both bounds of a range carry its unit, so
/// '45 to 60 minutes', '45-60 minutes', '45 – 60 minutes' and 'a 45- to 60-minute ride' are each
/// 45 and 60 minutes.
/// Read from prose, so a value in code or a URL is not one. 'pounds' is not a weight after a
/// value in `pounds`, the amounts written with '£'.
#[cfg(test)]
fn quantities(text: &str, pounds: &HashSet<String>) -> Vec<String> {
    quantities_from_prose(&prose(text), pounds)
}

fn quantities_from_prose(prose_text: &str, pounds: &HashSet<String>) -> Vec<String> {
    let text = dash_ranges(prose_text);
    let tokens: Vec<&str> = text.split_whitespace().collect();
    (0..tokens.len())
        .filter_map(|i| quantity_at(&tokens, i, pounds, false))
        .map(|(value, unit)| format!("{value} {unit}"))
        .collect()
}

/// The text with a hyphen or en dash between 2 numbers written as ' to ', so '45-60 minutes'
/// reads as '45 to 60 minutes'. A word with more than one, such as the date '2026-11-14' or
/// the phone number '0400-123-456', is no range and stays as it is.
fn dash_ranges(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (idx, word) in text.split_whitespace().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        let mut dash: Option<(usize, usize)> = None;
        let mut multiple = false;
        if word.contains(['-', '\u{2013}']) {
            let mut prev: Option<char> = None;
            let mut iter = word.char_indices().peekable();
            while let Some((pos, c)) = iter.next() {
                if matches!(c, '-' | '\u{2013}')
                    && prev.is_some_and(|p| p.is_ascii_digit())
                    && iter.peek().is_some_and(|&(_, n)| n.is_ascii_digit())
                {
                    if dash.is_some() {
                        multiple = true;
                        break;
                    }
                    dash = Some((pos, pos + c.len_utf8()));
                }
                prev = Some(c);
            }
        }
        match (multiple, dash) {
            (false, Some((start, end))) => {
                out.push_str(&word[..start]);
                out.push_str(" to ");
                out.push_str(&word[end..]);
            }
            _ => out.push_str(word),
        }
    }
    out
}

/// The value of the number at token `i` and its unit, if it has one. `upper` marks a range's
/// upper bound, which does not look for a further range.
fn quantity_at(
    tokens: &[&str],
    i: usize,
    pounds: &HashSet<String>,
    upper: bool,
) -> Option<(String, &'static str)> {
    let body = tokens
        .get(i)?
        .trim_start_matches(|c: char| !c.is_alphanumeric());
    let (value, attached) = if body.as_bytes().first().is_some_and(u8::is_ascii_digit) {
        let body_chars: Vec<char> = body.chars().collect();
        let end_chars = numeric_span_end(&body_chars, 0, false);
        let end: usize = body_chars[..end_chars].iter().map(|c| c.len_utf8()).sum();
        body.split_at(end)
    } else {
        ("", body)
    };
    let (value, attached) = if value.is_empty() {
        let word = body
            .trim_end_matches(|c: char| !c.is_alphanumeric())
            .split('-')
            .next()
            .unwrap_or_default()
            .to_lowercase();
        (number_word(&word)?, &body[word.len()..])
    } else {
        (value, attached)
    };
    let bare = value.trim_end_matches(['.', ',']);
    let unit = attached.trim_start_matches('-');
    let is_attached = !unit
        .trim_end_matches(|c: char| !c.is_alphanumeric())
        .is_empty();
    let word = if is_attached {
        unit
    } else if value.len() == bare.len() && matches!(attached, "" | "-") {
        let next = tokens.get(i + 1)?;
        // A range's lower bound takes the unit of its upper bound: '45 to 60 minutes',
        // 'between 2 and 3 hours', '2 or 3 days', '30 – 60 grams', 'a 45- to 60-minute ride'.
        if matches!(*next, "to" | "and" | "or" | "-" | "\u{2013}" | "\u{2014}") {
            if upper {
                return None;
            }
            let (_, unit) = quantity_at(tokens, i + 2, pounds, true)?;
            // A price takes a size across a range, never a unit: 'a fee of $5 and 10 kg'.
            let priced = tokens[i][..tokens[i].len() - body.len()].contains(currency_mark);
            let size = matches!(unit, "thousand" | "million" | "billion" | "trillion");
            return (!priced || size).then(|| (number_value(bare), unit));
        }
        // '25 degrees Celsius' names its unit after 'degrees'.
        let degrees = matches!(next.to_lowercase().as_str(), "degree" | "degrees");
        tokens.get(i + 1 + usize::from(degrees))?
    } else {
        return None;
    };
    let word = word.trim_end_matches(|c: char| !c.is_alphanumeric());
    let pound = matches!(word.to_lowercase().as_str(), "pound" | "pounds");
    let money = pound && pounds.contains(&number_value(bare));
    let unit = if is_attached && word == "us" {
        Some("µs")
    } else {
        quantity_word(word)
    }
    .filter(|_| !money)?;
    Some((number_value(bare), unit))
}

fn quantity_word(word: &str) -> Option<&'static str> {
    const CASE_SENSITIVE_UNITS: &[&str] = &[
        "m", "Kb", "Mb", "Gb", "Tb", "Pb", "KiB", "MiB", "GiB", "TiB", "PiB", "Kib", "Mib", "Gib",
        "Tib", "Pib", "kib", "mib", "gib", "tib", "pib", "bps", "Bps", "MBps", "GBps", "TBps",
        "mW", "MW", "mHz", "MHz", "mWh", "MWh", "mV", "mA", "g", "L", "ms",
    ];
    if let Some(&u) = CASE_SENSITIVE_UNITS.iter().find(|&&u| u == word) {
        return Some(u);
    }
    match word {
        "M" => return Some("million"),
        "kbps" | "Kbps" => return Some("kbps"),
        "kBps" | "KBps" => return Some("kBps"),
        "Mbps" | "mbps" => return Some("Mbps"),
        "Gbps" | "gbps" => return Some("Gbps"),
        "Tbps" | "tbps" => return Some("Tbps"),
        _ => {}
    }
    let lower = word.to_lowercase();
    QUANTITY_WORDS
        .iter()
        .find(|(spellings, _)| spellings.contains(&lower.as_str()))
        .map(|(_, unit)| *unit)
}

/// Capitalised month names next to a number, so 'May I' and 'march on' do not count.
fn months_from_prose(text: &str) -> Vec<String> {
    let tokens: Vec<&str> = text
        .split_whitespace()
        .map(|t| t.trim_matches(|c: char| !c.is_alphanumeric()))
        .collect();
    let numeric = |i: usize| {
        tokens
            .get(i)
            .is_some_and(|t| t.starts_with(|c: char| c.is_ascii_digit()))
    };
    tokens
        .iter()
        .enumerate()
        .filter(|(i, _)| numeric(i + 1) || (*i > 0 && numeric(i - 1)))
        .filter_map(|(_, t)| {
            MONTHS
                .iter()
                .find(|(spellings, _)| spellings.contains(t))
                .map(|(_, name)| name.to_string())
        })
        .collect()
}

/// Day names in prose, as whole words between any non-letters ('Thursday's',
/// 'Monday-Friday'), a plural read as its day.
fn weekdays_from_prose(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphabetic())
        .filter_map(|t| {
            WEEKDAYS
                .iter()
                .find(|day| t == **day || t.strip_suffix('s') == Some(day))
                .map(|day| day.to_string())
        })
        .collect()
}

/// Words before 'H:MM' that make it a time: 'at 5:30', 'between 6:00'.
const TIME_BEFORE: &[&str] = &[
    "at", "by", "after", "before", "from", "until", "till", "between", "around", "about",
];

/// Words that join a time to the next one in a range: 'from 6:00 to 8:00', 'between 6:00 PM
/// and 8:00'. After any other number they join 2 ratios or scores, so they make no time.
const TIME_RANGE: &[&str] = &["to", "and"];

/// Whether the 'H:MM' at `chars[start..end]` reads as a time: 'am', 'pm', 'a.m.' or 'p.m.'
/// follows it, a word in TIME_BEFORE comes before it, or, when `after_time` says a time ends
/// just before it, a word in TIME_RANGE does.
fn time_context(chars: &[char], start: usize, end: usize, after_time: bool) -> bool {
    let after: String = chars[end..chars.len().min(end + 5)]
        .iter()
        .collect::<String>()
        .to_lowercase();
    let after = after.strip_prefix(' ').unwrap_or(&after);
    let meridiem = ["am", "pm", "a.m", "p.m"].iter().any(|m| {
        after
            .strip_prefix(m)
            .is_some_and(|rest| !rest.starts_with(char::is_alphanumeric))
    });
    let mut before: Vec<char> = chars[..start]
        .iter()
        .rev()
        .skip_while(|c| **c == ' ')
        .take_while(|c| c.is_alphabetic())
        .copied()
        .collect();
    before.reverse();
    let before = before.into_iter().collect::<String>().to_lowercase();
    meridiem
        || TIME_BEFORE.contains(&before.as_str())
        || (after_time && TIME_RANGE.contains(&before.as_str()))
}

/// The most characters between a time and the next one in a range, as in ' PM and '.
const RANGE_GAP: usize = 10;

/// Numbers with their sign and currency; `pounds` lists the values that 'pounds' after a
/// number names as money.
#[cfg(test)]
fn numbers(text: &str, pounds: &HashSet<String>) -> Vec<String> {
    numbers_with_prose(text, &prose(text), pounds)
}

fn numbers_with_prose(raw_text: &str, prose_text: &str, pounds: &HashSet<String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut spelled_src = Cow::Borrowed(prose_text);
    if raw_text.as_bytes().iter().any(u8::is_ascii_digit) {
        let (text, removed) = without_list_markers(raw_text);
        // Normalising line endings leaves the prose tokens intact.
        if removed {
            spelled_src = Cow::Owned(prose(&text));
        }
        let chars: Vec<char> = text.chars().collect();
        // Where the last number started and ended, and its currency.
        let mut last: Option<(usize, usize, String)> = None;
        // Last position at which another time can continue the range.
        let mut range_until: Option<usize> = None;
        let mut consumed = 0;
        for (i, digit) in chars.iter().enumerate() {
            if !digit.is_ascii_digit() || i < consumed || (i != 0 && chars[i - 1].is_alphanumeric())
            {
                continue;
            }
            let mut j = numeric_span_end(&chars, i, true);
            let mut token: String = chars[i..j]
                .iter()
                .collect::<String>()
                .trim_end_matches(['.', ','])
                .to_string();
            // A time is one number, its hour and minutes, and ':00' adds nothing to the hour:
            // '5:00 p.m.' and '5pm' name the same time, but '5:30' is not 5. Out of a time's
            // context, as in the ratio '5:30' or 'John 3:16', each side is its own number.
            let end = j + 3;
            if let Some([':', tens, units]) = chars.get(j..end)
                && tens.is_ascii_digit()
                && units.is_ascii_digit()
                && token.chars().all(|c| c.is_ascii_digit())
                && !chars.get(end).is_some_and(char::is_ascii_digit)
                && time_context(&chars, i, end, range_until.is_some_and(|until| i <= until))
            {
                if (*tens, *units) != ('0', '0') {
                    token = format!("{token}:{tens}{units}");
                }
                j = end;
                range_until = Some(j + RANGE_GAP);
            }
            let after: String = chars[j..chars.len().min(j + 12)].iter().collect();
            let percent = !token.ends_with('%') && starts_with_percent(&after);
            let token = if percent { token + "%" } else { token };
            let (start, mut negative, mut currency) = number_prefix(&chars, i);
            // A full stop or comma after the digits ends the clause: 'Pay 30. Dollars ...'.
            if currency.is_empty() && !matches!(chars[j - 1], '.' | ',') {
                let pound = pounds.contains(&number_value(&token));
                currency = spelled_currency(&chars[j..], pound).to_string();
            }
            // A range's upper bound without its own currency shares its lower bound's: '$5-10'
            // is $5 to $10, but 'from $5 to 10 euros' ends in euros.
            if let Some((from, end, mark)) = &last
                && currency.is_empty()
                && chars
                    .get(*end..start)
                    .is_some_and(|between| joins_range(&chars[..*from], between))
            {
                currency = mark.clone();
            }
            last = Some((start, j, currency.clone()));
            // Accounting brackets mark a negative amount of money or a grouped figure: '($250)'
            // or '(1,200)'. Any other number in brackets, such as a note '(3)', a share '(62%)'
            // or '(1,200%)', or a ratio '(2.5)', is an aside, not an amount.
            let amount = !currency.is_empty() || (token.contains(',') && !token.ends_with('%'));
            if start > 0 && chars[start - 1] == '(' && chars.get(j) == Some(&')') && amount {
                negative = true;
            }
            let sign = if negative { "-" } else { "" };
            out.push(format!("{sign}{currency}{token}"));
            consumed = j;
        }
    }
    let spelled = words(&spelled_src);
    out.extend(spelled.iter().enumerate().filter_map(|(i, w)| {
        let percent = match spelled.get(i + 1).map(String::as_str) {
            Some("percent") => true,
            Some("per") => spelled.get(i + 2).is_some_and(|w| w == "cent"),
            _ => false,
        };
        number_word(w).map(|n| {
            if percent {
                format!("{n}%")
            } else {
                n.to_string()
            }
        })
    }));
    out
}

/// The sign and currency before the digits at `digit`: whether a minus sign makes the
/// number negative, the currency mark with up to 3 capital letters before it ('$', 'US$',
/// '£', '₹'), and where that prefix starts. A currency mark is '$', '£', '¥' or one from the
/// Unicode Currency Symbols block, such as '€', '₹' or '₩'. A minus counts only at the start
/// of a word, so '2-3' is a range and 'COVID-19' a name, and a currency mark may stand one
/// space before the digits, as in '$ 27.99'.
fn number_prefix(chars: &[char], digit: usize) -> (usize, bool, String) {
    let minus = |c: char| matches!(c, '-' | '\u{2212}');
    let mut start = digit;
    let mut sign_at = None;
    if start > 0 && minus(chars[start - 1]) {
        start -= 1;
        sign_at = Some(start);
    }
    let mark = if start > 0 && currency_mark(chars[start - 1]) {
        Some(start - 1)
    } else if sign_at.is_none()
        && start > 1
        && chars[start - 1] == ' '
        && currency_mark(chars[start - 2])
    {
        Some(start - 2)
    } else {
        None
    };
    let mut currency = String::new();
    if let Some(mark) = mark {
        let mut from = mark;
        while from > 0 && mark - from < 3 && chars[from - 1].is_ascii_uppercase() {
            from -= 1;
        }
        if from > 0 && chars[from - 1].is_alphanumeric() {
            from = mark;
        }
        currency = chars[from..=mark].iter().collect();
        start = from;
        if sign_at.is_none() && start > 0 && minus(chars[start - 1]) {
            start -= 1;
            sign_at = Some(start);
        }
    }
    match sign_at {
        // A hyphen after a word or figure joins, so it is not a sign. A currency mark
        // after it still counts: '2-$3' keeps '$3'.
        Some(at) if at > 0 && chars[at - 1].is_alphanumeric() => {
            let currency = if mark.is_some_and(|m| m > at) {
                currency
            } else {
                String::new()
            };
            (at + 1, false, currency)
        }
        signed => (start, signed.is_some(), currency),
    }
}

/// Whether 2 numbers form a range, given the text `before` the first and `between` them: a
/// hyphen or en dash, or 'to', 'and' or 'or' after 'from' or 'between' ('from $5 to 10'), so
/// 'donated $50 to 3 charities' is no range.
fn joins_range(before: &[char], between: &[char]) -> bool {
    match String::from_iter(between).trim() {
        "-" | "\u{2013}" => true,
        "to" | "and" | "or" => {
            let before = String::from_iter(&before[before.len().saturating_sub(16)..]);
            let word = before.trim_end().rsplit(char::is_whitespace).next();
            word.is_some_and(|w| matches!(w.to_lowercase().as_str(), "from" | "between"))
        }
        _ => false,
    }
}

/// The currency mark a word after a number names, at once or after a size, so '30 dollars'
/// and '30 billion dollars' are '$30'. A range's lower bound takes the word after its upper
/// bound: '5-10 dollars' and '5 to 10 dollars' are '$5' to '$10'. 'pound' is also a weight,
/// so it names '£' only when `money` is set.
fn spelled_currency(after: &[char], money: bool) -> &'static str {
    let after: String = after.iter().take(40).collect();
    let mut words = after
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()));
    let numeral = |w: &str| w.starts_with(|c: char| c.is_ascii_digit());
    let mut word = words.next().unwrap_or_default();
    if after.starts_with(['-', '\u{2013}']) && numeral(word) {
        word = words.next().unwrap_or_default();
    } else if matches!(word, "to" | "and" | "or") && words.clone().next().is_some_and(numeral) {
        words.next();
        word = words.next().unwrap_or_default();
    }
    if matches!(
        quantity_word(word),
        Some("thousand" | "million" | "billion" | "trillion")
    ) {
        word = words.next().unwrap_or_default();
    }
    match word.to_lowercase().as_str() {
        "dollar" | "dollars" => "$",
        "euro" | "euros" => "€",
        "yen" => "¥",
        "pound" | "pounds" if money => "£",
        _ => "",
    }
}

/// A currency mark: '$', '£', '¥' or one from the Unicode Currency Symbols block.
fn currency_mark(c: char) -> bool {
    matches!(c, '$' | '£' | '¥' | '\u{20A0}'..='\u{20CF}')
}

fn number_word(w: &str) -> Option<&'static str> {
    NUMBER_WORDS
        .iter()
        .find(|(word, _)| *word == w)
        .map(|(_, n)| *n)
}

/// Code spans, their byte ranges in `text`, whether any backtick run went unmatched, and the
/// text outside code spans. As in Markdown, a span opens and closes with the same number of
/// backticks, and an unmatched run is literal text.
pub(crate) fn split_code_with_meta(text: &str) -> (Vec<String>, Vec<(usize, usize)>, bool, String) {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut by_len: HashMap<usize, VecDeque<usize>> = HashMap::new();
    let mut ticks = text.match_indices('`').map(|(at, _)| at).peekable();
    while let Some(start) = ticks.next() {
        let mut len = 1;
        while ticks.next_if_eq(&(start + len)).is_some() {
            len += 1;
        }
        runs.push((start, len));
        by_len.entry(len).or_default().push_back(start);
    }
    let (mut spans, mut ranges, mut outside) =
        (Vec::new(), Vec::new(), String::with_capacity(text.len()));
    let mut has_unmatched = false;
    let mut cursor = 0;
    for (start, len) in runs {
        if start < cursor {
            continue;
        }
        let close = by_len.get_mut(&len).and_then(|positions| {
            while positions.front().is_some_and(|&p| p <= start) {
                positions.pop_front();
            }
            positions.pop_front()
        });
        match close {
            Some(end) => {
                outside.push_str(&text[cursor..start]);
                spans.push(text[start + len..end].to_string());
                ranges.push((start, end + len));
                outside.push(' ');
                cursor = end + len;
            }
            None => {
                has_unmatched = true;
                outside.push_str(&text[cursor..start + len]);
                cursor = start + len;
            }
        }
    }
    outside.push_str(&text[cursor..]);
    (spans, ranges, has_unmatched, outside)
}

pub(crate) fn split_code_has_unmatched(text: &str) -> bool {
    split_code_with_meta(text).2
}

fn split_code(text: &str) -> (Vec<String>, String) {
    let (spans, _, _, outside) = split_code_with_meta(text);
    (spans, outside)
}

fn urls(text: &str) -> Vec<String> {
    text.split_whitespace()
        .filter_map(|w| w.find("http").map(|p| &w[p..]))
        .filter(|w| w.starts_with("http://") || w.starts_with("https://"))
        .map(|w| {
            w.trim_end_matches(['.', ',', ')', ';', '\'', '"'])
                .to_string()
        })
        .collect()
}

/// Quoted spans outside code, without their marks, so a quotation has to survive word for word
/// but restyling its marks or reflowing its line changes nothing. A mark opens only at the start
/// of a word and closes only at the end of one, so an apostrophe does neither, and a stray
/// opening mark runs no further than its paragraph. One character, as in rock 'n' roll, is
/// an elision or a label rather than a quotation.
#[cfg(test)]
fn quotations(text: &str) -> Vec<String> {
    quotations_from_outside(&split_code(text).1)
}

fn quotations_from_outside(prose_no_code: &str) -> Vec<String> {
    let outside = prose_no_code.replace("\r\n", "\n");
    let mut found = Vec::new();
    for paragraph in outside.split("\n\n") {
        if !paragraph.contains(['"', '\'', '\u{201C}', '\u{2018}']) {
            continue;
        }
        let chars: Vec<char> = paragraph.chars().collect();
        let mut open = None;
        for (i, &c) in chars.iter().enumerate() {
            let before = i.checked_sub(1).map(|p| chars[p]);
            let after = chars.get(i + 1);
            match open {
                None => {
                    let at_start = before
                        .is_none_or(|b| b.is_whitespace() || "([{*_:\u{2013}\u{2014}".contains(b));
                    if at_start
                        && after.is_some_and(|a| !a.is_whitespace())
                        && !(matches!(c, '\'' | '\u{2018}') && is_decade(&chars[i + 1..]))
                    {
                        open = closing_mark(c).map(|close| (i, close));
                    }
                }
                Some((start, close)) => {
                    let at_end = before.is_some_and(|b| !b.is_whitespace())
                        && !after.is_some_and(|a| a.is_alphanumeric());
                    if c == close && at_end {
                        open = None;
                        found.push(quoted_words(&chars[start + 1..i]));
                    }
                }
            }
        }
    }
    found.retain(|q| q.chars().nth(1).is_some());
    found
}

/// The digits and `s` of a decade, as in '90s, whose apostrophe opens nothing.
fn is_decade(after_mark: &[char]) -> bool {
    let digits = after_mark.iter().take_while(|c| c.is_ascii_digit()).count();
    digits > 0 && after_mark.get(digits) == Some(&'s')
}

fn closing_mark(opening: char) -> Option<char> {
    match opening {
        '"' | '\'' => Some(opening),
        '\u{201C}' => Some('\u{201D}'),
        '\u{2018}' => Some('\u{2019}'),
        _ => None,
    }
}

/// A quotation's words in one form: straight marks inside it, single spaces, and no trailing
/// comma or full stop, which styles put on either side of the closing mark.
fn quoted_words(chars: &[char]) -> String {
    let text: String = chars
        .iter()
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' => '\'',
            '\u{201C}' | '\u{201D}' => '"',
            other => *other,
        })
        .collect();
    let spaced = text.split_whitespace().collect::<Vec<_>>().join(" ");
    spaced.trim_end_matches([',', '.', ';', ':']).to_string()
}

/// A quotation as compared: a quotation set as its own sentence takes a capital and a question
/// or exclamation mark ('can I afford it' as "Can I afford it?"), so neither counts.
fn quotation_key(quotation: &str) -> String {
    let words = quotation.trim_end_matches(['?', '!']);
    let mut chars = words.chars();
    chars
        .next()
        .map(|first| first.to_lowercase().chain(chars).collect())
        .unwrap_or_default()
}

/// The text without code spans and URLs, so `--all` or a path is not a meaning word.
/// A link label before its URL, as in `[all](https://...)`, is kept.
fn prose(text: &str) -> String {
    strip_urls(&split_code(text).1)
}

fn strip_urls(outside: &str) -> String {
    let mut out = String::with_capacity(outside.len());
    for (i, w) in outside.split_whitespace().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let kept = match [w.find("http://"), w.find("https://")]
            .into_iter()
            .flatten()
            .min()
        {
            Some(p) => &w[..p],
            None => w,
        };
        out.push_str(kept);
    }
    out
}

/// Marks punctuation between words, so a phrase such as 'up to' cannot span 'up. To'.
const BOUNDARY: &str = "|";

/// Lowercase words, with a boundary after punctuation that ends a phrase. Link brackets
/// do not end one ('up [to](url)'), and nor does a mark before a digit ('over .5', '3,000').
fn words(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let mut out = Vec::new();
    let mut current = String::new();
    let flush = |cur: &mut String, out: &mut Vec<String>| {
        let trimmed = cur.trim_matches('\'');
        if !trimmed.is_empty() {
            out.push(trimmed.to_string());
        }
        cur.clear();
    };
    let mut chars = lower.chars().peekable();
    while let Some(raw) = chars.next() {
        let c = if raw == '\u{2019}' { '\'' } else { raw };
        let ends_phrase = matches!(c, '.' | ',' | ';' | ':' | '!' | '?' | '(' | ')')
            && !chars.peek().is_some_and(char::is_ascii_digit);
        if ends_phrase {
            flush(&mut current, &mut out);
            out.push(BOUNDARY.to_string());
        } else if c.is_alphanumeric() || c == '\'' {
            current.push(c);
        } else {
            flush(&mut current, &mut out);
        }
    }
    flush(&mut current, &mut out);
    out.push(BOUNDARY.to_string());
    out
}

fn is_number(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_digit()) || number_word(word).is_some()
}

/// Count occurrences of every meaning word and phrase in one pass.
fn count_meaning(tokens: &[String]) -> [usize; MEANING_COUNT] {
    static INDEX: OnceLock<MeaningIndex> = OnceLock::new();
    let index = INDEX.get_or_init(|| MeaningIndex {
        words: MEANING_WORDS
            .iter()
            .enumerate()
            .map(|(i, &w)| (w, i))
            .collect(),
        phrases: MEANING_PHRASES
            .iter()
            .enumerate()
            .filter_map(|(i, &p)| {
                p.split_once(' ')
                    .map(|pair| (pair, MEANING_WORDS.len() + i))
            })
            .collect(),
    });
    let mut counts = [0usize; MEANING_COUNT];
    let mut prev: Option<&str> = None;
    for word in tokens {
        let w = word.as_str();
        if let Some(&idx) = index.words.get(w) {
            counts[idx] += 1;
        }
        if let Some(p) = prev {
            let next = if is_number(w) { "N" } else { w };
            if let Some(&idx) = index.phrases.get(&(p, next)) {
                counts[idx] += 1;
            }
        }
        prev = Some(w);
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_removing_a_list_marker_invalidates_the_shared_prose() {
        for ending in ["", "\n", "\r\n"] {
            let text = format!("At 3 pm\r\ncheck 20 items.{ending}");
            let (normalised, removed) = without_list_markers(&text);
            assert_eq!(normalised, "At 3 pm\ncheck 20 items.");
            assert!(!removed);
            let list = format!("five{ending}\n**2.** per cent");
            assert!(without_list_markers(&list).1);
            assert_eq!(numbers(&list, &HashSet::new()), ["5%"]);
        }
        assert_eq!(
            without_list_markers("100. Item"),
            ("100. Item".into(), false)
        );
        assert_eq!(without_list_markers("99. Item"), ("Item".into(), true));
        assert_eq!(strip_urls("hello world"), "hello world");
    }

    #[test]
    fn time_ranges_stop_at_the_gap_limit_and_require_two_minute_digits() {
        let parse = |text| numbers(text, &HashSet::new());
        assert_eq!(parse("from 5:10      and 6:20"), ["5:10", "6:20"]);
        assert_eq!(parse("from 5:10       and 6:20"), ["5:10", "6", "20"]);
        assert_eq!(parse("at 5:300 then 7:15pm"), ["5", "300", "7:15"]);
        assert_eq!(parse("A12 3:4x 8:x5"), ["3", "4", "8"]);
    }

    #[test]
    fn indexes_keep_each_amount_and_count_in_its_own_slot() {
        let items = Extracted::new("Pay £7 and weigh 7 kg, then add 9.");
        assert_eq!(items.pound_amounts(), &HashSet::from(["7".to_string()]));
        assert_eq!(
            items.unsigned_number_counts(),
            HashMap::from([("7".to_string(), 2), ("9".to_string(), 1)])
        );
        let keys = MEANING_WORDS.iter().chain(MEANING_PHRASES);
        assert_eq!(items.meaning_counts.len(), keys.clone().count());
        for (index, word) in keys.enumerate() {
            assert_eq!(meaning_entry_index(word), Some(index));
            let example = word.replace('N', "5");
            let sample = Extracted::new(&example);
            assert_eq!(sample.raw_meaning_count(index), 1, "{word}");
        }
    }

    #[test]
    fn names_start_with_a_capital_and_skip_inline_code_and_links() {
        let runs = word_runs("one two three (Priya Devi Nair.");
        assert!(runs.contains("Priya Devi Nair"));
        assert!(runs.contains("Devi Nair"));
        assert!(!runs.contains("three Priya"));
        let runs = word_runs("meet Emma de Witt.");
        assert!(runs.contains("Emma de Witt"));
        assert!(runs.contains("Emma de"));
        assert!(!runs.contains("meet Emma"));
        assert!(!runs.contains("de Witt"));
        assert_eq!(name_runs("Priya `sample` Nair"), ["Priya Nair"]);
        assert_eq!(name_runs("Priya https://example.org Nair"), ["Priya Nair"]);
    }

    fn chars(text: &str) -> Vec<char> {
        text.chars().collect()
    }

    #[test]
    fn shan_t_expands_to_shall_not() {
        assert_eq!(uncontracted("shan't".into()), ["shall", "not"]);
    }

    #[test]
    fn a_quantity_reads_its_figure_without_a_trailing_mark() {
        let pounds = HashSet::new();
        for (tokens, want) in [
            (&["5", "kg"][..], Some(("5".to_owned(), "kg"))),
            (&["5kg."][..], Some(("5".to_owned(), "kg"))),
            // A figure ending in a mark is not followed by its unit.
            (&["5.", "kg"][..], None),
            (&["$", "kg"][..], None),
        ] {
            assert_eq!(quantity_at(tokens, 0, &pounds, false), want, "{tokens:?}");
        }
    }

    #[test]
    fn byte_units_keep_their_case() {
        for unit in ["Kb", "Mb", "Gb", "Tb"] {
            assert_eq!(quantity_word(unit), Some(unit));
        }
    }

    #[test]
    fn a_currency_code_after_a_letter_is_not_part_of_the_currency() {
        assert_eq!(number_prefix(&chars("US$5"), 3), (0, false, "US$".into()));
        assert_eq!(number_prefix(&chars("aUS$5"), 4), (3, false, "$".into()));
        // A hyphen after a figure joins; a currency mark after it still counts.
        assert_eq!(number_prefix(&chars("2-$3"), 3), (2, false, "$".into()));
        assert_eq!(number_prefix(&chars("a-3"), 2), (2, false, String::new()));
    }

    #[test]
    fn a_code_span_closes_only_at_a_run_of_its_own_length() {
        assert_eq!(
            split_code("x ``a`b`` y `c`"),
            (vec!["a`b".to_owned(), "c".to_owned()], "x   y  ".to_owned())
        );
        assert_eq!(split_code("x ``a` y"), (Vec::new(), "x ``a` y".to_owned()));
    }

    #[test]
    fn quoted_words_straighten_curly_marks() {
        assert_eq!(
            quoted_words(&chars("say \u{201C}hi\u{201D}  and \u{2018}bye\u{2019}.")),
            "say \"hi\" and 'bye'"
        );
    }

    #[test]
    fn reports_the_length_change_last_as_a_rounded_share() {
        let report = report("one two three", "one  two\nthree four", false);
        assert_eq!(
            report.lines.last().unwrap(),
            "length: 3 to 4 words (133% of the original)"
        );
        assert_eq!(
            length("a b c d e f", "a b c d"),
            "length: 6 to 4 words (67% of the original)"
        );
        assert_eq!(length("", "Some words."), "length: 0 to 2 words");
        assert_eq!(
            length("Keep it.", ""),
            "length: 2 to 0 words (0% of the original)"
        );
        assert_eq!(share(usize::MAX, usize::MAX), 100);
        assert_eq!(share(1, usize::MAX), usize::MAX as u128 * 100);
    }

    #[test]
    fn a_quotation_has_to_survive_word_for_word() {
        let original = "The minister said 'we will not proceed' on Tuesday.";
        let edited = "The minister said 'we will proceed' on Tuesday.";
        assert_eq!(
            missing(original, edited)["quotation"],
            vec!["we will not proceed"]
        );
        assert_eq!(
            added(original, edited)["quotation"],
            vec!["we will proceed"]
        );
    }

    #[test]
    fn a_quotation_set_as_its_own_sentence_keeps_its_words() {
        let original = "It shifted from \"can I afford to publish this book\" to \"will anyone buy it,\" lowering the stakes.";
        let edited = "It changed from \"Can I afford to publish this book?\" to \"Will anyone buy it?\" This lowered the stakes.";
        assert!(!missing(original, edited).contains_key("quotation"));
        assert!(!added(original, edited).contains_key("quotation"));
        // The words still have to match.
        assert_eq!(
            missing("Asked 'can we stop'.", "Asked 'Can we start?'.")["quotation"],
            vec!["can we stop"]
        );
    }

    #[test]
    fn restyling_or_reflowing_a_quotation_changes_nothing() {
        let original = "He said \"it isn't over,\" and left.";
        for edited in [
            "He said 'it isn't over', and left.",
            "He said \u{201C}it isn\u{2019}t over\u{201D}, and left.",
            "He said \u{2018}it isn\u{2019}t\nover\u{2019}, and left.",
        ] {
            assert!(
                !missing(original, edited).contains_key("quotation"),
                "{edited}"
            );
        }
    }

    #[test]
    fn an_apostrophe_is_no_quotation_mark() {
        let plain: Vec<String> = Vec::new();
        assert_eq!(quotations("It's the dogs' bowl, and 5\" wide."), plain);
        assert_eq!(quotations("Says 'don't stop' twice."), vec!["don't stop"]);
        assert!(missing("It was rock 'n' roll.", "It was rock and roll.").is_empty());
        let (decade, edit) = (
            "The '90s inspired the artists' work.",
            "The '90s shaped the artists' work.",
        );
        assert!(!missing(decade, edit).contains_key("quotation"));
        assert_eq!(
            quotations("Said \"90s music\" and '90 per cent'."),
            vec!["90s music", "90 per cent"]
        );
        assert_eq!(
            quotations("Said \u{201C}90s music\u{201D}."),
            vec!["90s music"]
        );
    }

    #[test]
    fn a_quotation_can_follow_a_colon_or_dash() {
        assert_eq!(quotations("He said:\u{201C}stop\u{201D}"), vec!["stop"]);
        assert_eq!(
            quotations("Then\u{2014}'stop now'\u{2014}he left."),
            vec!["stop now"]
        );
    }

    #[test]
    fn a_stray_mark_stops_at_its_paragraph_and_code_is_left_out() {
        assert_eq!(
            quotations("He said 'hello\n\nThen 'bye' came."),
            vec!["bye"]
        );
        assert_eq!(
            quotations("He said 'hello\r\n\r\nThen 'bye' came."),
            vec!["bye"]
        );
        assert_eq!(quotations("Use `'x'` here, and ''."), Vec::<String>::new());
    }

    #[test]
    fn reports_dropped_numbers_code_urls_and_negations() {
        let original = "Over 3,000 records, up to 4 at once. Run `make test`. See https://example.com/a. Exports must not include deleted accounts.";
        let edited = "Over 3,000 records. Run tests. Exports should include accounts.";
        let m = missing(original, edited);
        assert_eq!(m["number"], vec!["4"]);
        assert_eq!(m["code"], vec!["make test"]);
        assert_eq!(m["url"], vec!["https://example.com/a"]);
        assert_eq!(
            m["meaning word"],
            vec![
                "'not' (1 before, 0 after)",
                "'must' (1 before, 0 after)",
                "'up to' (1 before, 0 after)"
            ]
        );
    }

    #[test]
    fn reports_changed_quantifiers_modals_and_bounds() {
        let original =
            "Some users may see over 3,000 errors, up to 4 at once, and should retry three times.";
        let edited = "All users must see 3,000 errors, 4 at once, and must retry 3 times.";
        let m = missing(original, edited);
        assert!(!m.contains_key("number"), "three and 3 are the same number");
        assert_eq!(
            m["meaning word"],
            vec![
                "'may' (1 before, 0 after)",
                "'some' (1 before, 0 after)",
                "'should' (1 before, 0 after)",
                "'up to' (1 before, 0 after)",
                "'over N' (1 before, 0 after)"
            ]
        );
        let a = added(original, edited);
        assert!(!a.contains_key("number"));
        assert_eq!(
            a["meaning word"],
            vec!["'must' (0 before, 2 after)", "'all' (0 before, 1 after)"]
        );
    }

    #[test]
    fn link_labels_keep_their_meaning_words() {
        let m = missing(
            "See [all](https://example.com/a) docs. It is [not](https://example.com/b) final.",
            "See [some](https://example.com/a) docs. It is [now](https://example.com/b) final.",
        );
        assert_eq!(
            m["meaning word"],
            vec!["'not' (1 before, 0 after)", "'all' (1 before, 0 after)"]
        );
    }

    #[test]
    fn phrases_do_not_cross_punctuation() {
        let original = "The service is up. To confirm, run a check.";
        let edited = "The service is up. Run a check to confirm.";
        assert!(missing(original, edited).is_empty());
        assert!(added(original, edited).is_empty());
    }

    #[test]
    fn links_and_leading_decimal_points_do_not_split_phrases() {
        let m = missing(
            "Allow up [to](https://example.com) five retries over .5 seconds apart.",
            "Allow five retries .5 seconds apart.",
        );
        assert_eq!(
            m["meaning word"],
            vec![
                "'up to' (1 before, 0 after)",
                "'over N' (1 before, 0 after)"
            ]
        );
    }

    #[test]
    fn double_backtick_code_and_urls_hold_no_meaning_or_number_words() {
        let m = missing(
            "Run ``can --all`` from https://example.com/two-step today.",
            "Run ``may`` from https://example.com/one-step today.",
        );
        assert!(!m.contains_key("meaning word"), "{m:?}");
        assert!(!m.contains_key("number"), "{m:?}");
        assert_eq!(m["code"], vec!["can --all"]);
    }

    #[test]
    fn number_words_match_numerals_and_over_needs_a_number() {
        let original = "Run two checks over the weekend; twelve passed.";
        let edited = "Run 2 checks at the weekend; 12 passed.";
        assert!(missing(original, edited).is_empty());
        assert!(added(original, edited).is_empty());
    }

    #[test]
    fn a_faithful_edit_reports_nothing() {
        let original = "Due on 15 April. It may not run on Windows; see `--force`.";
        let edited = "It may not run on Windows (see `--force`). Due on 15 April.";
        assert!(missing(original, edited).is_empty());
        assert!(added(original, edited).is_empty());
    }

    #[test]
    fn reports_invented_figures_links_code_and_obligations() {
        let original = "Refund the fee. See the policy.";
        let edited = "You must refund the $1,200 fee within 14 days. See https://example.com/p and run `refund --all`.";
        let a = added(original, edited);
        assert_eq!(a["number"], vec!["$1,200", "14"]);
        assert_eq!(a["url"], vec!["https://example.com/p"]);
        assert_eq!(a["code"], vec!["refund --all"]);
        assert_eq!(a["meaning word"], vec!["'must' (0 before, 1 after)"]);
        assert!(missing(original, edited).is_empty());
    }

    #[test]
    fn reports_changed_magnitudes_and_units_once() {
        let m = missing(
            "Revenue was $47.3 million. The site is 150 km away.",
            "Revenue was $47.3 billion. The site is 150 miles away.",
        );
        assert_eq!(m["quantity"], vec!["47.3 million", "150 km"]);
        assert!(!m.contains_key("number"), "{m:?}");
        let a = added(
            "Revenue was $47.3 million. The site is 150 km away.",
            "Revenue was $47.3 billion. The site is 150 miles away.",
        );
        assert_eq!(a["quantity"], vec!["47.3 billion", "150 mile"]);
    }

    #[test]
    fn quantity_spellings_match_and_a_dropped_number_reports_once() {
        for (original, edited) in [
            ("Revenue was $47.3M.", "Revenue was $47.3 million."),
            ("Allow 3 days.", "Allow a 3-day window, or three days."),
            ("It weighs 5kg.", "It weighs 5 kilograms."),
            ("Fees of 2bn.", "Fees of 2 billion."),
        ] {
            assert!(missing(original, edited).is_empty(), "{original}");
            assert!(added(original, edited).is_empty(), "{original}");
        }
        let lower_case_m = missing("A 5m cable.", "A 5M cable.");
        assert_eq!(lower_case_m["quantity"], vec!["5 m"]);
        let m = missing("Revenue was $47.3 million.", "Revenue rose.");
        assert_eq!(m["number"], vec!["$47.3"]);
        assert!(!m.contains_key("quantity"), "{m:?}");
    }

    #[test]
    fn reports_a_dropped_weekday_and_reads_plurals_as_the_day() {
        let original = "The trackers close on Thursday. Backups run on Sundays.";
        let m = missing(
            original,
            "The trackers close soon. Backups run every Sunday.",
        );
        assert_eq!(m["weekday"], vec!["Thursday"]);
        let a = added(
            original,
            "The trackers close on Friday. Backups run on Sundays.",
        );
        assert_eq!(a["weekday"], vec!["Friday"]);
        // Only the capitalised day names count, as whole words.
        assert!(!missing("A sunday drive.", "A drive.").contains_key("weekday"));
        assert!(!missing("Sundayland opens.", "It opens.").contains_key("weekday"));
        assert_eq!(
            missing(
                "Thursday's draft covers Monday-Friday.",
                "The draft covers it."
            )["weekday"],
            vec!["Thursday", "Monday", "Friday"]
        );
    }

    #[test]
    fn the_report_lists_a_possible_reversal_to_check_outside_code() {
        // A negation inside code is not prose.
        let lines = report(
            "Pass `--not cached` to the tool.",
            "Pass `--cached` to the tool.",
            false,
        )
        .lines;
        assert!(
            !lines.iter().any(|l| l.starts_with("check reversal:")),
            "{lines:?}"
        );
        let lines = report("Do not delete the cache.", "Delete the cache.", true).lines;
        assert!(
            lines.contains(
                &"check reversal: 'delete' is no longer negated in \"Delete the cache.\""
                    .to_owned()
            ),
            "{lines:?}"
        );
    }

    #[test]
    fn a_time_on_the_hour_matches_the_hour_alone() {
        let m = missing(
            "Stop after 5:00 p.m. on Friday.",
            "Stop after 5pm on Friday.",
        );
        assert!(!m.contains_key("number"), "{m:?}");
        // A changed hour or minutes is a dropped time, whichever text has the minutes.
        for (original, edited, dropped) in [
            ("Meet at 5:30 pm.", "Meet at 5 pm.", "5:30"),
            ("Meet at 5:00.", "Meet at 5:30.", "5"),
            ("Meet at 5:00.", "Meet at 6:00.", "5"),
        ] {
            assert_eq!(missing(original, edited)["number"], vec![dropped]);
        }
        // Without 2 digits after the colon, it is not a time.
        assert_eq!(
            missing("A 16:9 screen.", "A screen.")["number"],
            vec!["16", "9"]
        );
    }

    #[test]
    fn a_colon_number_is_a_time_only_in_a_time_context() {
        for (original, edited) in [
            ("Stop by 5:00 p.m.", "Stop by 5 p.m."),
            ("Call between 6:00 and 8:00 AM.", "Call between 6 and 8 am."),
            ("Open from 6:00 PM to 8:00.", "Open from 6 PM to 8."),
            ("The ratio is 5:30.", "The ratio is 5 to 30."),
        ] {
            assert!(
                !missing(original, edited).contains_key("number"),
                "{original} -> {edited}"
            );
        }
        for (original, edited, dropped) in [
            ("The ratio is 5:00.", "The ratio is 5.", "00"),
            ("Read John 5:30.", "Read John 5:31.", "30"),
            ("Start at 5:30:15.", "Start at 5:30:16.", "15"),
            // 'and' or 'to' after a number that is not a time makes no time.
            (
                "We offer a 3:15 and 4:00 slot.",
                "We offer a 3:15 and 4 slot.",
                "00",
            ),
            (
                "The ratio 2:30 to 3:15 held.",
                "The ratio 2:30 to 3:14 held.",
                "15",
            ),
        ] {
            assert_eq!(missing(original, edited)["number"], vec![dropped]);
        }
    }

    #[test]
    fn reports_a_changed_month_and_reads_dated_may_as_a_month() {
        let original = "The contract ends on 3 March 2027.";
        let edited = "The contract ends on 3 May 2027.";
        let m = missing(original, edited);
        assert_eq!(m["month"], vec!["March"]);
        assert!(!m.contains_key("meaning word"), "{m:?}");
        let a = added(original, edited);
        assert_eq!(a["month"], vec!["May"]);
        assert!(!a.contains_key("meaning word"), "{a:?}");
        assert_eq!(
            missing("It may run on 3 May.", "It runs on 3 May.")["meaning word"],
            vec!["'may' (1 before, 0 after)"]
        );
        assert!(missing("Due 3 Sept.", "Due 3 September.").is_empty());
        assert!(!missing("March on. May I?", "Go on. Ask.").contains_key("month"));
    }

    #[test]
    fn reports_dropped_hedges_commitments_conditions_and_order() {
        let m = missing(
            "Costs rose about 50%. It will likely pass if tested. Pay before 3 March.",
            "Costs rose 50%. It passes when tested. Pay after 3 March.",
        );
        assert_eq!(
            m["meaning word"],
            vec![
                "'will' (1 before, 0 after)",
                "'if' (1 before, 0 after)",
                "'before' (1 before, 0 after)",
                "'likely' (1 before, 0 after)",
                "'about N' (1 before, 0 after)"
            ]
        );
        assert!(missing("Ask about the fee.", "Ask the fee.").is_empty());
    }

    #[test]
    fn required_style_edits_are_not_drops_or_additions() {
        for (original, edited) in [
            (
                "We processed 1000 invoices.",
                "We processed 1,000 invoices.",
            ),
            ("Costs rose 5 per cent.", "Costs rose 5%."),
            ("Costs rose 5 percent.", "Costs rose 5%."),
            ("Costs rose five per cent.", "Costs rose 5%."),
            (
                "1. Open the file.\n2) Save it.",
                "Open the file, then save it.",
            ),
        ] {
            assert!(missing(original, edited).is_empty(), "{original}");
            assert!(added(original, edited).is_empty(), "{original}");
        }
        assert_eq!(
            missing("Costs rose 5%.", "Costs rose 5.")["number"],
            vec!["5%"]
        );
        assert_eq!(
            missing("Items 1,2,3 failed.", "Items 123 failed.")["number"],
            vec!["1,2,3"]
        );
        assert_eq!(
            missing("In 2026. It ran.", "It ran.")["number"],
            vec!["2026"]
        );
    }

    #[test]
    fn a_hyphenated_number_word_matches_its_numeral() {
        for (original, edited) in [
            ("A five-day window.", "A 5-day window."),
            ("A 5-day window.", "A five-day window."),
        ] {
            assert!(missing(original, edited).is_empty(), "{original}");
            assert!(added(original, edited).is_empty(), "{original}");
        }
        assert_eq!(
            missing("A five-day window.", "A 5-week window.")["quantity"],
            vec!["5 day"]
        );
    }

    #[test]
    fn bytes_and_bits_are_different_units() {
        assert_eq!(
            missing("Send 100 MB.", "Send 100 Mb.")["quantity"],
            vec!["100 MB"]
        );
        assert!(missing("Send 100 MB.", "Send 100 megabytes.").is_empty());
        assert!(missing("Send 100 Mb.", "Send 100 megabits.").is_empty());
    }

    #[test]
    fn a_name_is_not_a_modal() {
        for original in ["Will Smith signed the plan.", "May Parker signed the plan."] {
            let m = missing(original, "The plan was signed.");
            assert!(!m.contains_key("meaning word"), "{m:?}");
        }
        assert_eq!(
            missing("It will pass.", "It passes.")["meaning word"],
            vec!["'will' (1 before, 0 after)"]
        );
        for (original, word) in [("May I leave?", "may"), ("Will you attend?", "will")] {
            assert_eq!(
                missing(original, "Please confirm.")["meaning word"],
                vec![format!("'{word}' (1 before, 0 after)")],
                "{original}"
            );
        }
        assert!(names("May I leave?", "Please confirm.").is_empty());
        assert_eq!(
            missing("Will Smith will sign.", "Will Smith signs.")["meaning word"],
            vec!["'will' (1 before, 0 after)"]
        );
    }

    #[test]
    fn equivalent_hedges_match_and_a_dropped_hedge_reports() {
        for hedge in ["approximately", "roughly", "around"] {
            let hedged = format!("Costs rose {hedge} 50%.");
            assert!(
                missing(&hedged, "Costs rose about 50%.").is_empty(),
                "{hedge}"
            );
            assert!(
                added(&hedged, "Costs rose about 50%.").is_empty(),
                "{hedge}"
            );
            assert_eq!(
                missing(&hedged, "Costs rose 50%.")["meaning word"],
                vec!["'about N' (1 before, 0 after)"],
                "{hedge}"
            );
        }
        assert!(missing("Walk around 3 sites.", "Walk 3 sites.").contains_key("meaning word"));
        assert_eq!(
            missing("Roughly half left.", "Half left.")["meaning word"],
            vec!["'roughly' (1 before, 0 after)"]
        );
    }

    #[test]
    fn a_tab_after_a_list_marker_is_still_a_marker() {
        assert!(missing("1.\tOpen it.\n2)\tSave it.", "Open it, then save it.").is_empty());
    }

    #[test]
    fn names_are_advisory_and_ignore_a_leading_common_word() {
        for line in ["We paid Kauri **Lane**(NSW).", "We paid Kauri _Lane_(NSW)."] {
            assert!(names(line, line).is_empty(), "{line}");
        }
        assert_eq!(
            names("We paid Kauri Lane(NSW).", "We paid Kauri Lane(Vic)."),
            ["Kauri Lane(NSW)"]
        );
        assert!(names("We paid Kauri Lane(NSW).", "Kauri Lane(NSW)'s fee.").is_empty());
        assert!(names("We paid Kauri Lane(NSW).", "Kauri Lane(NSW)\u{2019}s fee.").is_empty());
        let east = "We paid Kauri Lane(NSW)(East).";
        let west = "We paid Kauri Lane(NSW)(West).";
        assert!(!names(east, west).is_empty());
        assert!(!names(west, east).is_empty());
        assert_eq!(
            names(
                "Priya Nair approved it. The Audit Committee met.",
                "It was approved."
            ),
            vec!["Priya Nair", "Audit Committee"]
        );
        assert!(names("Priya Nair approved it.", "**Priya Nair** signed off.").is_empty());
        assert!(names("The file is here. Run it.", "Here it is.").is_empty());
        assert!(
            names(
                "## Key Changes
**Improved Reliability** added.",
                "Added."
            )
            .is_empty()
        );
        assert!(
            names(
                "Ended
Priya said.",
                "Priya said."
            )
            .is_empty()
        );
        assert!(names("Enhanced Caching Now Implemented Here.", "Cached.").is_empty());
    }

    #[test]
    fn a_name_is_kept_inside_marks_a_possessive_or_a_longer_name() {
        let kept = |edited: &str| names("We asked Priya Nair and Sean O'Brien.", edited);
        for edited in [
            "(Priya Nair) asked Sean O'Brien.",
            "Priya Nair\u{2019}s and Sean O'Brien's notes.",
            "Dr Priya Nair-Smith met Sean O'Brien.",
            "Ask Priya\n  Nair, then Mr Sean O'Brien.",
        ] {
            assert!(kept(edited).is_empty(), "{edited}: {:?}", kept(edited));
        }
        // A name split by a mark or grown into another word is not kept.
        assert_eq!(
            kept("Priya, Nair met Sean O'Briens."),
            vec!["Priya Nair", "Sean O'Brien"]
        );
        assert!(names("Met The Audit Committee.", "The Audit Committee met.").is_empty());
        assert_eq!(
            names("Met The Audit Committee.", "The Audit Committees met."),
            vec!["Audit Committee"]
        );
    }

    #[test]
    fn checks_many_names_in_linear_time() {
        // Each name was looked for in the whole edit, so 16 times the names took 240 to 360
        // times as long; a set of the edit's word runs gives 16 to 23 times on Linux and
        // once reached 35 on a macOS runner. The bound sits midway between linear and quadratic
        // on a log scale: 16 times 4, or 256 over 4.
        let fastest = |items: usize| {
            let text: String = (0..items).map(|n| format!("Alpha{n} Beta{n}. ")).collect();
            (0..3)
                .map(|_| {
                    let start = std::time::Instant::now();
                    assert!(names(&text, &text).is_empty());
                    start.elapsed()
                })
                .min()
                .unwrap()
        };
        let (small, large) = (fastest(2_000), fastest(32_000));
        assert!(
            large < small * 64,
            "16 times the names took {:.1} times as long ({small:?} to {large:?})",
            large.as_secs_f64() / small.as_secs_f64()
        );
    }

    #[test]
    fn a_bold_list_marker_numbers_the_layout_but_a_changed_figure_still_reports() {
        let original = "**1. Start early**\n\n**2. Keep it quiet**";
        let edited = "1. Start early\n2. Keep it quiet";
        assert!(missing(original, edited).is_empty());
        assert!(added(original, edited).is_empty());
        let closed = "**1.** Start early\n\n__2)__ Keep it quiet";
        assert!(missing(closed, edited).is_empty());
        assert!(added(closed, edited).is_empty());
        assert_eq!(
            missing("**1.** Pay $500 now", "1. Pay $400 now")["number"],
            vec!["$500"]
        );
        assert_eq!(
            missing("**1. Pay $500 now**", "1. Pay $400 now")["number"],
            vec!["$500"]
        );
        assert_eq!(
            missing("**3 of 4** passed.", "**2 of 4** passed.")["number"],
            vec!["3"]
        );
    }

    #[test]
    fn every_negative_contraction_counts_as_not() {
        for original in [
            "The build didn't pass.",
            "The fee wasn't paid.",
            "It won't ship.",
        ] {
            assert_eq!(
                missing(
                    original,
                    &original.replace("n't", "").replace("wo ", "will ")
                )["meaning word"],
                vec!["'not' (1 before, 0 after)"],
                "{original}"
            );
        }
        assert!(missing("Do not deploy.", "Don't deploy.").is_empty());
        assert!(added("Do not deploy.", "Don't deploy.").is_empty());
        assert!(missing("It can\u{2019}t run.", "It can not run.").is_empty());
        assert_eq!(
            added("The build passed.", "The build didn't pass.")["meaning word"],
            vec!["'not' (0 before, 1 after)"]
        );
    }

    #[test]
    fn a_negative_contraction_keeps_its_modal() {
        for (original, edited) in [
            ("We can't pay.", "We cannot pay."),
            ("We can't pay.", "We can not pay."),
            ("We won't pay.", "We will not pay."),
            ("You shouldn't pay.", "You should not pay."),
        ] {
            for (a, b) in [(original, edited), (edited, original)] {
                assert!(missing(a, b).is_empty(), "{a} to {b}");
                assert!(added(a, b).is_empty(), "{a} to {b}");
            }
        }
        for (original, edited, lost, gained) in [
            ("We can't pay.", "We won't pay.", "can", "will"),
            ("We won't pay.", "We can't pay.", "will", "can"),
            ("We can't pay.", "We will not pay.", "can", "will"),
            ("We won't pay.", "We cannot pay.", "will", "can"),
        ] {
            assert_eq!(
                missing(original, edited)["meaning word"],
                vec![format!("'{lost}' (1 before, 0 after)")],
                "{original} to {edited}"
            );
            assert_eq!(
                added(original, edited)["meaning word"],
                vec![format!("'{gained}' (0 before, 1 after)")],
                "{original} to {edited}"
            );
        }
    }

    #[test]
    fn sign_brackets_and_currency_belong_to_the_value() {
        for (original, edited, dropped) in [
            ("It costs $500.", "It costs £500.", "$500"),
            ("Pay US$5.", "Pay A$5.", "US$5"),
            ("Growth was -3%.", "Growth was 3%.", "-3%"),
            ("A loss of (1,200).", "A loss of 1,200.", "-1,200"),
            ("A loss of ($250).", "A loss of $250.", "-$250"),
            ("A refund of $250.", "A refund of ($250).", "$250"),
            ("Margin was (5%).", "Margin was -5%.", "5%"),
        ] {
            assert_eq!(
                missing(original, edited)["number"],
                vec![dropped],
                "{original}"
            );
        }
        assert_eq!(
            added("It costs $500.", "It costs £500.")["number"],
            vec!["£500"]
        );
        for (original, edited) in [
            ("Growth was \u{2212}3%.", "Growth was -3%."),
            ("A loss of (1,200).", "A loss of -1,200."),
            ("A loss of ($250).", "A loss of -$250."),
            ("It costs $ 27.99.", "It costs $27.99."),
            ("A loss of -$12,000.", "A loss of -$12000."),
            (
                "Read pages 2-3 on COVID-19.",
                "Read pages 2 to 3 on COVID 19.",
            ),
            ("See note (3).", "See note 3."),
            ("Margin was (5%).", "Margin was 5%."),
            (
                "Turnout was high (62%) this year.",
                "Turnout was high at 62% this year.",
            ),
            ("The ratio (2.5) held.", "The ratio 2.5 held."),
            ("Growth was (1,200%).", "Growth was 1,200%."),
        ] {
            assert!(missing(original, edited).is_empty(), "{original}");
            assert!(added(original, edited).is_empty(), "{original}");
        }
    }

    #[test]
    fn time_temperature_mass_and_volume_units_are_quantities() {
        for (original, edited, dropped) in [
            ("Latency is 200 ms.", "Latency is 200 s.", "200 ms"),
            ("Latency is 200ms.", "Latency is 200s.", "200 ms"),
            ("Store below 25 °C.", "Store below 25 °F.", "25 °C"),
            ("Store below 25°C.", "Store below 25°F.", "25 °C"),
            (
                "Store below 25 degrees Celsius.",
                "Store below 25 degrees Fahrenheit.",
                "25 °C",
            ),
            ("Take 5 mg daily.", "Take 5 g daily.", "5 mg"),
            ("Add 2 L of water.", "Add 2 mL of water.", "2 L"),
        ] {
            assert_eq!(
                missing(original, edited)["quantity"],
                vec![dropped],
                "{original}"
            );
        }
        for (original, edited) in [
            ("Latency is 200 ms.", "Latency is 200 milliseconds."),
            ("Take 5 g daily.", "Take 5 grams daily."),
            ("Store below 25 degrees Celsius.", "Store below 25 °C."),
            ("Add 2 L of water.", "Add 2 litres of water."),
        ] {
            assert!(missing(original, edited).is_empty(), "{original}");
        }
        assert!(
            !missing("In 2026 Ms Arbuckle filed.", "In 2026 she filed.").contains_key("quantity"),
            "titled 'Ms' after a year must not count as milliseconds when dropped"
        );
        assert!(
            !added("In 2026 she filed.", "In 2026 Ms Arbuckle filed.").contains_key("quantity"),
            "titled 'Ms' after a year must not count as milliseconds when added"
        );
    }

    #[test]
    fn a_currency_word_matches_its_mark_and_every_mark_is_its_own() {
        for (original, edited) in [
            ("Revenue was $30 billion.", "Revenue was 30 billion dollar."),
            ("It costs $30.", "It costs 30 dollars."),
            ("It costs €5.", "It costs 5 euros."),
            ("It costs ¥500.", "It costs 500 yen."),
            ("It costs £5.", "It costs 5 pounds."),
            ("It weighs 10 lb.", "It weighs 10 pounds."),
            (
                "It costs £5 and needs 2 pounds of flour.",
                "It costs £5 and needs 2 lb of flour.",
            ),
            ("It costs $5-10.", "It costs 5-10 dollars."),
            ("It costs $5 to $10.", "It costs 5 to 10 dollars."),
            ("Prices run from $5 to 10.", "Prices run from $5 to $10."),
            (
                "Prices are between $5 and 10.",
                "Prices are between $5 and $10.",
            ),
            (
                "I donated $50 to 3 charities.",
                "I donated $50 each to 3 charities.",
            ),
            (
                "The fee is $5 and 2 forms are needed.",
                "The fee is $5; 2 forms are needed.",
            ),
            (
                "Prices run from $5 to 10 euros.",
                "Prices run from $5 to €10.",
            ),
            (
                "The fee is $5 and 10 kg of luggage.",
                "The fee is $5; 10 kg of luggage.",
            ),
            (
                "Revenue was $5 to 10 billion.",
                "Revenue was $5 billion to 10 billion.",
            ),
        ] {
            assert!(missing(original, edited).is_empty(), "{original}");
            assert!(added(original, edited).is_empty(), "{original}");
        }
        // A currency word in the next sentence names no currency.
        let next_sentence = missing(
            "Pay 30. Dollars are scarce.",
            "Pay 30 now. Dollars are scarce.",
        );
        assert!(next_sentence.is_empty(), "{next_sentence:?}");
        for (original, edited, dropped) in [
            ("It costs ₹500.", "It costs ₩500.", "₹500"),
            ("It costs $30.", "It costs 30 euros.", "$30"),
            ("It costs £5.", "It costs 5 lb.", "£5"),
            (
                "Prices run from $5 to 10 euros.",
                "Prices run from $5 to $10.",
                "€10",
            ),
        ] {
            assert_eq!(
                missing(original, edited)["number"],
                vec![dropped],
                "{original}"
            );
        }
    }

    #[test]
    fn both_bounds_of_a_range_carry_its_unit() {
        for (original, edited) in [
            ("Bake for 45 to 60 minutes.", "Bake for 45-60 minutes."),
            (
                "Bake for 45 to 60 minutes.",
                "Bake for 45\u{2013}60 minutes.",
            ),
            ("Add 30 to 60 grams of salt.", "Add 30-60 grams of salt."),
            ("Allow 2-3 hours.", "Allow between 2 and 3 hours."),
            ("Allow 2-3 days.", "Allow 2 or 3 days."),
            // A spaced dash, and a lower bound whose hyphen waits for the upper's unit.
            ("Add 30 to 60 grams.", "Add 30 \u{2014} 60 grams."),
            ("Add 30 to 60 grams.", "Add 30 \u{2013} 60 grams."),
            ("Add 30 to 60 grams.", "Add 30 - 60 grams."),
            ("Rides of 45 to 60 minutes.", "A 45- to 60-minute ride."),
        ] {
            for (from, to) in [(original, edited), (edited, original)] {
                assert!(missing(from, to).is_empty(), "{from}");
                assert!(added(from, to).is_empty(), "{from}");
            }
        }
        assert_eq!(
            missing("Bake for 45-60 minutes.", "Bake for 45-60 hours.")["quantity"],
            vec!["45 minute", "60 minute"]
        );
        assert_eq!(
            missing("Add 5-10 kg.", "Add 5 to 10 g.")["quantity"],
            vec!["5 kg", "10 kg"]
        );
        // A date or phone number is no range, so the word after it is no unit of its parts.
        let dated = added(
            "Due 2026-11-14. Call 0400-123-456.",
            "Due 2026-11-14 hours. Call 0400-123-456 minutes.",
        );
        assert!(dated.is_empty(), "{dated:?}");
    }

    #[test]
    fn a_long_chain_of_ranges_reads_one_step_ahead() {
        let chain = "1 to ".repeat(50_000) + "1 km";
        assert!(missing(&chain, &chain).is_empty());
    }

    #[test]
    fn compares_many_numbers_in_linear_time() {
        // Each number was looked for in a list of every kept one, so 16 times the numbers took
        // about 60 times as long in a debug build and 145 in a release build. Hash sets give
        // about 16 to 19 times; the fastest of 3 runs keeps a busy machine from deciding the ratio.
        let fastest = |items: usize| {
            let text: String = (0..items).map(|n| format!("{n} ")).collect();
            (0..3)
                .map(|_| {
                    let start = std::time::Instant::now();
                    assert_eq!(report(&text, &text, false).lines.len(), 2);
                    start.elapsed()
                })
                .min()
                .unwrap()
        };
        let (small, large) = (fastest(2_000), fastest(32_000));
        assert!(
            large < small * 32,
            "16 times the numbers took {:.1} times as long ({small:?} to {large:?})",
            large.as_secs_f64() / small.as_secs_f64()
        );
    }

    #[test]
    fn loose_lists_a_lost_frequency_quantifier_or_hedge_to_check_without_failing() {
        let (original, edited) = (
            "Users can often export some reports, and it will likely work.",
            "Users export reports, and it works.",
        );
        // By default each loss fails; under `--loose` each is listed to check.
        let strict = report(original, edited, false);
        assert!(strict.dropped, "{:?}", strict.lines);
        let loosened = report(original, edited, true);
        assert!(!loosened.dropped, "{:?}", loosened.lines);
        for word in ["some", "can", "will", "likely", "often"] {
            let line = format!("check meaning word: '{word}' (1 before, 0 after)");
            assert!(
                loosened.lines.contains(&line),
                "{line}: {:?}",
                loosened.lines
            );
        }
        // A swap passes, but its added word fails `--strict`.
        for (original, edited) in [
            ("All users qualify.", "Some users qualify."),
            ("We can't pay.", "We won't pay."),
        ] {
            let swapped = report(original, edited, true);
            assert!(!swapped.dropped && swapped.added, "{:?}", swapped.lines);
        }
        // A narrowed quantifier fails by default and is listed to check under `--loose`.
        let line = "quantifier: narrowed in \"Some users qualify.\"".to_string();
        let narrowed = report("All users qualify.", "Some users qualify.", false);
        assert!(narrowed.lines.contains(&format!("changed {line}")));
        let loosened = report("All users qualify.", "Some users qualify.", true);
        assert!(loosened.lines.contains(&format!("check {line}")));
        // Negation, 'every', 'only', order, obligation, possibility and bounds still fail.
        for (original, edited) in [
            ("Do not deploy.", "Deploy."),
            ("Check every file.", "Check files."),
            ("Only admins edit.", "Admins edit."),
            ("Pay before Friday.", "Pay Friday."),
            ("Staff must apply.", "Staff apply."),
            ("It may rain.", "It rains."),
            ("Up to 4 run at once.", "4 run at once."),
            ("It can often fail if not tested.", "It fails if tested."),
        ] {
            let failed = report(original, edited, true);
            assert!(failed.dropped, "{original} to {edited}: {:?}", failed.lines);
        }
        let mixed = report(
            "It can often fail if not tested.",
            "It fails if tested.",
            true,
        );
        assert_eq!(
            mixed.lines[..3],
            [
                "dropped meaning word: 'not' (1 before, 0 after)",
                "check meaning word: 'can' (1 before, 0 after)",
                "check meaning word: 'often' (1 before, 0 after)",
            ]
        );
    }

    #[test]
    fn a_name_only_the_edit_has_is_listed_and_never_fails() {
        let report = report(
            "The plan was approved.",
            "The plan was approved by Jane Smith.",
            false,
        );
        assert!(
            report
                .lines
                .contains(&"check added name: Jane Smith".to_string())
        );
        assert!(!report.dropped && !report.added);
    }

    #[test]
    fn scientific_figures_and_technical_units_are_preserved() {
        // Changed exponent is caught, whilst harmless casing/sign normalisation passes.
        let changed_exp = report(
            "The threshold is 1e6 samples at 2.5e-3 mW.",
            "The threshold is 1e9 samples at 2.5e-3 mW.",
            false,
        );
        assert!(changed_exp.dropped, "{:?}", changed_exp.lines);
        assert!(
            changed_exp.lines.iter().any(|l| l.contains("1e6")),
            "{:?}",
            changed_exp.lines
        );

        let normalised = report(
            "Peak load reached 1E+6 samples and 2.5e\u{2212}3 mW.",
            "Peak load reached 1e6 samples and 2.5e-3 mW.",
            false,
        );
        assert!(
            !normalised.dropped && !normalised.added,
            "{:?}",
            normalised.lines
        );

        // Attached technical units catch unit-only changes (KiB vs MiB, ns vs µs, mW vs MW, GHz vs MHz).
        for (original, edited) in [
            ("Cache limit is 512KiB.", "Cache limit is 512MiB."),
            ("Latency stayed under 250ns.", "Latency stayed under 250µs."),
            ("Clock speed is 3.2GHz.", "Clock speed is 3.2MHz."),
            ("Draw was 50mW.", "Draw was 50MW."),
            ("Throughput hit 10Gbps.", "Throughput hit 10Mbps."),
            ("Output is 1.5e6Hz.", "Output is 1.5e6kHz."),
            ("Canvas is 1920px at 60fps.", "Canvas is 1920dpi at 60fps."),
        ] {
            let res = report(original, edited, false);
            assert!(res.dropped, "{original} -> {edited}: {:?}", res.lines);
        }

        // Equivalent spellings of the same technical unit are not flagged.
        let same_unit = report(
            "Latency stayed under 250 microseconds and 512 kibibytes.",
            "Latency stayed under 250µs and 512KiB.",
            false,
        );
        assert!(
            !same_unit.dropped && !same_unit.added,
            "{:?}",
            same_unit.lines
        );

        // Attached lowercase 'us' is microseconds, whilst standalone 'US' / 'us' is not.
        let attached_us = report("Latency was 250us.", "Latency was 250µs.", false);
        assert!(
            !attached_us.dropped && !attached_us.added,
            "{:?}",
            attached_us.lines
        );
        for (original, edited) in [
            ("Give 10 US states.", "Give 10 states."),
            ("Tell 2 us citizens.", "Tell 2 citizens."),
        ] {
            let prose_us = report(original, edited, false);
            assert!(
                !prose_us.dropped,
                "{original} -> {edited}: {:?}",
                prose_us.lines
            );
        }

        // A trailing decimal point or comma before 'e' is not scientific notation, even with a unit.
        let dot_e = report("See item 10.e6 here.", "See item 10 here.", false);
        assert!(!dot_e.dropped, "{:?}", dot_e.lines);
        let empty = HashSet::new();
        assert!(quantities("10.e6Hz 10,e6Hz", &empty).is_empty());
        assert_eq!(numbers("10.e6Hz 10,e6Hz", &empty), vec!["10", "10"]);

        // Case-sensitive SI prefixes and bit-vs-byte rates distinguish billionfold and 8x changes.
        for (original, edited) in [
            ("Oscillator drifts by 10mHz.", "Oscillator drifts by 10MHz."),
            ("Battery holds 50mWh.", "Battery holds 50MWh."),
            ("Draw was 2.5e-3mW.", "Draw was 2.5e-6mW."),
            ("Draw was 2.5e-3mW.", "Draw was 2.5e-3MW."),
            ("Yield rose by 1e2%.", "Yield rose by 1e3%."),
            ("Link runs at 20bps.", "Link runs at 20Bps."),
            ("Link runs at 100kbps.", "Link runs at 100kBps."),
            ("Link runs at 10Mbps.", "Link runs at 10MBps."),
            ("Link runs at 50Gbps.", "Link runs at 50GBps."),
            ("Link runs at 2Tbps.", "Link runs at 2TBps."),
            ("Buffer holds 512Kib.", "Buffer holds 512KiB."),
            ("Buffer holds 10Mib.", "Buffer holds 10MiB."),
            ("Link runs at 10gbps.", "Link runs at 10mbps."),
            ("Cache holds 10gib.", "Cache holds 10mib."),
            ("Cache holds 10mib.", "Cache holds 10MiB."),
        ] {
            let res = report(original, edited, false);
            assert!(res.dropped, "{original} -> {edited}: {:?}", res.lines);
        }
        assert_eq!(
            quantities(
                "10Mbps 10MBps 10gbps 100kbps 100kBps 10Mib 10MiB 10mib 1Tib 2Pib 3kib 4tib 5pib 6mV 7mA 8Kbps 9KBps 1Tbps 2TBps",
                &empty
            ),
            vec![
                "10 Mbps", "10 MBps", "10 Gbps", "100 kbps", "100 kBps", "10 Mib", "10 MiB",
                "10 mib", "1 Tib", "2 Pib", "3 kib", "4 tib", "5 pib", "6 mV", "7 mA", "8 kbps",
                "9 kBps", "1 Tbps", "2 TBps"
            ]
        );
        // Separate diff parity tests isolate unit-only and exponent-only changes.
        let diff_unit = crate::diff::report("Link runs at 10Mbps.\n", "Link runs at 10MBps.\n");
        assert!(diff_unit.marked > 0, "{:?}", diff_unit.lines);
        let diff_exp = crate::diff::report("Clock runs at 1e6Hz.\n", "Clock runs at 1e9Hz.\n");
        assert!(diff_exp.marked > 0, "{:?}", diff_exp.lines);
    }

    #[test]
    fn split_code_with_meta_handles_unmatched_runs_and_scales_linearly() {
        let ladder: String = (1..=400)
            .map(|n| format!("{} w\n", "`".repeat(n)))
            .collect();
        let (spans, ranges, unmatched, outside) = split_code_with_meta(&ladder);
        assert!(spans.is_empty());
        assert!(ranges.is_empty());
        assert!(unmatched);
        assert_eq!(outside, ladder);

        let (spans, ranges, unmatched, outside) = split_code_with_meta("a ``x`y`` b `z` c");
        assert_eq!(spans, ["x`y", "z"]);
        assert_eq!(ranges, [(2, 9), (12, 15)]);
        assert!(!unmatched);
        assert_eq!(outside, "a   b   c");

        let (spans, ranges, unmatched, outside) = split_code_with_meta("é ``α`` and `β");
        assert_eq!(spans, ["α"]);
        assert_eq!(ranges, [(3, 9)]);
        assert!(unmatched);
        assert_eq!(outside, "é   and `β");
    }

    #[test]
    fn dash_ranges_and_meaning_counts_cover_dense_boundaries() {
        assert!(MEANING_PHRASES.iter().all(|p| p.split(' ').count() == 2));
        assert_eq!(
            dash_ranges("45-60 10\u{2013}20 2026-11-14 a-b plain"),
            "45 to 60 10 to 20 2026-11-14 a-b plain"
        );
        let orig = Extracted::new("Up to 4 retries may run over 50 minutes; must not skip.");
        let edit = Extracted::new("Up to 4 retries run over 50 minutes; skip.");
        let m = missing_extracted(&orig, &edit);
        assert_eq!(
            m["meaning word"],
            vec![
                "'not' (1 before, 0 after)",
                "'must' (1 before, 0 after)",
                "'may' (1 before, 0 after)"
            ]
        );
    }
}
