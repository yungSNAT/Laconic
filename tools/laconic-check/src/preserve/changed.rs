// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Changes an edit makes in place, which fail by default although no protected item is lost: a
//! party replaced by a new name, 2 parties swapped, a payment reversed, dates exchanged between
//! payments and a universal quantifier narrowed. Payments pair by amount. Other checks compare
//! a sentence of the original with the sentences of the edit that pair
//! with it. Prefer the same words with only a branch changed, then the most shared content
//! words when they share at least half of the shorter one's. A sentence with no pair is new
//! and what it adds fails only under `--strict`.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use super::reversal::{QUOTED, SKIP, content, sentences, words};
use super::{
    MONTHS, NOT_NAME_WORDS, WEEKDAYS, currency_mark, is_number, meaning_tokens, split_code,
};

/// Universal quantifiers, and the narrower ones that replace them in a narrowed claim.
const UNIVERSAL: &[&str] = &["each", "every", "all"];
const NARROW: &[&str] = &["most", "some", "many"];

/// Words that end a company's name and do not say which company it is: 'Pindlewick Pty Ltd' and
/// 'Pindlewick' are one party, but 'Pindlewick Holdings Pty Ltd' is another.
const COMPANY: &[&str] = &["Pty", "Ltd", "Limited", "Inc", "Proprietary"];

const TITLES: &[&str] = &["Mr", "Ms", "Mrs", "Miss", "Mx", "Dr"];

/// Last words that mark a name as an entity's: 'Pindlewick Pty Ltd', 'Ngata Family Trust'; 'Super
/// Fund' counts as 2.
const ENTITY_ENDINGS: &[&str] = &[
    "Pty",
    "Ltd",
    "Limited",
    "Inc",
    "Proprietary",
    "Trust",
    "Nominees",
    "Holdings",
    "Partners",
];

/// Words between 2 names that only join a list, so 'A and B' to 'B and A' is no swap.
const JOINS: &[&str] = &["and", "or", "nor", "but"];

/// A run of 2 or more capitalised words in a sentence, `start..end` in its tokens.
struct Name {
    words: Vec<String>,
    /// An attached qualifier such as '(Vic)', separate so 'Ltd' still ends a company name.
    qualifier: String,
    start: usize,
    end: usize,
    /// It starts the sentence, so its first word may be capitalised only for that.
    initial: bool,
    /// A qualified name in the paired sentence can make this plain opening clear.
    plain_opening: bool,
    /// It clearly names a party, so replacing it fails: it has a title or an entity's ending,
    /// or it is outside a label in prose and either non-initial or qualified.
    clear: bool,
}

impl Name {
    /// The words that say who it is, without a company ending.
    fn core(&self) -> &[String] {
        let n = self
            .words
            .iter()
            .rposition(|w| !COMPANY.contains(&w.as_str()))
            .map_or(0, |i| i + 1);
        &self.words[..n]
    }

    fn company(&self) -> bool {
        self.core().len() < self.words.len()
    }

    /// Its core and, at the start of a sentence, the core without a first word that is not a
    /// title: 'Before Kauri Lane Pty Ltd pays' names Kauri Lane.
    fn forms(&self) -> Vec<&[String]> {
        let core = self.core();
        let mut forms = vec![core];
        if self.initial && core.len() > 1 && !TITLES.contains(&core[0].as_str()) {
            forms.push(&core[1..]);
        }
        forms
    }

    fn same(&self, other: &Name) -> bool {
        self.qualifier == other.qualifier && self.same_base(other)
    }

    /// Compare names without the branch. 2 cores cut at the start of a sentence are not
    /// compared: 'Ngata Family Trust' and 'Hika Family Trust' would both leave 'Family Trust'.
    fn same_base(&self, other: &Name) -> bool {
        self.forms().iter().enumerate().any(|(i, a)| {
            other.forms().iter().enumerate().any(|(j, b)| {
                (i == 0 || j == 0) && same_party(a, self.company(), b, other.company())
            })
        })
    }

    fn shown(&self) -> String {
        self.words.join(" ") + &self.qualifier
    }

    fn clear_in<'a>(&self, mut paired: impl Iterator<Item = &'a Name>) -> bool {
        self.clear
            || (self.plain_opening
                && paired.any(|n| n.clear && !n.qualifier.is_empty() && n.same_base(self)))
    }
}

/// Whether 2 name forms name one party: equal, or a person with and without a given name or
/// title ('Mr Ewan Teague', 'Mr Teague', 'Ewan Teague'), but never 2 different titles.
fn same_party(a: &[String], a_company: bool, b: &[String], b_company: bool) -> bool {
    let title = |n: &[String]| n.first().filter(|w| TITLES.contains(&w.as_str())).cloned();
    let given = |n: &[String]| -> HashSet<String> {
        n.iter()
            .filter(|w| !TITLES.contains(&w.as_str()))
            .cloned()
            .collect()
    };
    let (ta, tb) = (title(a), title(b));
    let person = !a_company
        && !b_company
        && (ta.is_some() || tb.is_some())
        && (ta.is_none() || tb.is_none() || ta == tb)
        && a.last() == b.last();
    let (ga, gb) = (given(a), given(b));
    a == b || (person && (ga.is_subset(&gb) || gb.is_subset(&ga)))
}

/// Whether a line is a heading or label, where no name is clear: it starts with '#', has no
/// '.', '!' or '?', or has no lower-case letter.
fn heading(line: &str) -> bool {
    line.trim_start().starts_with('#')
        || !line.contains(['.', '!', '?'])
        || !line.contains(char::is_lowercase)
}

/// Unwraps inline links, reference links, footnote marks and inline HTML tags so a link or
/// mark inside or around a multi-word name (`[Kauri](url) Lane`, `[Kauri][1] Lane`,
/// `Kauri[^1] Lane`, `Kauri<sup>1</sup> Lane`) stays one name, whilst keeping literal bracketed
/// placeholders such as `[Company Name]` and non-link parentheticals such as `Kauri Lane(NSW)`.
fn unwrap_markup(sentence: &str) -> String {
    let chars: Vec<char> = sentence.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(chars.len());
    let mut brackets: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        // Inside a word, paired stars style letters (N**S**W). Keep lone
        // stars in names such as A*STAR and whole-word marks for labels.
        if chars[i] == '*' {
            let stars = |at: usize| at + chars[at..].iter().take_while(|&&c| c == '*').count();
            let start = stars(i);
            let end = start
                + chars[start..]
                    .iter()
                    .take_while(|c| c.is_alphanumeric())
                    .count();
            let after = stars(end);
            if after - end == start - i
                && (chars[..i].last().is_some_and(|c| c.is_alphanumeric())
                    || chars.get(after).is_some_and(|c| c.is_alphanumeric()))
            {
                out.extend_from_slice(&chars[start..end]);
                i = after;
            } else {
                out.extend_from_slice(&chars[i..start]);
                i = start;
            }
            continue;
        }
        if chars[i] == '<'
            && let Some((end, mark)) = html_markup_end(&chars, i)
        {
            debug_assert!(i < end && end <= chars.len());
            out.extend(mark);
            i = end;
            continue;
        }
        if chars[i] == '[' {
            brackets.push(out.len());
            out.push('[');
            i += 1;
            continue;
        }
        if chars[i] == ']'
            && let Some(open) = brackets.pop()
        {
            if out[open..].starts_with(&['[', '^']) && chars.get(i + 1) != Some(&':') {
                out.truncate(open);
                if chars.get(i + 1) == Some(&'(') {
                    out.push(' ');
                }
                i += 1;
                continue;
            }
            if chars.get(i + 1) == Some(&'(')
                && let Some(end) = paren_end(&chars, i + 1)
            {
                out.remove(open);
                i = end;
                continue;
            }
            if chars.get(i + 1) == Some(&'[')
                && let Some(end) = ref_end(&chars, i + 1)
            {
                out.remove(open);
                i = end;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out.into_iter().collect()
}

fn paren_end(chars: &[char], open: usize) -> Option<usize> {
    let mut depth = 1usize;
    let mut j = open + 1;
    while j < chars.len() {
        match chars[j] {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(j + 1);
                }
            }
            _ => {}
        }
        j += 1;
    }
    None
}

fn ref_end(chars: &[char], open: usize) -> Option<usize> {
    let mut j = open + 1;
    while j < chars.len() {
        if chars[j] == '[' {
            return None;
        }
        if chars[j] == ']' {
            return Some(j + 1);
        }
        j += 1;
    }
    None
}

fn is_footnote_marker(inner: &[char]) -> bool {
    let mut text = String::new();
    let mut in_tag = false;
    for &c in inner {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    let bare = text
        .trim()
        .trim_matches(|c| matches!(c, '[' | ']' | '(' | ')'));
    !bare.is_empty()
        && (bare.chars().all(|c| c.is_ascii_digit())
            || bare
                .chars()
                .all(|c| matches!(c, '*' | '\u{2020}' | '\u{2021}' | '\u{00a7}' | '\u{00b6}')))
}

fn html_markup_end(chars: &[char], i: usize) -> Option<(usize, Option<char>)> {
    let closing = chars.get(i + 1) == Some(&'/');
    let mut j = i + 1 + usize::from(closing);
    if !chars.get(j).is_some_and(char::is_ascii_alphabetic) {
        return None;
    }
    let name_start = j;
    while chars
        .get(j)
        .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '-')
    {
        j += 1;
    }
    let name: String = chars[name_start..j]
        .iter()
        .collect::<String>()
        .to_ascii_lowercase();
    // An autolink (`<https://...>`, `<a@b>`) follows the label with `:` or `@`, not whitespace,
    // `/` or `>`.
    if !chars
        .get(j)
        .is_some_and(|c| c.is_whitespace() || matches!(c, '>' | '/'))
    {
        return None;
    }
    let mut quote = None;
    while j < chars.len() {
        match (quote, chars[j]) {
            (None, q @ ('"' | '\'')) => quote = Some(q),
            (Some(q), c) if c == q => quote = None,
            (None, '<') => return None,
            (None, '>') => {
                let tag_end = j + 1;
                if !closing && name == "sup" {
                    let close = chars[tag_end..].windows(6).position(|w| {
                        w.iter()
                            .zip(['<', '/', 's', 'u', 'p', '>'])
                            .all(|(c, target)| c.eq_ignore_ascii_case(&target))
                    });
                    if let Some(pos) = close {
                        let inner_end = tag_end + pos;
                        if is_footnote_marker(&chars[tag_end..inner_end]) {
                            let end = inner_end + 6;
                            return Some((end, (chars.get(end) == Some(&'(')).then_some(' ')));
                        }
                    }
                }
                // Mark emphasis only at a word boundary. A tag inside a name or its
                // qualifier must not insert a literal asterisk into its spelling.
                let emphasis = matches!(name.as_str(), "em" | "strong" | "b" | "i")
                    && if closing {
                        chars.get(tag_end).is_none_or(|c| {
                            c.is_whitespace()
                                || "(]".contains(*c)
                                || (".,;:!?".contains(*c)
                                    && !chars
                                        .get(tag_end + 1)
                                        .is_some_and(|next| next.is_alphanumeric()))
                        })
                    } else {
                        i == 0 || chars[i - 1].is_whitespace() || chars[i - 1] == '['
                    };
                return Some((tag_end, emphasis.then_some('*')));
            }
            _ => {}
        }
        j += 1;
    }
    None
}

/// The names in a sentence, after unwrapping links, footnote marks and inline tags.
#[cfg(test)]
fn names(sentence: &str, heading: bool) -> Vec<Name> {
    names_in(&unwrap_markup(sentence), heading)
}

fn ends_in_colon(token: &str) -> bool {
    token
        .trim_end_matches(|c: char| !c.is_alphanumeric() && c != ':')
        .ends_with(':')
}

/// Notes can sit inside or outside emphasis. The full stops in a sequence
/// of initials such as 'e.g.' do not finish a caption.
fn sentence_stop(token: &str) -> bool {
    let inner = super::without_notes(token).trim_matches(['*', '_']);
    let end = super::without_notes(inner)
        .trim_end_matches(|c: char| !c.is_alphanumeric() && !matches!(c, '.' | '!' | '?'));
    if let Some(stem) = end.strip_suffix('.') {
        return !stem.contains('.')
            || !stem
                .split('.')
                .all(|part| part.chars().count() == 1 && part.starts_with(char::is_alphabetic));
    }
    end.ends_with(['!', '?'])
}

/// A leading label may style each word separately. A colon confirms a caption.
/// Otherwise look for title words outside notes and stop at a sentence end.
fn leading_label_end(tokens: &[&str], first: usize) -> usize {
    let mut end = first;
    let mut open = None;
    let (mut note_subject, mut note_verb, mut clause) = (false, false, false);
    let mut payment = false;
    // A preposition alone cannot distinguish 'Fees paid to' from 'We paid for'.
    let mut words = tokens
        .iter()
        .skip(first)
        .map(|s| s.trim_matches(['*', '_']));
    let [lead, second, third] = std::array::from_fn(|_| words.next().unwrap_or_default());
    // A command can start with a capital and end with a colon just like a label.
    if (lead.eq_ignore_ascii_case("pay") || lead.eq_ignore_ascii_case("refund"))
        && (second.starts_with(currency_mark)
            || second.starts_with(char::is_numeric)
            || matches!(second, "to" | "for")
            || (capitalised_name(second) && capitalised_name(third)))
    {
        return first;
    }
    let passive = matches!(
        lead.trim_end_matches('s'),
        "Fee" | "Amount" | "Payment" | "Refund" | "Cost"
    ) && matches!(second, "paid" | "owed" | "refunded")
        && matches!(third, "to" | "by" | "from" | "for");
    let prose_word = |s: &str| s.starts_with(char::is_lowercase) && !JOINS.contains(&s);
    let (mut label_word, mut prose, mut depth) = (false, false, 0usize);
    for (i, token) in tokens.iter().enumerate().skip(first) {
        let Some(mark) = open.or_else(|| token.chars().next().filter(|c| matches!(c, '*' | '_')))
        else {
            break;
        };
        let word = token.trim_start_matches(mark);
        // A note may contain nested parentheses. Keep any prose after its
        // closing parenthesis, even when a dash joins it to the next word.
        let mut outside = word;
        if depth != 0 || word.starts_with('(') {
            // A name in one note and a status in the next are not a clause.
            if depth == 0 {
                note_subject = false;
                note_verb = false;
            }
            outside = "";
            for (j, c) in word.char_indices() {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    outside = &word[j + c.len_utf8()..];
                    if !outside.starts_with('(') {
                        break;
                    }
                    outside = "";
                }
            }
            // A status like '(paid)' has no subject. In a clause, look for
            // prose following a subject, or a payment verb on either side.
            let inner = word.trim_matches(|c: char| !c.is_alphanumeric());
            let verb = payment_action(&inner.to_ascii_lowercase()).is_some();
            clause |= note_subject && depth != 0 && prose_word(inner);
            note_subject |= !verb && inner.starts_with(char::is_uppercase);
            note_verb |= verb;
            clause |= note_subject && note_verb;
        }
        let visible = outside.trim_matches(|c: char| !c.is_alphanumeric());
        label_word |= visible.starts_with(char::is_uppercase);
        // Connecting words in a title such as 'Fees for Kauri Lane' stay
        // lower case. A verb elsewhere still identifies prose.
        prose |= prose_word(visible)
            && !matches!(
                visible,
                "for" | "by" | "of" | "to" | "from" | "at" | "in" | "on" | "with"
            );
        payment |= payment_action(visible).is_some() && !(passive && i == first + 1);
        let tail = super::without_notes(
            word.trim_end_matches(['.', ',', ';', ':', '!', '?', '-', '–', '—']),
        );
        let outside_qualifier = word.contains("*(") || word.contains("_(");
        let caption_dash = passive
            && (word.trim_end_matches(mark).ends_with(['-', '–', '—'])
                || matches!(tokens.get(i + 1).copied(), Some("-" | "–" | "—")));
        if !payment
            && (tail.ends_with(mark) || outside_qualifier)
            && (ends_in_colon(token) || caption_dash)
        {
            return i + 1;
        }
        if tail.ends_with(mark) {
            let stop = sentence_stop(tail);
            // A single word can introduce a caption ('Fig.'). A punctuated
            // clause in a note is prose, unlike a list ending in 'etc.'.
            if stop && i == first {
                label_word = false;
            } else if label_word && !prose && depth == 0 && !(stop && clause) {
                end = i + 1;
            }
            if stop && i > first {
                break;
            }
            open = None;
        } else if outside_qualifier {
            // The qualifier is outside the emphasis.
            break;
        } else {
            open = Some(mark);
        }
    }
    end
}

/// The names in a plain (markup-unwrapped) sentence: runs of capitalised words that are not
/// month or day names or in `NOT_NAME_WORDS`, ended by a possessive or a mark after a word
/// or before one. Only a title or an entity ending can make a label clear. Emphasis marks a
/// leading label, but styling a payee in the middle of prose leaves it a payee.
fn names_in(sentence: &str, heading: bool) -> Vec<Name> {
    let tokens: Vec<_> = sentence.split_whitespace().collect();
    let first = tokens.iter().position(|t| t.contains(char::is_alphabetic));
    let label_end = leading_label_end(&tokens, first.unwrap_or(0));
    let mut out = Vec::new();
    let mut run: Vec<String> = Vec::new();
    let mut after_colon = false;
    let mut close = |run: &mut Vec<String>, end: usize, after_colon: bool| {
        if run.len() >= 2 {
            let start = end - run.len();
            let initial = Some(start) == first;
            let last = run.len() - 1;
            let label = after_colon || end <= label_end;
            let token = tokens[end - 1].trim_start_matches(|c: char| !c.is_alphanumeric());
            let word = super::name_word(token);
            let qualifier = word
                .strip_prefix(&run[last])
                .filter(|s| s.starts_with('(') && s.ends_with(')'))
                .unwrap_or_default();
            let clear = !heading
                && (TITLES.contains(&run[0].as_str())
                    || ENTITY_ENDINGS.contains(&run[last].as_str())
                    || run[last - 1..] == ["Super", "Fund"]
                    || (!label && (!initial || !qualifier.is_empty())));
            out.push(Name {
                qualifier: qualifier.to_owned(),
                words: std::mem::take(run),
                start,
                end,
                initial,
                plain_opening: initial && !heading && !label && !clear,
                clear,
            });
        }
        run.clear();
    };
    for (i, token) in tokens.iter().enumerate() {
        let unmarked = token.trim_matches(['*', '_']);
        if unmarked.starts_with(|c: char| !c.is_alphanumeric()) {
            close(&mut run, i, after_colon);
        }
        let trimmed = token.trim_matches(|c: char| !c.is_alphanumeric());
        // A bracket ends the word. Closing the run collects any attached qualifier.
        let word = trimmed[..trimmed
            .find(['[', ']', '(', ')', '<', '>'])
            .unwrap_or(trimmed.len())]
            .trim_end_matches(|c: char| !c.is_alphanumeric());
        let cut = word.len() < trimmed.len();
        // A possessive, as in 'Nair's', ends the name without its 's'.
        let bare = word
            .strip_suffix('s')
            .and_then(|w| w.strip_suffix(['\'', '\u{2019}']))
            .map(|w| w.trim_end_matches(|c: char| !c.is_alphanumeric()));
        if capitalised_name(word) {
            let part = bare.unwrap_or(word);
            if TITLES.contains(&part) {
                close(&mut run, i, after_colon);
            }
            run.push(part.to_string());
        } else {
            close(&mut run, i, after_colon);
        }
        if bare.is_some() || cut || unmarked.ends_with(|c: char| !c.is_alphanumeric()) {
            close(&mut run, i + 1, after_colon);
        }
        after_colon = ends_in_colon(token) || (after_colon && !sentence_stop(token));
    }
    close(&mut run, tokens.len(), after_colon);
    out
}

struct Sentence {
    text: String,
    /// Ordered wording for matching named sentences. Keep amounts and their
    /// symbols intact, even when a currency sign stands alone.
    wording: String,
    /// Lower-case words without marks or branch qualifiers, in sentence order.
    tokens: Vec<String>,
    content: HashSet<String>,
    /// Lower-case tokens and content words outside parsed names, for pairing short sentences
    /// whose replaced party dominates `content`.
    non_name_tokens: HashSet<String>,
    non_name_content: HashSet<String>,
    universal: usize,
    narrow: usize,
    names: Vec<Name>,
}

fn parse(text: &str) -> Vec<Sentence> {
    text.lines()
        .flat_map(|line| {
            let heading = heading(line);
            sentences(line).into_iter().map(move |text| (heading, text))
        })
        .map(|(heading, text)| {
            let meaning = meaning_tokens(&text);
            // 'each' after a number is a price apiece: '$40 each'.
            let count = |set: &[&str]| {
                meaning
                    .iter()
                    .enumerate()
                    .filter(|(i, w)| {
                        set.contains(&w.as_str())
                            && !(*w == "each"
                                && i.checked_sub(1).is_some_and(|p| is_number(&meaning[p])))
                    })
                    .count()
            };
            let plain = unwrap_markup(&text);
            let names = names_in(&plain, heading);
            let mut tokens: Vec<String> = plain
                .split_whitespace()
                .map(|t| {
                    t.trim_matches(|c: char| !c.is_alphanumeric())
                        .to_lowercase()
                })
                .collect();
            let mut in_name = vec![false; tokens.len()];
            for n in &names {
                in_name[n.start..n.end].fill(true);
                if !n.qualifier.is_empty() {
                    tokens[n.end - 1] = n.words[n.words.len() - 1].to_lowercase();
                }
            }
            let mut wording = String::new();
            if !names.is_empty() {
                let mut words = plain.split_whitespace().enumerate().peekable();
                while let Some((i, word)) = words.next() {
                    // Keep the currency attached for the same comparison
                    // whether the amount is written '$50' or '$ 50'.
                    let joined;
                    let word = if word.ends_with(currency_mark)
                        && let Some((_, value)) = words
                            .next_if(|(_, next)| next.starts_with(|c: char| c.is_ascii_digit()))
                    {
                        joined = format!("{word}{value}");
                        &joined
                    } else {
                        word
                    };
                    let word = word
                        .trim_start_matches(['*', '_'])
                        .trim_end_matches(['*', '_', '.', '!', '?']);
                    if in_name[i] {
                        wording.push_str(&tokens[i]);
                    } else if let Some(mark) = word.find(currency_mark)
                        && let Some(amount) = payment_key(&word[mark..])
                    {
                        wording.push_str(&word[..mark]);
                        wording.push_str(&amount);
                    } else {
                        wording.push_str(word);
                    }
                    wording.push(' ');
                }
            }
            let non_name_tokens: HashSet<String> = tokens
                .iter()
                .zip(in_name)
                .filter(|(t, inside)| !inside && !t.is_empty())
                .map(|(t, _)| t.clone())
                .collect();
            let non_name_content: HashSet<String> = non_name_tokens
                .iter()
                .filter(|w| {
                    !SKIP.contains(&w.as_str())
                        && w.chars().count() > 2
                        && w.chars().any(char::is_alphabetic)
                })
                .cloned()
                .collect();
            Sentence {
                tokens,
                wording,
                content: content(&words(&plain))
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
                non_name_tokens,
                non_name_content,
                universal: count(UNIVERSAL),
                narrow: count(NARROW),
                names,
                text,
            }
        })
        .collect()
}

/// The sentences of both texts and, for each edit sentence, the original sentence it pairs with.
struct Pairing {
    original: Vec<Sentence>,
    edited: Vec<Sentence>,
    pairs: Vec<Option<usize>>,
}

impl Pairing {
    /// Reserve verbatim matches before comparing the remaining sentences.
    fn new(original: &str, edited: &str) -> Self {
        let (original, edited) = (parse(original), parse(edited));
        let mut unchanged: HashMap<&str, VecDeque<usize>> = HashMap::new();
        for (i, o) in original.iter().enumerate() {
            unchanged.entry(o.text.trim()).or_default().push_back(i);
        }
        // Some(None) marks a further copy after all verbatim matches are taken.
        let mut taken = vec![false; original.len()];
        let mut exact: Vec<_> = edited
            .iter()
            .map(|e| {
                unchanged
                    .get_mut(e.text.trim())
                    .map(|copies| copies.pop_front().inspect(|&i| taken[i] = true))
            })
            .collect();
        let mut by_wording: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, o) in original.iter().enumerate() {
            by_wording.entry(o.wording.as_str()).or_default().push(i);
        }
        reserve_styled_copies(&original, &edited, &mut exact, &mut taken, &by_wording);
        let mut by_tokens: HashMap<&[String], Vec<usize>> = HashMap::new();
        let mut by_content: HashMap<&str, Vec<usize>> = HashMap::new();
        let mut by_non_name_tokens: HashMap<&str, Vec<usize>> = HashMap::new();
        let mut by_non_name_content: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, o) in original.iter().enumerate() {
            if !taken[i] {
                by_tokens.entry(o.tokens.as_slice()).or_default().push(i);
            }
            for word in &o.content {
                by_content.entry(word.as_str()).or_default().push(i);
            }
            if o.names.iter().any(|n| n.clear) {
                for token in &o.non_name_tokens {
                    by_non_name_tokens
                        .entry(token.as_str())
                        .or_default()
                        .push(i);
                }
                for word in &o.non_name_content {
                    by_non_name_content
                        .entry(word.as_str())
                        .or_default()
                        .push(i);
                }
            }
        }
        let mut counts = vec![(0usize, 0usize); original.len()];
        let mut touched: Vec<usize> = Vec::new();
        let pairs = edited
            .iter()
            .zip(exact)
            .map(|(e, fixed)| {
                if let Some(Some(i)) = fixed {
                    return Some(i);
                }
                // Among payments with the same wording, keep as many of
                // the other parties' branches as possible, then prefer order.
                let best_match = |candidates: Option<&Vec<usize>>, taken: &[bool]| {
                    candidates?
                        .iter()
                        .copied()
                        .filter(|&i| !taken[i])
                        .max_by_key(|&i| {
                            let kept = original[i]
                                .names
                                .iter()
                                .zip(&e.names)
                                .filter(|(a, b)| a.words == b.words && a.qualifier == b.qualifier)
                                .count();
                            (kept, Reverse(i))
                        })
                };
                if !e.names.is_empty()
                    && let Some(i) =
                        best_match(by_wording.get(e.wording.as_str()), &taken).or_else(|| {
                            fixed
                                .is_none()
                                .then(|| best_match(by_tokens.get(e.tokens.as_slice()), &taken))
                                .flatten()
                        })
                {
                    taken[i] = true;
                    return Some(i);
                }
                // Changing NSW to Vic can produce a second copy of a Vic payment.
                // Without the same wording in an unused original, it is just a copy.
                if fixed.is_some() {
                    return None;
                }
                touched.clear();
                for word in &e.content {
                    if let Some(origs) = by_content.get(word.as_str()) {
                        for &i in origs {
                            if counts[i].0 == 0 {
                                touched.push(i);
                            }
                            counts[i].0 += 1;
                        }
                    }
                }
                let best_content = touched
                    .iter()
                    .copied()
                    .max_by(|&a, &b| counts[a].0.cmp(&counts[b].0).then_with(|| b.cmp(&a)))
                    .filter(|&i| counts[i].0 * 2 >= e.content.len().min(original[i].content.len()));
                for &i in &touched {
                    counts[i].0 = 0;
                }
                if let Some(i) = best_content {
                    return Some(i);
                }
                if !e.names.iter().any(|n| n.clear) {
                    return None;
                }
                touched.clear();
                for token in &e.non_name_tokens {
                    if let Some(origs) = by_non_name_tokens.get(token.as_str()) {
                        for &j in origs {
                            if counts[j].0 == 0 {
                                touched.push(j);
                            }
                            counts[j].0 += 1;
                        }
                    }
                }
                for word in &e.non_name_content {
                    if let Some(origs) = by_non_name_content.get(word.as_str()) {
                        for &j in origs {
                            counts[j].1 += 1;
                        }
                    }
                }
                let best_non_name = touched
                    .iter()
                    .copied()
                    .max_by(|&a, &b| {
                        counts[a]
                            .0
                            .cmp(&counts[b].0)
                            .then_with(|| counts[a].1.cmp(&counts[b].1))
                            .then_with(|| b.cmp(&a))
                    })
                    .filter(|&j| {
                        let longer = e
                            .non_name_tokens
                            .len()
                            .max(original[j].non_name_tokens.len());
                        counts[j].1 > 0 && counts[j].0 * 2 >= longer
                    });
                for &j in &touched {
                    counts[j] = (0, 0);
                }
                best_non_name
            })
            .collect();
        Pairing {
            original,
            edited,
            pairs,
        }
    }

    /// Edit sentences grouped by their paired original sentence index, built in one pass.
    fn groups(&self) -> Vec<Vec<&Sentence>> {
        let mut out = vec![Vec::new(); self.original.len()];
        for (e, pair) in self.edited.iter().zip(&self.pairs) {
            if let Some(i) = *pair {
                out[i].push(e);
            }
        }
        out
    }
}

/// Reserve sentences that moved and gained formatting at once before looking for changed ones.
fn reserve_styled_copies(
    original: &[Sentence],
    edited: &[Sentence],
    exact: &mut [Option<Option<usize>>],
    taken: &mut [bool],
    by_wording: &HashMap<&str, Vec<usize>>,
) {
    for (e, fixed) in edited.iter().zip(exact) {
        if fixed.is_some() || e.names.is_empty() {
            continue;
        }
        if let Some(candidates) = by_wording.get(e.wording.as_str()) {
            for &i in candidates {
                let o = &original[i];
                if o.names
                    .iter()
                    .map(|n| (&n.words, &n.qualifier, n.clear))
                    .eq(e.names.iter().map(|n| (&n.words, &n.qualifier, n.clear)))
                {
                    // A styled copy gets the same treatment as a verbatim one.
                    *fixed = Some((!taken[i]).then_some(i));
                    if !taken[i] {
                        taken[i] = true;
                        break;
                    }
                }
            }
        }
    }
}

/// What the edit changed in place, by kind.
pub fn changed(original: &str, edited: &str) -> BTreeMap<&'static str, Vec<String>> {
    let (_, original) = split_code(original);
    let (_, edited) = split_code(edited);
    changed_prose(&original, &edited)
}

/// What the edit changed in place, given prose already stripped of code spans and blocks.
pub(super) fn changed_prose(original: &str, edited: &str) -> BTreeMap<&'static str, Vec<String>> {
    let p = Pairing::new(original, edited);
    let groups = p.groups();
    let mut out: BTreeMap<&'static str, Vec<String>> = BTreeMap::new();
    payment_swaps(original, edited, &mut out);
    for (o, group) in p.original.iter().zip(groups) {
        let sum = |f: fn(&Sentence) -> usize| group.iter().map(|e| f(e)).sum::<usize>();
        let mut items = Vec::new();
        if sum(|s| s.universal) < o.universal
            && sum(|s| s.narrow) > o.narrow
            && let Some(e) = group.iter().find(|e| e.narrow > 0)
        {
            items.push(("quantifier", format!("narrowed in {}", quote(&e.text))));
        }
        // A qualifier on one side can identify the same opening name on the other.
        let edited_names = || group.iter().flat_map(|e| &e.names);
        let lost: Vec<_> = o
            .names
            .iter()
            .filter(|n| n.clear_in(edited_names()))
            .filter(|n| !edited_names().any(|m| m.same(n)))
            .collect();
        let added: Vec<_> = edited_names()
            .filter(|m| m.clear_in(o.names.iter()))
            .filter(|m| !o.names.iter().any(|n| n.same(m)))
            .collect();
        // Prefer the same party with a different branch over an unrelated new name.
        // Both branches may already appear elsewhere in the document.
        let branch = lost.iter().find_map(|n| {
            added
                .iter()
                .find(|m| n.qualifier != m.qualifier && n.same_base(m))
                .map(|m| (n, m))
        });
        let replacement = branch.or_else(|| {
            let n = lost.first()?;
            let m = added
                .iter()
                .find(|m| !p.original.iter().any(|s| s.names.iter().any(|n| n.same(m))))?;
            Some((n, m))
        });
        if let Some((lost, new)) = replacement {
            items.push(("name", format!("'{}' to '{}'", lost.shown(), new.shown())));
        }
        for e in &group {
            items.extend(swaps(o, e).into_iter().map(|item| ("name", item)));
        }
        items
            .into_iter()
            .for_each(|(k, v)| out.entry(k).or_default().push(v));
    }
    out
}

/// A distinct amount can tie a short payment clause to its rewrite even when
/// two sentences trade places. Ignore repeated amounts and indirect wording.
struct Payment<'a> {
    label: &'a str,
    parties: (&'a str, &'a str, &'a str),
    date: Option<String>,
}

fn payments(text: &str) -> BTreeMap<String, Option<Payment<'_>>> {
    let mut amounts = BTreeMap::new();
    for clause in text.split(['\n', ';']) {
        if !clause.contains(currency_mark) {
            continue;
        }
        let tokens: Vec<_> = clause.split_whitespace().collect();
        // A dotted month can precede a year or the next instalment.
        for words in tokens.chunk_by(|a, b| {
            !a.ends_with(['.', '!', '?'])
                || (a.ends_with('.')
                    && payment_month(a).is_some()
                    && (*b == "and" || payment_year(b).is_some()))
        }) {
            if let Some(list) = payment_list(words) {
                for (key, payment) in list {
                    amounts
                        .entry(key)
                        .and_modify(|p| *p = None)
                        .or_insert(Some(payment));
                }
            } else {
                // An unrecognised clause can still make an amount ambiguous.
                for key in words
                    .iter()
                    .filter_map(|w| payment_key(w.trim_end_matches(':')))
                {
                    amounts.insert(key, None);
                }
            }
        }
    }
    amounts
}

/// A qualified amount such as A$10 also rules out matching $10 by itself.
fn payment_key(word: &str) -> Option<String> {
    let amount = word.trim_end_matches(['.', ',', '!', '?']);
    let mark = amount.find(currency_mark)?;
    let currency = amount[mark..].chars().next()?;
    let value = &amount[mark + currency.len_utf8()..];
    if !value.starts_with(|c: char| c.is_ascii_digit())
        || !value
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, ',' | '.'))
    {
        return None;
    }
    let mut key = super::number_value(value);
    if key.contains('.') {
        key.truncate(key.trim_end_matches('0').trim_end_matches('.').len());
    }
    Some(format!("{currency}{}", key.trim_start_matches('0')))
}

/// Share the parties only when the whole list consists of payments.
fn payment_list<'a>(words: &[&'a str]) -> Option<Vec<(String, Payment<'a>)>> {
    let first = words.iter().position(|w| w.contains(currency_mark))?;
    let parties = payment_parties(&words[..first])?;
    words[first..]
        .chunk_by(|a, b| *b != "and" && !(a.ends_with(',') && b.starts_with(currency_mark)))
        .map(|part| {
            let part = part.strip_prefix(&["and"]).unwrap_or(part);
            let (amount, after) = part.split_first()?;
            if !amount.starts_with(currency_mark) {
                return None;
            }
            let label = amount.trim_end_matches(['.', ',', '!', '?']);
            let date = if after.is_empty() {
                None
            } else {
                Some(payment_date(after)?)
            };
            Some((
                payment_key(label)?,
                Payment {
                    label,
                    parties,
                    date,
                },
            ))
        })
        .collect()
}

fn payment_parties<'a>(before: &[&'a str]) -> Option<(&'a str, &'a str, &'a str)> {
    let (from, action, to) = match *before {
        [a, verb, b]
        | [
            a,
            "will" | "would" | "must" | "shall" | "can" | "should" | "may" | "might" | "could",
            verb,
            b,
        ] => (a, verb, b),
        _ => return None,
    };
    let name = |s: &str| capitalised_name(s) && s.chars().all(char::is_alphabetic);
    let action = payment_action(action)?;
    (from != to && name(from) && name(to)).then_some((from, action, to))
}

fn payment_action(word: &str) -> Option<&'static str> {
    match word {
        "pay" | "pays" | "paid" => Some("pay"),
        "owe" | "owes" | "owed" => Some("owe"),
        "refund" | "refunds" | "refunded" => Some("refund"),
        _ => None,
    }
}

fn payment_year(word: &str) -> Option<&str> {
    let year = word.trim_end_matches(['.', ',', '!', '?']);
    (year.len() == 4 && year.bytes().all(|b| b.is_ascii_digit())).then_some(year)
}

fn payment_month(word: &str) -> Option<&'static str> {
    let month = word.trim_end_matches(['.', ',', '!', '?']);
    MONTHS
        .iter()
        .find(|(spellings, _)| spellings.contains(&month))
        .map(|(_, full)| *full)
}

fn payment_date(words: &[&str]) -> Option<String> {
    let ["on", day, month, ref rest @ ..] = *words else {
        return None;
    };
    let day = day.parse::<u8>().ok().filter(|n| (1..=31).contains(n))?;
    let month = payment_month(month)?;
    match rest {
        [] => Some(format!("{day} {month}")),
        [y] => Some(format!("{day} {month} {}", payment_year(y)?)),
        _ => None,
    }
}

fn payment_swaps(original: &str, edited: &str, out: &mut BTreeMap<&'static str, Vec<String>>) {
    let edited = payments(edited);
    let mut dates = Vec::new();
    for (amount, original) in payments(original) {
        let (Some(old), Some(Some(new))) = (original, edited.get(&amount)) else {
            continue;
        };
        let amount = old.label;
        let (from, verb, to) = old.parties;
        if new.parties == (to, verb, from) {
            out.entry("payment direction")
                .or_default()
                .push(format!("{amount}: {from} and {to} swapped"));
        }
        if let (Some(a), Some(b)) = (old.date, &new.date)
            && &a != b
            && a.ends_with(|c: char| c.is_ascii_digit())
                == b.ends_with(|c: char| c.is_ascii_digit())
        {
            dates.push((amount, a, b));
        }
    }
    // Require a second amount with the opposite date change.
    let moves: HashSet<_> = dates.iter().map(|(_, a, b)| (a, *b)).collect();
    for (amount, a, b) in &dates {
        if moves.contains(&(*b, a)) {
            out.entry("payment date")
                .or_default()
                .push(format!("{amount}: {a} to {b}"));
        }
    }
}

fn capitalised_name(word: &str) -> bool {
    word.starts_with(char::is_uppercase)
        && !NOT_NAME_WORDS.contains(&word)
        && !WEEKDAYS.contains(&word)
        && !MONTHS
            .iter()
            .any(|(spellings, _)| spellings.contains(&word))
}

/// 2 names of an original sentence that an edit sentence gives in the other order with the same
/// words between them, as in 'A paid B' to 'B paid A'.
fn swaps(o: &Sentence, e: &Sentence) -> Vec<String> {
    let mut out = Vec::new();
    let find = |n: &Name| e.names.iter().find(|m| m.same(n));
    let clear: Vec<&Name> = o.names.iter().filter(|n| n.clear).collect();
    for (k, a) in clear.iter().enumerate() {
        for b in &clear[k + 1..] {
            let (Some(ea), Some(eb)) = (find(a), find(b)) else {
                continue;
            };
            let between = &o.tokens[a.end..b.start];
            let says = content(between).iter().any(|w| !JOINS.contains(w));
            if says && eb.end <= ea.start && e.tokens[eb.end..ea.start] == *between {
                out.push(format!("'{}' and '{}' swapped", a.shown(), b.shown()));
            }
        }
    }
    out
}

/// A sentence quoted, cut to `QUOTED` characters.
fn quote(sentence: &str) -> String {
    let trimmed = sentence.trim();
    let mut quoted: String = trimmed.chars().take(QUOTED).collect();
    if trimmed.chars().count() > QUOTED {
        quoted.push_str("...");
    }
    format!("{quoted:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payments_keep_their_parties_and_dates() {
        let source = "Ibis must pay Tern $1,200 on 14 June and $75 on 21 June.";
        let who = changed(
            source,
            "Tern must pay Ibis $1,200 on 14 June and $75 on 21 June.",
        );
        assert_eq!(
            who["payment direction"],
            [
                "$1,200: Ibis and Tern swapped",
                "$75: Ibis and Tern swapped"
            ]
        );
        let when = changed(
            source,
            "Ibis must pay Tern $75 on 14 Jun and $1,200 on 21 Jun.",
        );
        assert_eq!(
            when["payment date"],
            ["$1,200: 14 June to 21 June", "$75: 21 June to 14 June"]
        );
        let original = "Plover paid Wren £30.50 on 1 August. Wren paid Plover £10 on 2 August.";
        let edit = "Plover paid Wren £10 on 2 August. Wren paid Plover £30.50 on 1 August.";
        assert_eq!(changed(original, edit)["payment direction"].len(), 2);
        let years = changed(
            "Ash pays Birch $5 on 1 May 2025 and $6 on 1 May 2026.",
            "Birch must pay Ash $5 on 1 May 2026 and $6 on 1 May 2025.",
        );
        assert_eq!(years["payment date"].len(), 2);
        assert_eq!(years["payment direction"].len(), 2);
        assert_eq!(
            changed("Ibis refunds Plover $10.", "Plover refunded Ibis $10.")["payment direction"]
                .len(),
            1
        );
    }

    #[test]
    fn compare_direct_payments_across_clauses_and_currency_symbols() {
        for (before, after) in [
            (
                "Ash paid Elm $5; Elm paid Ash $6.",
                "Ash paid Elm $6; Elm paid Ash $5.",
            ),
            (
                "Ash may pay Elm $5. Elm could pay Ash $6.",
                "Ash may pay Elm $6. Elm could pay Ash $5.",
            ),
            (
                "Ash paid Elm $10. Elm paid Ash £10.",
                "Ash paid Elm £10. Elm paid Ash $10.",
            ),
        ] {
            assert_eq!(changed(before, after)["payment direction"].len(), 2);
        }
        let dates = changed(
            "Ash paid Elm $5 on 1 Jun. 2025. Elm paid Ash $6 on 1 Jun. 2026.",
            "Ash paid Elm $5 on 1 Jun. 2026. Elm paid Ash $6 on 1 Jun. 2025.",
        );
        assert_eq!(dates["payment date"].len(), 2);
    }

    #[test]
    fn instalments_share_parties_only_in_complete_payment_lists() {
        for separator in [" and ", ", and ", ", "] {
            let before = format!(
                "Ash paid Elm $5 on 1 May, $6 on 2 May{separator}$7 on 3 May. Elm paid Ash $8 on 4 May."
            );
            let after = format!(
                "Ash paid Elm $8 on 1 May, $6 on 2 May{separator}$7 on 3 May. Elm paid Ash $5 on 4 May."
            );
            let swaps = changed(&before, &after);
            assert_eq!(swaps["payment direction"].len(), 2);
            assert_eq!(swaps["payment date"].len(), 2);
        }
        let dated = changed(
            "Ash paid Elm $5 on 1 May, 2025 and $6 on 2 May, 2025.",
            "Ash paid Elm $5 on 2 May, 2025 and $6 on 1 May, 2025.",
        );
        assert_eq!(dated["payment date"].len(), 2);
        let swaps = changed(
            "Ash paid Elm $5 on 1 May and $6 on 2 May. Elm paid Ash $7 on 3 May and $8 on 4 May.",
            "Ash paid Elm $5 on 1 May and $8 on 4 May. Elm paid Ash $7 on 3 May and $6 on 2 May.",
        );
        assert_eq!(
            swaps["payment direction"],
            ["$6: Ash and Elm swapped", "$8: Elm and Ash swapped"]
        );
        let dates = changed(
            "Ash paid Elm $5 on 1 Jun. and $6 on 2 Jun.",
            "Ash paid Elm $5 on 2 Jun. and $6 on 1 Jun.",
        );
        assert_eq!(dates["payment date"].len(), 2);
        let who = changed(
            "Ash paid Elm $5. 2025 began.",
            "Elm paid Ash $5. 2025 began.",
        );
        assert_eq!(who["payment direction"].len(), 1);
    }

    #[test]
    fn repeated_values_and_unrelated_dates_are_not_payment_swaps() {
        for other in ["$1,000", "$1000.00"] {
            assert!(
                changed(
                    &format!("Ibis paid Tern {other} on 1 July. Tern paid Ibis $1000 on 2 July."),
                    &format!("Ibis paid Tern $1000 on 1 July. Tern paid Ibis {other} on 2 July."),
                )
                .is_empty()
            );
        }
        assert!(
            changed(
                "The budget was $300 on 1 May. The forecast was $400 on 2 May.",
                "The budget was $300 on 2 May. The forecast was $400 on 1 May."
            )
            .is_empty()
        );
    }

    #[test]
    fn payment_checks_allow_rewording_and_skip_uncertain_matches() {
        for (original, edit) in [
            (
                "Ash paid Elm $10. Elm paid Ash A$10: fee.",
                "Ash paid Elm A$10: fee. Elm paid Ash $10.",
            ),
            (
                "Ash paid Elm $10. Elm paid Ash A$10: fee.",
                "Ash paid Elm A$10. Elm paid Ash $10: fee.",
            ),
            (
                "Ash paid Elm $5 on 1 May, and $6 on 2 May and $7 on 3 May and $8 on 4 May were the balances.",
                "Ash paid Elm $5 on 1 May, and $6 on 3 May and $7 on 2 May and $8 on 4 May were the balances.",
            ),
            (
                "Ash paid Elm $10. Elm paid Ash A$10.",
                "Ash paid Elm A$10. Elm paid Ash $10.",
            ),
            (
                "Ash paid Elm $10 on Friday.",
                "Ash paid Elm $10 on 2 May 24.",
            ),
            ("Ash paid Elm $10 and then left.", "Ash paid Elm $10."),
            (
                "Ash paid Elm $10! Elm paid Ash $10.",
                "Ash paid Elm $10. Elm paid Ash $10!",
            ),
            (
                "Ash paid Elm $10. Elm paid Ash $010.",
                "Ash paid Elm $010. Elm paid Ash $10.",
            ),
            (
                "Ash paid Elm $10 USD. Elm paid Ash A$10.",
                "Ash paid Elm US$10. Elm paid Ash $10 AUD.",
            ),
            (
                "Ash paid Elm $5 on 1 May and $6 on 1 May 2026.",
                "Ash paid Elm $5 on 1 May 2026 and $6 on 1 May.",
            ),
            (
                "Ash paid Elm $5 on 1 May, and $6 on 2 May and $7 on 3 May were the balances.",
                "Ash paid Elm $5 on 1 May, and $6 on 3 May and $7 on 2 May were the balances.",
            ),
            (
                "Ash owes Birch $16 on 4 May.",
                "Birch is owed $16 on 4 May by Ash.",
            ),
            (
                "Ibis owes Tern $75 on 2 May and $20 on 8 May.",
                "Ibis owes Tern $20 on 8 May and $75 on 2 May.",
            ),
            (
                "Moa paid Tui $10. Tui paid Moa $10.",
                "Tui paid Moa $10. Moa paid Tui $10.",
            ),
            ("May paid Blue $40.", "Blue paid May $40."),
            ("He paid Kim $87.", "Kim paid He $87."),
            (
                "Ash paid Elm $5 on 42 May.",
                "Elm was paid $5 on 42 May by Ash.",
            ),
            ("Ana sent Kim $6.", "Kim sent Ana $6."),
            (
                "Ash paid Elm $7 on 3 April.",
                "Elm received $7 on 3 April from Ash.",
            ),
            ("Ash paid Elm $x.", "Elm paid Ash $x."),
            ("Ash paid Elm $20.", "Elm paid Ash $20. Elm also noted $20."),
            ("Ash paid Elm $20 on Friday.", "Ash paid Elm $20 by Friday."),
            ("Ash paid Elm $3 on 1 May.", "Ash paid Elm $3 on 15 May."),
            ("$3 on 2 July.", "$3 on 2 Jul."),
            ("'Tern' paid Ibis $5.", "Ibis paid 'Tern' $5."),
            ("$8 on 3 Tuesday.", "$8 by 3 Tuesday."),
            ("`Moa paid Tui $15.`", "`Tui paid Moa $15.`"),
        ] {
            let changes = changed(original, edit);
            assert!(
                !changes.keys().any(|s| s.starts_with("payment")),
                "{original} -> {edit}: {changes:?}"
            );
        }
    }

    fn name(words: &str, initial: bool) -> Name {
        Name {
            words: words.split(' ').map(String::from).collect(),
            qualifier: String::new(),
            start: 0,
            end: 0,
            initial,
            plain_opening: false,
            clear: true,
        }
    }

    #[test]
    fn a_party_keeps_its_name_shortened_but_not_with_another_title_or_word() {
        let same = |a: &str, b: &str| name(a, false).same(&name(b, false));
        assert!(same("Totara Row Pty Ltd", "Totara Row"));
        assert!(same("Mr Wiremu Ngata", "Mr Ngata"));
        assert!(same("Wiremu Ngata", "Mr Ngata"));
        assert!(!same("Mr Ngata", "Ms Ngata"));
        assert!(!same("Mr Tama Ngata", "Mr Hemi Ngata"));
        assert!(!same("Totara Row Pty Ltd", "Totara Row Holdings Pty Ltd"));
        assert!(!same("Wiremu Ngata", "Ngata Holdings"));
        // At a sentence start a first word may be capitalised only for that.
        assert!(name("Before Kauri Lane", true).same(&name("Kauri Lane", false)));
        assert!(!name("Before Kauri Lane", false).same(&name("Kauri Lane", false)));
        assert!(!name("Ngata Family Trust", true).same(&name("Hika Family Trust", true)));
    }

    #[test]
    fn a_name_ends_at_a_mark_or_possessive_and_leaves_out_months_days_and_single_words() {
        let shown = |s: &str| names(s, false).iter().map(Name::shown).collect::<Vec<_>>();
        assert_eq!(
            shown("Halvorsen Bros Partnership (ABN Pending) paid Ms Hika's firm in March Tuesday."),
            ["Halvorsen Bros Partnership", "ABN Pending", "Ms Hika"]
        );
        assert!(names("Rimu sent it.", false).is_empty());
        assert!(names("Halvorsen Bros paid.", false)[0].initial);
        assert_eq!(shown("Thanks to [Company Name]'s team."), ["Company Name"]);
    }

    #[test]
    fn a_name_is_clear_by_its_title_ending_or_place_in_a_sentence() {
        let clear = |s: &str, heading: bool| {
            names(s, heading)
                .iter()
                .map(|n| (n.shown(), n.clear))
                .collect::<Vec<_>>()
        };
        let pair = |s: &str, c: bool| (s.to_string(), c);
        assert_eq!(
            clear(
                "Before Kauri Lane paid Mr Tane Hika and Ngata Family Trust.",
                false
            ),
            [
                pair("Before Kauri Lane", false),
                pair("Mr Tane Hika", true),
                pair("Ngata Family Trust", true)
            ]
        );
        assert_eq!(
            clear("Pindlewick Super Fund paid Totara Row.", false),
            [
                pair("Pindlewick Super Fund", true),
                pair("Totara Row", true)
            ]
        );
        assert_eq!(
            clear("Paid by Mr Tane Hika.", true),
            [pair("Mr Tane Hika", false)]
        );
        // After a colon or in emphasis a run is a label, unless its title or ending says more.
        assert_eq!(
            clear("Benefits: Instant Results and Mr Tane Hika.", false),
            [pair("Instant Results", false), pair("Mr Tane Hika", true)]
        );
        assert_eq!(
            clear("* **Easy Setup, Instant Results:** paid Totara Row.", false),
            [
                pair("Easy Setup", false),
                pair("Instant Results", false),
                pair("Totara Row", false)
            ]
        );
        assert!(!heading("Paid to Kauri Lane."));
        for line in ["## Paid", "Instant Results", "PAID IN FULL."] {
            assert!(heading(line), "{line}");
        }
    }

    #[test]
    fn a_repeated_sentence_pairs_once_and_changes_nothing() {
        let (original, edited) = (
            "The fee is not refundable.",
            "The fee is not refundable. The fee is not refundable.",
        );
        assert!(changed(original, edited).is_empty());
        assert!(changed("", "Ms Hika paid.").is_empty());
        let branches = "We paid Kauri Lane(NSW). We paid Kauri Lane(Vic).";
        let twice = "We paid Kauri Lane(Vic). We paid Kauri Lane(Vic).";
        assert_eq!(
            changed(branches, twice)["name"],
            ["'Kauri Lane(NSW)' to 'Kauri Lane(Vic)'"]
        );
        assert!(changed(branches, &format!("{twice} We paid **Kauri Lane(NSW)**.")).is_empty());
        assert!(changed("We paid Kauri Lane(Vic).", twice).is_empty());
        let different = "We paid Kauri Lane(NSW) $50. We paid Kauri Lane(Vic) £50.";
        let styled = "We paid Kauri Lane(Vic) £50. We paid **Kauri Lane(Vic)** £50.";
        assert!(!changed(different, styled).contains_key("name"));
        assert!(changed(&different.replace('$', "£"), styled).contains_key("name"));
    }

    #[test]
    fn each_after_a_number_is_a_price_apiece_not_a_quantifier() {
        assert_eq!(parse("The 5 trucks cost $40 each.")[0].universal, 0);
        assert_eq!(parse("Each of the 5 trucks cost $40.")[0].universal, 1);
    }

    #[test]
    fn a_long_sentence_is_quoted_in_part() {
        assert_eq!(quote(" Short. "), "\"Short.\"");
        assert_eq!(
            quote(&"word ".repeat(30)),
            format!("{:?}", "word ".repeat(16) + "...")
        );
    }

    #[test]
    fn attached_qualifiers_preserve_name_boundaries() {
        assert_eq!(
            changed("Ngaio Trust(NZ) paid.", "Ngaio Trust(NSW) paid.")["name"],
            ["'Ngaio Trust(NZ)' to 'Ngaio Trust(NSW)'"]
        );
        assert_eq!(
            changed("Kauri Lane(NSW) paid.", "Kauri Lane(Vic) paid.")["name"],
            ["'Kauri Lane(NSW)' to 'Kauri Lane(Vic)'"]
        );
        for (prefix, suffix) in [("# ", ""), ("Payee: ", ""), ("**", "**")] {
            let line = |state: &str| format!("{prefix}Kauri Lane({state}){suffix}.");
            assert!(changed(&line("NSW"), &line("Vic")).is_empty(), "{prefix}");
        }
        assert_eq!(
            changed(
                "We paid [Tui Rōpū(Ōtautahi)](https://example.org) today.",
                "We paid Tui Rōpū(Tāmaki) today."
            )["name"],
            ["'Tui Rōpū(Ōtautahi)' to 'Tui Rōpū(Tāmaki)'"]
        );
        let full = "We paid Kauri Lane Pty Ltd(NSW).";
        let short = "We paid Kauri Lane(NSW).";
        let plain = "We paid Kauri Lane.";
        assert!(changed(full, short).is_empty());
        assert!(changed(short, full).is_empty());
        assert!(changed(plain, short).contains_key("name"));
        assert!(changed(short, plain).contains_key("name"));
        assert!(changed(short, "We paid Kauri Lane(Nsw).").contains_key("name"));
        for suffix in [" (Vic)", "(Vic", "()", "(*)", "[note]", "(Vic)more"] {
            let edited = format!("We paid Kauri Lane{suffix} today.");
            assert!(
                changed("We paid Kauri Lane today.", &edited).is_empty(),
                "{edited}"
            );
        }
    }

    #[test]
    fn a_qualifier_identifies_only_the_same_plain_opening() {
        let early = "Yesterday Kauri Lane(NSW) paid the invoice.";
        let late = "Kauri Lane paid the invoice yesterday.";
        assert!(changed(early, late).contains_key("name"));
        assert!(changed(late, early).contains_key("name"));
        let plain = "Kauri Lane paid.";
        let qualified = "Kauri Lane(NSW) paid.";
        assert!(changed(qualified, plain).contains_key("name"));
        assert!(changed(plain, qualified).contains_key("name"));
        for other in [
            "Rock Creek paid.",
            "# Kauri Lane paid.",
            "**Kauri Lane** paid.",
        ] {
            assert!(changed(qualified, other).is_empty(), "{other}");
            assert!(changed(other, qualified).is_empty(), "{other}");
        }
    }

    #[test]
    fn styling_a_payee_in_prose_keeps_it_clear() {
        for (left, right) in [("<em>", "</em>"), ("**", "**"), ("_", "_")] {
            let trust = |name: &str| format!("We paid {left}{name}{right} Trust today.");
            assert_eq!(
                changed(&trust("Kauri Lane"), &trust("Totara Row"))["name"],
                ["'Kauri Lane Trust' to 'Totara Row Trust'"]
            );
            let qualified = |state: &str| format!("We paid Kauri {left}Lane{right}({state}).");
            assert_eq!(
                changed(&qualified("NSW"), &qualified("Vic"))["name"],
                ["'Kauri Lane(NSW)' to 'Kauri Lane(Vic)'"]
            );
            assert!(changed("We paid Kauri Lane(NSW).", &qualified("NSW")).is_empty());
            let styled =
                |first: &str| format!("We paid {left}{first}{right} {left}Lane{right} today.");
            assert!(changed(&styled("Kauri"), &styled("Totara")).contains_key("name"));
            let outside = |state: &str| format!("We paid {left}Kauri Lane{right}({state}).");
            assert!(changed(&outside("NSW"), &outside("Vic")).contains_key("name"));
            let label = |state: &str| format!("{left}Kauri Lane({state}){right} paid.");
            assert!(changed(&label("NSW"), &label("Vic")).is_empty());
            let list = "We paid Kauri Lane, Totara Row and Rimu Hill.";
            let styled = format!("We paid {left}Kauri Lane,{right} Totara Row and Rimu Hill.");
            assert!(changed(list, &styled).is_empty(), "{styled}");
            assert!(changed(&styled, list).is_empty(), "{styled}");
        }
    }

    #[test]
    fn markup_and_note_numbers_do_not_identify_a_party() {
        for mark in ["<sup>1</sup>", "[^1]"] {
            let line = |state: &str| format!("We paid Kauri Lane{mark}({state}) today.");
            assert!(changed(&line("NSW"), &line("Vic")).is_empty(), "{mark}");
        }
        for tag in ["em", "strong", "i", "b"] {
            let line = |state: &str| format!("We paid <{tag}>Kauri Lane({state})</{tag}> today.");
            assert!(
                changed(&line("NSW"), &line("Vic")).contains_key("name"),
                "{tag}"
            );
            let payee = |name: &str| format!("We paid <{tag}>{name}</{tag}> today.");
            assert!(changed(&payee("Kauri Lane"), &payee("Totara Row")).contains_key("name"));
        }
        assert_eq!(
            changed("We paid Mr <em>Grey</em>.", "We paid Mr <em>Green</em>.")["name"],
            ["'Mr Grey' to 'Mr Green'"]
        );
        for (left, right) in [("<em>", "</em>"), ("**", "**")] {
            let fund = |party: &str| format!("We paid {party} {left}Super Fund{right}.");
            assert_eq!(
                changed(&fund("Ngaio"), &fund("Rimu"))["name"],
                ["'Ngaio Super Fund' to 'Rimu Super Fund'"]
            );
            for party in [
                format!("Ngaio {left}Trust{right}"),
                format!("{left}Ngaio{right} Trust"),
            ] {
                let before = format!("We paid {party}.");
                let after = before.replace("Ngaio", "Rimu");
                assert_eq!(
                    changed(&before, &after)["name"],
                    ["'Ngaio Trust' to 'Rimu Trust'"]
                );
            }
        }
        for suffix in ["(s)", "(1)", "(25)"] {
            let line = format!("We paid Kauri Lane{suffix} today.");
            assert!(
                changed("We paid Kauri Lane today.", &line).is_empty(),
                "{line}"
            );
        }
    }

    #[test]
    fn markup_within_words_or_before_a_name_does_not_change_its_identity() {
        assert!(
            changed(
                "We paid J.P.Morgan Group.",
                "We paid <em>J</em>.P.Morgan Group."
            )
            .is_empty()
        );
        for styled in [
            "Kauri L<em>an</em>e(NSW)",
            "Kauri L**an**e(NSW)",
            "Kauri Lane(N<i>S</i>W)",
            "Kauri Lane(N**S**W)",
            "Kauri Lane(N*S*W)",
            "Kauri Lane(**NS**W)",
            "Kauri Lane(N**SW**)",
            "Kauri Lane(<i>NSW</i>)",
            "Kauri Lane(**NSW**)",
            "Kauri Lane(_NSW_)",
            "Kauri Lane(__*NSW*__)",
        ] {
            let plain = "We paid Kauri Lane(NSW).";
            let line = format!("We paid {styled}.");
            assert!(changed(plain, &line).is_empty());
            assert!(changed(&line, plain).is_empty());
            assert_eq!(
                changed(&line, "We paid Kauri Lane(**Vic**).")["name"],
                ["'Kauri Lane(NSW)' to 'Kauri Lane(Vic)'"]
            );
        }
        let fees = |state: &str| format!("We paid <em>fees</em>/charges to Kauri Lane({state}).");
        assert!(changed(&fees("NSW"), &fees("Vic")).contains_key("name"));
        assert!(
            changed("We paid A*STAR Research.", "We paid ASTAR Research.").contains_key("name")
        );
    }

    #[test]
    fn a_label_does_not_cover_a_nearby_payment() {
        for line in [
            "**Approved.** **(We paid Kauri Lane(NSW) today.)**",
            "**Reference: approved.** **We paid Kauri Lane(NSW) today.**",
            "**Reference: approved.(1)** We paid Kauri Lane(NSW).",
            "**Reference: approved.**(1) We paid Kauri Lane(NSW).",
            "**Reference: approved.(1)**(2) We paid Kauri Lane(NSW).",
            "**Rate: 1.2.** We paid Kauri Lane(NSW).",
            "**Reference: 3.5.** **We paid Kauri Lane(NSW).**",
            "_Reference: approved!_ _We paid Kauri Lane(NSW) today._",
            "<b>Reference: approved.</b> <b>We paid Kauri Lane(NSW) today.</b>",
            "**We paid Kauri Lane(NSW).** **Receipt:** see below.",
            "**We paid Kauri Lane(NSW) for supplies etc.** **Receipt:** see below.",
            "**(We paid Kauri Lane(NSW) for supplies etc.)** **Receipt:** see below.",
            "**Payment Details (We paid Kauri Lane(NSW) for supplies etc.)**",
            "**(We paid Kauri Lane(NSW).)** **Receipt:** see below.",
            "**“We paid Kauri Lane(NSW) today.”** **Receipt:** see below.",
            "**We paid Kauri Lane(NSW) today.**(1) **Receipt:** see below.",
            "**Payment Details (We paid Kauri Lane(NSW) today.)**",
            "**Payment Details (Kauri Lane(NSW) paid.)**",
            "**Payment History (Kauri Lane(NSW) paid.) (approved).**",
            "**We paid Kauri Lane**(NSW): the invoice was overdue.",
            "**We paid Kauri Lane(NSW):** see the invoice.",
            "**We paid for Kauri Lane(NSW)**: see the invoice.",
            "**Pay Kauri Lane(NSW):** see the invoice.",
            "**PAY Kauri Lane(NSW).**",
            "**Refund Kauri Lane(NSW)** — see the invoice.",
            "**Pay $50 to Kauri Lane(NSW):** see the invoice.",
            "**Pay 50 to Kauri Lane(NSW):** see the invoice.",
            "**Pay for Kauri Lane(NSW):** see the invoice.",
            "**We paid for Kauri Lane(NSW)** — see the invoice.",
            "**We checked fees for Kauri Lane(NSW)** — see the invoice.",
            "**We met at Kauri Lane(NSW)** — see the minutes.",
            "**Fees were paid to Kauri Lane(NSW)** — see the invoice.",
            "**Fees paid to Kauri Lane(NSW)** were returned.",
            "**We paid $50 to Kauri Lane(NSW):** see the invoice.",
            "**We paid $ 50 to Kauri Lane(NSW):** see the invoice.",
            "**Payment History (We met Kauri Lane(NSW) and discussed pricing, delivery, etc.)**",
            "**Payment Details (Pay Kauri Lane(NSW).)**",
            "We checked **Kauri Lane(NSW)**'s invoice.",
            "We checked **Kauri Lane(NSW)**’s invoice.",
            "**Payment Details (We met Kauri Lane(NSW).)**",
            "**(We paid Kauri Lane(NSW)) Monday.**",
            "**(as agreed)—pay Kauri Lane(NSW).**",
            "**(as agreed)(in May)—pay Kauri Lane(NSW).**",
            "**Fees (we paid Kauri Lane(NSW)) Monday.**",
        ] {
            assert!(
                changed(line, &line.replace("NSW", "Vic")).contains_key("name"),
                "{line}"
            );
        }
        assert!(
            changed(
                "**(We paid Kauri Lane) Monday.**",
                "**(We paid Totara Row) Monday.**"
            )
            .contains_key("name")
        );
    }

    #[test]
    fn a_leading_label_ends_before_prose_even_when_the_whole_sentence_is_styled() {
        for (left, right) in [("**", "**"), ("<em>", "</em>")] {
            let receipt = |name: &str| format!("{left}(We paid {name}) (see receipt).{right}");
            assert!(changed(&receipt("Kauri Lane"), &receipt("Totara Row")).contains_key("name"));
            assert!(
                changed(&receipt("Kauri Lane(NSW)"), &receipt("Kauri Lane(Vic)"))
                    .contains_key("name")
            );
        }
        let paid = |state: &str| format!("**Kauri Lane({state}) paid the invoice.**");
        assert!(changed(&paid("NSW"), &paid("Vic")).contains_key("name"));
        for label in [
            "**Fees for Kauri Lane(NSW)**:",
            "**Fees for Kauri Lane(NSW)** —",
            "_Payments by Kauri Lane(NSW)_ -",
            "**Details of Kauri Lane(NSW)** —",
            "**Refunds from Kauri Lane(NSW)** —",
            "**Payments to Kauri Lane(NSW)** —",
            "**Fees owed to Kauri Lane(NSW):**",
            "**Fees paid to Kauri Lane(NSW)** —",
            "**Fees paid to Kauri Lane(NSW) —**",
            "**Fees paid to Kauri Lane(NSW)—**",
            "**Fees paid to Kauri Lane(NSW)**—",
            "**Refund Details for Kauri Lane(NSW):**",
            "**Amount owed to Kauri Lane(NSW)** -",
            "_Amounts refunded by Kauri Lane(NSW)_ –",
            "**Amounts paid to Kauri Lane(NSW):**",
            "**Payments owed by Kauri Lane(NSW):**",
            "**Kauri Lane**(NSW):",
            "**Payment Options (available from Kauri Lane(NSW), etc.)** —",
            "**Fees** **for** **Kauri Lane(NSW):**",
            "**Payment Details (for Kauri Lane(NSW)):**",
            "**Payment Details** *(for Kauri Lane(NSW))*:",
            "<strong>Payment Details (for Kauri Lane(NSW)):</strong>",
        ] {
            let line = format!("{label} update the address.");
            assert!(changed(&line, &line.replace("NSW", "Vic")).is_empty());
        }
        for (left, right) in [("**", "**"), ("<em>", "</em>"), ("_", "_")] {
            let sentence = |name: &str| format!("{left}We paid {name} today.{right}");
            let aside = |name: &str| format!("{left}(We paid {name} today.){right}");
            assert!(changed(&aside("Kauri Lane"), &aside("Totara Row")).contains_key("name"));
            assert!(changed(&sentence("Kauri Lane"), &sentence("Totara Row")).contains_key("name"));
        }
        for label in [
            "**Kauri Lane(NSW)**:",
            "__A_STAR Research(NSW)__",
            "**A*STAR Research(NSW)**",
        ] {
            let line = format!("{label} update the address.");
            assert!(
                changed(&line, &line.replace("NSW", "Vic")).is_empty(),
                "{line}"
            );
        }
        assert!(
            changed(
                "**Easy Setup and Instant Results**: contact us.",
                "**Easy Setup and Quick Results**: contact us."
            )
            .is_empty()
        );
    }

    #[test]
    fn a_styled_label_can_span_several_runs_or_a_link() {
        assert!(
            changed(
                "**Payment History (Kauri Lane) (paid).**",
                "**Payment History (Totara Row) (paid).**"
            )
            .is_empty()
        );
        for status in ["paid", "Paid", "refunded"] {
            let line = format!("**Kauri Lane(NSW) ({status}).**");
            assert!(
                changed(&line, &line.replace("NSW", "Vic")).is_empty(),
                "{line}"
            );
        }
        for example in ["**e.g.**", "_i.e._"] {
            let line = format!("Payment options: {example} Kauri Lane(NSW) or direct deposit.");
            assert!(changed(&line, &line.replace("NSW", "Vic")).is_empty());
        }
        for note in [
            "(draft)",
            "(under review)",
            "(for NSW Office)",
            "(under review (draft) until further notice)",
        ] {
            let label =
                |state: &str| format!("**{note} Kauri Lane({state})** - update the address.");
            assert!(changed(&label("NSW"), &label("Vic")).is_empty());
        }
        let sentence = |state: &str| format!("**(We paid Kauri Lane({state}) today.)**");
        assert!(changed(&sentence("NSW"), &sentence("Vic")).contains_key("name"));
        for note in ["(preferred)", "(preferred option)"] {
            let label = |state: &str| format!("**Kauri Lane({state}) {note}** - see the invoice.");
            assert!(changed(&label("NSW"), &label("Vic")).is_empty());
        }
        for join in ["**and**", "_or_", "<em>and</em>"] {
            let label = |state: &str| {
                format!("**Kauri Lane(NSW)** {join} **Totara Row({state})** - see the invoice.")
            };
            assert!(changed(&label("NSW"), &label("Vic")).is_empty(), "{join}");
        }
        for (before, after) in [
            ("**Kauri Lane(NSW).**", "**Kauri Lane(Vic).**"),
            (
                "**Payment Options (Kauri Lane etc.)** — choose a method.",
                "**Payment Options (Totara Row etc.)** — choose a method.",
            ),
            (
                "**Payment Options (Direct Deposit)** — select a method.",
                "**Payment Options (Bank Transfer)** — select a method.",
            ),
            (
                "**Fig.** **Payment Schedule:** see the attached summary.",
                "**Fig.** **Transfer Schedule:** see the attached summary.",
            ),
            (
                "**Easy Setup, Instant Results, Fast Service:** Learn more.",
                "**Easy Setup, Quick Results, Fast Service:** Learn more.",
            ),
            (
                "“Payee:” Kauri Lane appears on the receipt.",
                "“Payee:” Totara Row appears on the receipt.",
            ),
            (
                "[<em>Kauri Lane(NSW)</em>](url) paid.",
                "[<em>Kauri Lane(Vic)</em>](url) paid.",
            ),
            (
                "**Kauri** **Lane(NSW)** paid.",
                "**Kauri** **Lane(Vic)** paid.",
            ),
            (
                "<em>Kauri</em> <em>Lane(NSW)</em> paid.",
                "<em>Kauri</em> <em>Lane(Vic)</em> paid.",
            ),
            ("__Kauri__ _Lane(NSW)_ paid.", "__Kauri__ _Lane(Vic)_ paid."),
        ] {
            assert!(changed(before, after).is_empty(), "{before}");
        }
        let exposed = |state: &str| format!("**Kauri Lane**({state}) paid.");
        assert!(changed(&exposed("NSW"), &exposed("Vic")).contains_key("name"));
    }

    #[test]
    fn a_numeric_note_does_not_erase_the_qualifier_before_it() {
        let label = |state: &str| format!("**Kauri Lane({state})**(1) paid.");
        assert!(changed(&label("NSW"), &label("Vic")).is_empty());
        assert!(
            changed(
                "We paid **Kauri Lane(NSW)(1)(2)** today.",
                "We paid **Kauri Lane(NSW)(1)**(2) today."
            )
            .is_empty()
        );
        for suffix in ["(1)", "(2)(34)"] {
            let line = |state: &str| format!("We paid Kauri Lane({state}){suffix}.");
            assert_eq!(
                changed(&line("NSW"), &line("Vic"))["name"],
                ["'Kauri Lane(NSW)' to 'Kauri Lane(Vic)'"]
            );
            assert!(changed(&line("NSW"), "We paid Kauri Lane(NSW).").is_empty());
        }
    }

    #[test]
    fn a_branch_change_survives_reordering_and_another_new_party() {
        let other = " Kauri Lane Pty Ltd(Vic) leases a car.";
        let before = format!(
            "Before Kauri Lane Pty Ltd(NSW) receives the invoice, we verify the payment details.{other}"
        );
        let after = format!(
            "We verify the payment details before Kauri Lane Pty Ltd(Vic) receives the invoice.{other}"
        );
        assert!(changed(&before, &after).contains_key("name"));
        assert_eq!(
            changed(
                "We paid Kauri Lane(NSW) for office supplies.",
                "We contacted Totara Row and paid Kauri Lane(Vic) for office supplies."
            )["name"],
            ["'Kauri Lane(NSW)' to 'Kauri Lane(Vic)'"]
        );
    }

    #[test]
    fn a_branch_change_is_local_to_the_paired_sentence() {
        let shipping = "For shipping only, we paid Kauri Lane(NSW). For shipping, only we paid Kauri Lane(Vic).";
        let switched = "For shipping only, we paid Kauri Lane(Vic). For shipping, only we paid Kauri Lane(NSW).";
        assert_eq!(changed(shipping, switched)["name"].len(), 2);
        assert_eq!(
            changed(
                "We paid Kauri Lane(Vic) $50. We paid Kauri Lane(NSW) $1,000.",
                "We paid Kauri Lane(Vic) $50. We paid Kauri Lane(Vic) $1000."
            )["name"],
            ["'Kauri Lane(NSW)' to 'Kauri Lane(Vic)'"]
        );
        assert!(
            changed(
                "We checked Kauri Lane(NSW)'s invoice.",
                "We checked **Kauri Lane(NSW)**'s invoice."
            )
            .is_empty()
        );
        assert_eq!(
            changed(
                "Today we paid Kauri Lane(Vic) $50. Today, we paid Kauri Lane(NSW) $100.",
                "Today we paid Kauri Lane(Vic) $50. Today we paid Kauri Lane(Vic) $100."
            )["name"],
            ["'Kauri Lane(NSW)' to 'Kauri Lane(Vic)'"]
        );
        assert_eq!(
            changed(
                "We paid Kauri Lane(NSW) and Totara Row(QLD). We paid Kauri Lane(Vic) and Totara Row(WA).",
                "We paid Kauri Lane(TAS) and Totara Row(WA). We paid Kauri Lane(SA) and Totara Row(QLD)."
            )["name"],
            [
                "'Kauri Lane(NSW)' to 'Kauri Lane(SA)'",
                "'Kauri Lane(Vic)' to 'Kauri Lane(TAS)'"
            ]
        );
        let currencies = "We paid Kauri Lane(NSW) $50. We paid Kauri Lane(Vic) £50.";
        let switched = "We paid Kauri Lane(Vic) $50. We paid Kauri Lane(NSW) £50.";
        assert_eq!(changed(currencies, switched)["name"].len(), 2);
        let spaced = "We paid Kauri Lane(Vic) $ 50. We paid Kauri Lane(NSW) £ 50.";
        assert_eq!(changed(currencies, spaced)["name"].len(), 2);
        assert!(
            changed(
                "We paid $50 to Kauri Lane(NSW). We paid £50 to Kauri Lane(Vic).",
                "We paid £ 50 to Kauri Lane(Vic). We paid $ 50 to Kauri Lane(NSW)."
            )
            .is_empty()
        );
        assert_eq!(
            changed(
                "We paid Kauri Lane(NSW). We paid: Kauri Lane(Vic).",
                "We paid **Kauri Lane(Vic)**. We paid: **Kauri Lane(Vic)**."
            )["name"],
            ["'Kauri Lane(NSW)' to 'Kauri Lane(Vic)'"]
        );
        let nsw = "We paid Kauri Lane(NSW).";
        let vic = "We paid Kauri Lane(Vic).";
        let qld = "We paid Kauri Lane(QLD).";
        let styled = "We paid **Kauri Lane(Vic)**. We paid **Kauri Lane(NSW)**.";
        let payments = format!("{nsw} {vic}");
        assert!(changed(&payments, styled).is_empty());
        assert_eq!(
            changed(&payments, &styled.replace("Vic", "QLD"))["name"],
            ["'Kauri Lane(Vic)' to 'Kauri Lane(QLD)'"]
        );
        for before in [format!("{vic} {nsw}"), format!("{nsw} {vic}")] {
            for after in [format!("{vic} {qld}"), format!("{qld} {vic}")] {
                assert_eq!(
                    changed(&before, &after)["name"],
                    ["'Kauri Lane(NSW)' to 'Kauri Lane(QLD)'"]
                );
            }
        }
        let short = "Yesterday we paid Kauri Lane(NSW).";
        let long = "We paid Kauri Lane(Vic) yesterday after approval.";
        for text in [format!("{short} {long}"), format!("{long} {short}")] {
            assert_eq!(
                changed(&text, &text.replace("NSW", "Vic"))["name"],
                ["'Kauri Lane(NSW)' to 'Kauri Lane(Vic)'"]
            );
        }
        let original = "We paid Kauri Lane(NSW) for office supplies. We charged Kauri Lane(Vic) for equipment rental.";
        let swapped = "We paid Kauri Lane(Vic) for office supplies. We charged Kauri Lane(NSW) for equipment rental.";
        assert_eq!(
            changed(original, swapped)["name"],
            [
                "'Kauri Lane(NSW)' to 'Kauri Lane(Vic)'",
                "'Kauri Lane(Vic)' to 'Kauri Lane(NSW)'",
            ]
        );
        assert!(
            changed(
                "We paid Kauri Lane(NSW) and Kauri Lane(Vic) for office supplies.",
                "We paid Kauri Lane(Vic) for office supplies."
            )
            .is_empty()
        );
        assert!(
            changed(
                "We paid Kauri Lane(NSW) for office supplies. We paid Totara Row for rental.",
                "We paid Totara Row for office supplies. We paid Totara Row for rental."
            )
            .is_empty()
        );
    }

    #[test]
    fn a_title_after_an_opening_word_starts_a_clear_name() {
        assert_eq!(
            changed(
                "Pay Mr Smith $30 each month.",
                "Pay Mr Jones $30 each month."
            )["name"],
            ["'Mr Smith' to 'Mr Jones'"]
        );
        assert_eq!(
            changed("Pay Mr Smith.", "Pay Mr Jones.")["name"],
            ["'Mr Smith' to 'Mr Jones'"]
        );
        assert!(changed("Pay Mr Smith", "Pay Mr Jones").is_empty());
        assert!(changed("Pay Mr Smith $30.", "Pay Mr Smith $30.").is_empty());
    }

    #[test]
    fn a_replaced_party_in_a_short_sentence_is_reported() {
        assert_eq!(
            changed(
                "We paid Kauri Lane on 3 May.",
                "We paid Totara Row on 3 May."
            )["name"],
            ["'Kauri Lane' to 'Totara Row'"]
        );
        assert_eq!(
            changed("Mr Tane Hika paid $500.", "Ms Aroha Patel paid $500.")["name"],
            ["'Mr Tane Hika' to 'Ms Aroha Patel'"]
        );
        assert!(
            changed(
                "We paid Kauri Lane.",
                "Totara Row paid the ATO a large penalty in June."
            )
            .is_empty()
        );
        assert!(changed("Mr Smith paid.", "Mr Jones left.").is_empty());
        assert!(changed("We paid Kauri Lane.", "We sent a receipt.").is_empty());
        assert!(
            changed(
                "The invoice was sent today.",
                "We paid Kauri Lane on 3 May."
            )
            .is_empty()
        );
        assert_eq!(
            changed(
                "We invoiced Pohutukawa Street on 1 May. We paid Kauri Lane on 3 May.",
                "We paid Totara Row on 3 May."
            )["name"],
            ["'Kauri Lane' to 'Totara Row'"]
        );
    }

    #[test]
    fn a_link_or_mark_inside_a_multi_word_name_keeps_one_name() {
        let shown = |s: &str| names(s, false).iter().map(Name::shown).collect::<Vec<_>>();
        for s in [
            "We paid [Kauri](https://example.com) Lane on 3 May.",
            "We paid Kauri [Lane](https://example.com) on 3 May.",
            "We paid [Kauri](https://a.example/x_(y)) [Lane](https://b.example) on 3 May.",
            "We paid [Kauri][1] Lane on 3 May.",
            "We paid Kauri[^1] Lane on 3 May.",
            "We paid Kauri [^1] Lane on 3 May.",
            "We paid Kauri<sup>1</sup> Lane on 3 May.",
            "We paid <a href=\"https://example.com\">Kauri</a> Lane on 3 May.",
        ] {
            assert_eq!(shown(s), ["Kauri Lane"], "{s}");
        }
        assert!(
            changed(
                "We paid [Kauri](https://example.com) Lane on 3 May.",
                "We paid Kauri Lane on 3 May."
            )
            .is_empty()
        );
        assert_eq!(
            changed(
                "We paid [Kauri](https://a.example) Lane on 3 May.",
                "We paid [Totara](https://b.example) Row on 3 May."
            )["name"],
            ["'Kauri Lane' to 'Totara Row'"]
        );
        // Non-link brackets, autolinks, unclosed markup, footnotes before ':', and comma-split links stay distinct.
        assert_eq!(
            shown("Thanks to [Company Name]'s [Kauri](https://a.example) Lane."),
            ["Company Name", "Kauri Lane"]
        );
        assert_eq!(
            shown("See <https://example.com> and [Kauri](https://a.example), Lane."),
            Vec::<String>::new()
        );
        assert_eq!(
            unwrap_markup(
                "Kauri[^1]: note. Use [a][b[c] and Kauri<sup>1 Lane, <1>, [d](e and <x and <a b='c'>y</a>."
            ),
            "Kauri[^1]: note. Use [a][b[c] and Kauri1 Lane, <1>, [d](e and <x and y."
        );
        assert_eq!(
            unwrap_markup("[a][unclosed <span title"),
            "[a][unclosed <span title"
        );
        // S1: only footnote markers inside <sup>/<sub> are stripped; party names stay visible.
        assert_eq!(
            changed(
                "We paid Mr <sup>Smith</sup> $30 on 3 May.",
                "We paid Mr <sup>Jones</sup> $30 on 3 May."
            )["name"],
            ["'Mr Smith' to 'Mr Jones'"]
        );
        assert_eq!(
            changed(
                "We paid Mr <sub>Smith</sub> $30 on 3 May.",
                "We paid Mr <sub>Jones</sub> $30 on 3 May."
            )["name"],
            ["'Mr Smith' to 'Mr Jones'"]
        );
        assert!(
            changed(
                "We paid Kauri<sup>[1]</sup> Lane on 3 May.",
                "We paid Kauri<sup><a href=\"#fn1\">2</a></sup> Lane on 3 May."
            )
            .is_empty()
        );
        assert_eq!(
            shown("We paid Kauri<sup>*</sup> Lane on 3 May."),
            ["Kauri Lane"]
        );
        // Numeric <sub> content belongs to the name rather than footnote markup.
        assert_eq!(
            changed(
                "We paid A<sub>1</sub> Group $30 on 3 May.",
                "We paid A<sub>2</sub> Group $30 on 3 May."
            )["name"],
            ["'A1 Group' to 'A2 Group'"]
        );
        // I1: Unicode names nested inside Markdown/HTML markup stay whole across boundaries.
        assert_eq!(
            changed(
                "We paid [T\u{0101}ne](https://a.example) [<a href=\"https://b.example\">H\u{012b}ka</a>][1] on 3 May.",
                "We paid [Aroha](https://c.example) [<span>Pat\u{0113}l</span>](https://d.example) on 3 May."
            )["name"],
            ["'T\u{0101}ne H\u{012b}ka' to 'Aroha Pat\u{0113}l'"]
        );
    }

    /// Naive reference pairing matching the original linear-scan contract.
    fn naive_pairs(original: &str, edited: &str) -> Vec<Option<usize>> {
        let (original, edited) = (parse(original), parse(edited));
        let mut unchanged: HashMap<&str, VecDeque<usize>> = HashMap::new();
        for (i, o) in original.iter().enumerate() {
            unchanged.entry(o.text.trim()).or_default().push_back(i);
        }
        let mut taken = vec![false; original.len()];
        let mut exact: Vec<_> = edited
            .iter()
            .map(|e| {
                unchanged
                    .get_mut(e.text.trim())
                    .map(|copies| copies.pop_front().inspect(|&i| taken[i] = true))
            })
            .collect();
        let mut by_wording: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, o) in original.iter().enumerate() {
            by_wording.entry(o.wording.as_str()).or_default().push(i);
        }
        reserve_styled_copies(&original, &edited, &mut exact, &mut taken, &by_wording);
        edited
            .iter()
            .zip(exact)
            .map(|(e, fixed)| {
                if let Some(Some(i)) = fixed {
                    return Some(i);
                }
                if !e.names.is_empty()
                    && let Some((i, _)) = original
                        .iter()
                        .enumerate()
                        .filter(|(i, o)| {
                            !taken[*i]
                                && (o.wording == e.wording
                                    || (fixed.is_none() && o.tokens == e.tokens))
                        })
                        .max_by_key(|(i, o)| {
                            let kept = o
                                .names
                                .iter()
                                .zip(&e.names)
                                .filter(|(a, b)| a.words == b.words && a.qualifier == b.qualifier)
                                .count();
                            (o.wording == e.wording, kept, Reverse(*i))
                        })
                {
                    taken[i] = true;
                    return Some(i);
                }
                if fixed.is_some() {
                    return None;
                }
                let (shared, i) = original
                    .iter()
                    .enumerate()
                    .map(|(i, o)| (o.content.intersection(&e.content).count(), i))
                    .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)))?;
                let shorter = e.content.len().min(original[i].content.len());
                if shared > 0 && shared * 2 >= shorter {
                    return Some(i);
                }
                if !e.names.iter().any(|n| n.clear) {
                    return None;
                }
                let (shared_tokens, shared_content, j) = original
                    .iter()
                    .enumerate()
                    .filter(|(_, o)| o.names.iter().any(|n| n.clear))
                    .map(|(j, o)| {
                        (
                            o.non_name_tokens.intersection(&e.non_name_tokens).count(),
                            o.non_name_content.intersection(&e.non_name_content).count(),
                            j,
                        )
                    })
                    .max_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(b.2.cmp(&a.2)))?;
                let longer = e
                    .non_name_tokens
                    .len()
                    .max(original[j].non_name_tokens.len());
                (shared_content > 0 && shared_tokens > 0 && shared_tokens * 2 >= longer)
                    .then_some(j)
            })
            .collect()
    }

    #[test]
    fn pairing_matches_naive_oracle_across_tie_breaks_and_edge_cases() {
        let cases = [
            ("", ""),
            ("", "Alpha beta gamma."),
            ("Alpha beta gamma.", ""),
            (
                "Alpha beta gamma delta. Alpha beta gamma delta. Epsilon zeta eta theta.",
                "Alpha beta gamma epsilon. Alpha beta gamma eta. Alpha beta gamma delta. Completely unrelated words.",
            ),
            (
                "We paid Mr Smith $30 in NSW on 3 May. We paid Mr Smith $30 in Vic on 3 May. We paid Mr Jones $30 in Vic on 3 May.",
                "We paid Mr Jones $30 in NSW on 3 May. We paid Mr Smith $30 in Vic on 3 May. We paid Mr Brown $30 in Vic on 3 May.",
            ),
            (
                "We paid Kauri Holdings Pty Ltd $50 and **T\u{0101}ne** $20 today. We paid Kauri Holdings Pty Ltd $50 and Aroha $20 today.",
                "We paid Ngata Holdings Pty Ltd $50 and Aroha $20 today. We paid Kauri Holdings Pty Ltd $50 and H\u{012b}ka $20 today.",
            ),
            // Duplicate words and non-name token tie-breaking with shared content count.
            (
                "Kauri Lane pays rent fast fast now. Aroha Lane pays rent fast fast now. Ngata Lane pays rent fast now.",
                "H\u{012b}ka Lane pays rent fast fast now. Pat\u{0113}l Lane sends mail tomorrow morning. 123 456.",
            ),
            // Content overlap tie breaks by lowest original index; token-only fallback after wording miss.
            (
                "One two three alpha beta. Four five six alpha beta. Seven eight alpha gamma.",
                "Alpha beta nine ten eleven. Alpha gamma delta.",
            ),
            // Clear-name fallback when content ratio fails but non-name token ratio succeeds.
            (
                "We paid Kauri Lane to inspect the valve early on Monday. We paid Aroha Lane to inspect the valve early on Tuesday.",
                "We paid Pat\u{0113}l Lane to inspect the valve early on Monday. We paid Ngata Lane to inspect the pump early on Tuesday.",
            ),
            // Clear-name tie-break on `non_name_content` and original index when
            // `non_name_tokens` overlap ties, while Scan 2 content overlap stays < 50%.
            (
                "We paid Kauri Alpha Group Family Trust of at on by. We paid Ngata Solar Marine Pty Ltd of at valve by. We paid T\u{0101}ne Cedar Harbor Super Fund of at valve by.",
                "We paid Pat\u{0113}l Delta Beta Holdings Inc of at on valve.",
            ),
            // Wording match (untaken) with multiple candidates testing `kept` + `Reverse(i)`,
            // plus a second styled copy (`fixed = Some(None)`) returning `None`.
            (
                "We paid Mr Smith(NSW) $30 and Ms Jones $40 today. We paid Mr Smith(Vic) $30 and Ms Jones $40 today. We paid Mr Lee $30 in Vic.",
                "We paid Mr Smith(Qld) $30 and Ms Jones $40 today. We paid **Mr Lee** $30 in Vic. We paid **Mr Lee** $30 in Vic.",
            ),
        ];
        for (original, edited) in cases {
            assert_eq!(
                Pairing::new(original, edited).pairs,
                naive_pairs(original, edited),
                "mismatch for:\norig={original}\nedit={edited}"
            );
        }
    }

    #[test]
    fn html_markup_end_handles_mixed_case_unclosed_nested_and_unicode_sup() {
        assert_eq!(
            unwrap_markup("We paid Kauri<sup>1</SUP> Lane."),
            "We paid Kauri Lane."
        );
        assert_eq!(
            unwrap_markup("We paid Kauri<SuP>[2]</sUp>(note) Lane."),
            "We paid Kauri (note) Lane."
        );
        assert_eq!(
            unwrap_markup("We paid Kauri<sup>1<sup>2</sup></sup> Lane."),
            "We paid Kauri Lane."
        );
        assert_eq!(
            unwrap_markup("We paid Kauri <sup>1 Lane."),
            "We paid Kauri 1 Lane."
        );
        assert_eq!(
            unwrap_markup("We paid T\u{0101}ne<sup>\u{2020}</sup> H\u{012b}ka."),
            "We paid T\u{0101}ne H\u{012b}ka."
        );
        assert_eq!(
            unwrap_markup("We paid Kauri <sup>T\u{0101}ne</sup> Lane."),
            "We paid Kauri T\u{0101}ne Lane."
        );
        let other: Vec<char> = "<span>1</sup>(x)".chars().collect();
        assert_eq!(html_markup_end(&other, 0), Some((6, None)));
        let close: Vec<char> = "</sup>1</sup>(x)".chars().collect();
        assert_eq!(html_markup_end(&close, 0), Some((6, None)));
        let offset: Vec<char> = "Tāne<sup>1</sup>(note)".chars().collect();
        assert_eq!(html_markup_end(&offset, 4), Some((16, Some(' '))));
        // Unclosed tail shorter than `</sup>` (6 chars), mixed-case close, and non-ASCII char.
        let short: Vec<char> = "<sup>1".chars().collect();
        assert_eq!(html_markup_end(&short, 0), Some((5, None)));
        let mixed: Vec<char> = "<sup>1</SUP>(x)".chars().collect();
        assert_eq!(html_markup_end(&mixed, 0), Some((12, Some(' '))));
        let non_ascii_close: Vec<char> = "<sup>1</\u{017f}up>".chars().collect();
        assert_eq!(html_markup_end(&non_ascii_close, 0), Some((5, None)));
    }
}
