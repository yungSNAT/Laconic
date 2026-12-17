// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Markdown syntax the link rules read: code spans, link targets, reference definitions
//! and HTML comments.

use std::collections::{HashMap, HashSet};

use crate::lint::{comment_close_len, starts_with, tag_end};

/// A reference label as CommonMark matches it: case-folded, with runs of whitespace as one
/// space and none at either end.
pub(super) fn normalise(label: &str) -> String {
    label
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub(super) fn is_escaped(chars: &[char], i: usize) -> bool {
    chars[..i].iter().rev().take_while(|&&c| c == '\\').count() % 2 == 1
}

/// The `[start, end)` ranges of inline code spans: a run of backticks to the next run of the
/// same length. HTML tags and autolinks stop a backtick inside them from opening a span. The
/// runs are found in one pass and each length keeps a cursor that only moves
/// forward, as a search on from each opening run takes time in the 1.5th power of a line of
/// runs that lengthen one by one.
pub(in crate::lint) fn code_spans(chars: &[char]) -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let run = chars[i..].iter().take_while(|&&c| c == '`').count();
        if run > 0 {
            runs.push((i, run));
        }
        i += run.max(1);
    }
    // Keyed by length, so a single run of n backticks needs no n empty lists.
    let mut starts: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(start, run) in &runs {
        starts.entry(run).or_default().push(start);
    }
    let mut cursor: HashMap<usize, usize> = HashMap::new();
    let mut spans = Vec::new();
    let mut scan = 0;
    for &(start, run) in &runs {
        while scan < start {
            scan = inline_tag_end(chars, scan).unwrap_or(scan + 1);
        }
        if scan > start {
            continue;
        }
        scan = start + run;
        // A backslash escapes the run's first backtick only; a closing run takes none.
        let (start, run) = if is_escaped(chars, start) {
            (start + 1, run - 1)
        } else {
            (start, run)
        };
        let Some(same) = starts.get(&run) else {
            continue;
        };
        let next = cursor.entry(run).or_default();
        while same.get(*next).is_some_and(|&k| k < start + run) {
            *next += 1;
        }
        if let Some(&close) = same.get(*next) {
            scan = close + run;
            spans.push((start, scan));
        }
    }
    spans
}

fn inline_tag_end(chars: &[char], start: usize) -> Option<usize> {
    // Comments are tracked separately by comment_spans.
    if chars[start] == '<' && chars.get(start + 1) != Some(&'!') {
        return tag_end(chars, start, false);
    }
    None
}

/// For each unescaped `]` in `chars` outside a code span (`in_code`), the `[` that opens its
/// bracketed text, allowing nested brackets; found in one pass, as a search back from each `]`
/// takes time in the square of a paragraph of unmatched brackets.
pub(in crate::lint) fn opening_brackets(chars: &[char], in_code: &[bool]) -> Vec<Option<usize>> {
    let mut open = Vec::new();
    let mut found = vec![None; chars.len()];
    for (k, &c) in chars.iter().enumerate().filter(|&(k, _)| !in_code[k]) {
        match c {
            '[' if !is_escaped(chars, k) => open.push(k),
            ']' if !is_escaped(chars, k) => found[k] = open.pop(),
            _ => {}
        }
    }
    found
}

/// The line and column of each `]` in `text` that closes link text: one with an unclosed `[`
/// before it in its paragraph, which holds no blank line (one of spaces or tabs alone). A `]`
/// that closes an earlier `[...]` pair opens nothing, as CommonMark 6.3 pairs the brackets.
/// Lint hands a paragraph over in pieces, so the document's own lines are read. Code spans,
/// tags, autolinks and the destination of an inner link bind tighter than brackets, and a
/// backslash before a bracket escapes it.
pub(super) fn link_closers(text: &str) -> HashSet<(usize, usize)> {
    let mut found = HashSet::new();
    let (mut run, mut at) = (Vec::new(), Vec::new());
    // A new quote interrupts its enclosing paragraph, but a lazy continuation may omit markers.
    let mut depth = 0;
    for (n, raw) in text.lines().map(Some).chain([None]).enumerate() {
        let next_depth = raw.and_then(quote_depth);
        if next_depth.is_none_or(|d| d > depth) {
            scan_link_closers(&run, &at, &mut found);
            run.clear();
            at.clear();
            depth = next_depth.unwrap_or(0);
        }
        if next_depth.is_some()
            && let Some(line) = raw
        {
            let width = line.chars().count();
            run.extend(line.chars().chain(['\n']));
            at.extend((1..=width + 1).map(|column| (n + 1, column)));
        }
    }
    found
}

fn quote_depth(mut line: &str) -> Option<usize> {
    let mut depth = 0;
    loop {
        let trimmed = line.trim_start_matches(' ');
        if line.len() - trimmed.len() >= 4 {
            break;
        }
        let Some(after) = trimmed.strip_prefix('>') else {
            break;
        };
        depth += 1;
        line = after.strip_prefix([' ', '\t']).unwrap_or(after);
    }
    (!line.trim_matches([' ', '\t']).is_empty()).then_some(depth)
}

fn scan_link_closers(chars: &[char], at: &[Place], found: &mut HashSet<Place>) {
    let mut in_code = vec![false; chars.len()];
    for (start, end) in code_spans(chars) {
        in_code[start..end].fill(true);
    }
    let (mut open, mut i) = (0_usize, 0);
    while i < chars.len() {
        let escaped = matches!(chars[i], '[' | ']' | '<') && is_escaped(chars, i);
        if in_code[i] || escaped {
            i += 1;
            continue;
        }
        match chars[i] {
            '[' => open += 1,
            ']' => {
                let inner = (chars.get(i + 1) == Some(&'('))
                    .then(|| inline_target(chars, i + 2))
                    .flatten();
                if inner.is_some() && open > 0 {
                    found.insert(at[i]);
                }
                open = open.saturating_sub(1);
                if let Some((_, _, end)) = inner {
                    i = end;
                    continue;
                }
            }
            '<' => {
                if let Some(end) = inline_tag_end(chars, i) {
                    i = end;
                    continue;
                }
            }
            _ => {}
        }
        i += 1;
    }
}

/// The first unescaped `close` from `from`, stopping without one at an unescaped character in
/// `stop`, so that each scan ends where the next could begin.
pub(super) fn closing(chars: &[char], from: usize, close: char, stop: &[char]) -> Option<usize> {
    let k = (from..chars.len())
        .find(|&k| (chars[k] == close || stop.contains(&chars[k])) && !is_escaped(chars, k))?;
    (chars[k] == close).then_some(k)
}

fn skip_inline_ws(chars: &[char], mut i: usize) -> usize {
    while matches!(chars.get(i), Some(' ' | '\t')) {
        i += 1;
    }
    let after_cr = i + usize::from(chars.get(i) == Some(&'\r'));
    let after_eol = after_cr + usize::from(chars.get(after_cr) == Some(&'\n'));
    if after_eol > i {
        i = after_eol;
        while matches!(chars.get(i), Some(' ' | '\t')) {
            i += 1;
        }
    }
    i
}

/// The index past the `)` that ends an inline link whose destination ends just before `from`,
/// after an optional title in quotes or parentheses, which whitespace must precede.
fn link_end(chars: &[char], from: usize) -> Option<usize> {
    let mut i = skip_inline_ws(chars, from);
    if i > from
        && let Some(&quote) = chars.get(i).filter(|c| matches!(c, '"' | '\'' | '('))
    {
        let (close, stop) = if quote == '(' {
            (')', &['('][..])
        } else {
            (quote, &[][..])
        };
        i = skip_inline_ws(chars, closing(chars, i + 1, close, stop)? + 1);
    }
    (chars.get(i) == Some(&')')).then_some(i + 1)
}

/// The destination of an inline link whose `(` ends just before `from`: its text, where it
/// starts and the index past the closing `)`. Each scan stops where another link could begin,
/// so a paragraph of unclosed links is read in linear time: a bare destination ends without a
/// link at the next `](`, and an angle-bracket one at a `<` or a line break.
pub(in crate::lint) fn inline_target(
    chars: &[char],
    from: usize,
) -> Option<(String, usize, usize)> {
    let mut i = skip_inline_ws(chars, from);
    if chars.get(i) == Some(&'<') {
        let end = closing(chars, i + 1, '>', &['<', '\n'])?;
        return Some((
            chars[i + 1..end].iter().collect(),
            i + 1,
            link_end(chars, end + 1)?,
        ));
    }
    let start = i;
    let mut depth = 0;
    while let Some(&c) = chars.get(i) {
        match c {
            '(' if !is_escaped(chars, i) => depth += 1,
            ')' if !is_escaped(chars, i) => {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            }
            ']' if chars.get(i + 1) == Some(&'(') && !is_escaped(chars, i) => return None,
            c if c == ' ' || c.is_ascii_control() => break,
            _ => {}
        }
        i += 1;
    }
    Some((chars[start..i].iter().collect(), start, link_end(chars, i)?))
}

/// The index of the line break, or the text's end, after only spaces or tabs from `from`.
fn line_end(chars: &[char], from: usize) -> Option<usize> {
    let end = from
        + chars[from..]
            .iter()
            .take_while(|&&c| matches!(c, ' ' | '\t' | '\r'))
            .count();
    matches!(chars.get(end), None | Some('\n')).then_some(end)
}

/// Where the link title at `at` ends: the line break or text end after it, when it is text in
/// quotes or parentheses followed by only spaces or tabs (CommonMark 4.7). It may run on to
/// later lines of the paragraph, none of which is blank.
pub(super) fn title_end(chars: &[char], at: usize) -> Option<usize> {
    let &open = chars.get(at).filter(|c| matches!(c, '"' | '\'' | '('))?;
    let (close, stop) = if open == '(' {
        (')', &['('][..])
    } else {
        (open, &[][..])
    };
    line_end(chars, closing(chars, at + 1, close, stop)? + 1)
}

/// A reference definition as `definition` reads it.
pub(super) struct Definition {
    pub(super) label: String,
    pub(super) target: String,
    /// Where the target starts.
    pub(super) start: usize,
    /// The line break or text end after the target or its title.
    pub(super) end: usize,
    pub(super) titled: bool,
}

/// A reference definition, `[label]: target`, opening the line at `at` after its indent and a
/// list item's marker if it has one. The caller refuses a line that is indented code, so the
/// indent, however deep, is its list item's or a paragraph line's, which CommonMark strips.
pub(super) fn definition(chars: &[char], at: usize) -> Option<Definition> {
    let lead = chars[at..]
        .iter()
        .take_while(|&&c| matches!(c, ' ' | '\t'))
        .count();
    let head: String = chars[at + lead..].iter().take(16).collect();
    let at = at + lead + crate::lint::list_marker_width(&head).unwrap_or(0);
    let indent = chars[at..]
        .iter()
        .take(4)
        .take_while(|&&c| c == ' ')
        .count();
    let open = at + indent;
    if indent > 3 || chars.get(open) != Some(&'[') || chars.get(open + 1) == Some(&'^') {
        return None;
    }
    let close = closing(chars, open + 1, ']', &['['])?;
    if chars.get(close + 1) != Some(&':') || close == open + 1 {
        return None;
    }
    let label: String = chars[open + 1..close].iter().collect();
    let mut start = close + 2;
    while chars.get(start).is_some_and(|c| c.is_whitespace()) {
        start += 1;
    }
    let (start, end, after) = if chars.get(start) == Some(&'<') {
        let end = closing(chars, start + 1, '>', &['<', '\n'])?;
        (start + 1, end, end + 1)
    } else {
        // CommonMark 6.3: a bare destination holds no space or ASCII control character.
        let end = (start..chars.len())
            .find(|&k| chars[k] == ' ' || chars[k].is_ascii_control())
            .unwrap_or(chars.len());
        (start, end, end)
    };
    // CommonMark 4.7: only spaces or tabs, or a title after at least one, may follow the target
    // on its line; anything else makes the line text, so `[1]: Smith, J. (2020)` defines nothing.
    let (stop, titled) = match line_end(chars, after) {
        Some(stop) => (stop, false),
        None if matches!(chars.get(after), Some(' ' | '\t')) => {
            let rest = after
                + chars[after..]
                    .iter()
                    .take_while(|&&c| matches!(c, ' ' | '\t'))
                    .count();
            (title_end(chars, rest)?, true)
        }
        None => return None,
    };
    (end > start).then(|| Definition {
        label,
        target: chars[start..end].iter().collect(),
        start,
        end: stop,
        titled,
    })
}

/// The quoted value of an HTML `href` or `src` attribute whose `=` is at `eq`: its text, where
/// it starts and the index past the closing quote.
pub(super) fn attribute(chars: &[char], eq: usize) -> Option<(String, usize, usize)> {
    let name: String = chars[..eq]
        .iter()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<String>()
        .to_lowercase();
    let len = if name.ends_with("href") {
        4
    } else if name.ends_with("src") {
        3
    } else {
        return None;
    };
    if eq < len + 1 || !chars[eq - len - 1].is_whitespace() {
        return None;
    }
    let quote = *chars.get(eq + 1).filter(|c| matches!(c, '"' | '\''))?;
    let end = (eq + 2..chars.len()).find(|&k| chars[k] == quote)?;
    Some((chars[eq + 2..end].iter().collect(), eq + 2, end + 1))
}

/// The decoded path and fragment of a target this rule checks, or `None` for one it never
/// checks: an absolute URL or path, a template placeholder or a target that does not decode.
pub(super) fn split_target(target: &str) -> Option<(String, Option<String>)> {
    let target = target.trim();
    let scheme = target.split_once(':').is_some_and(|(s, _)| {
        s.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
    });
    if target.is_empty()
        || scheme
        || target.starts_with('/')
        || target.contains(['{', '\\', '<', '>'])
        || target.contains('$')
    {
        return None;
    }
    let (rest, fragment) = match target.split_once('#') {
        Some((rest, fragment)) => (rest, Some(decode(fragment)?)),
        None => (target, None),
    };
    let path = rest.split('?').next().unwrap_or("");
    let path = decode(path)?;
    // A drive letter or a backslash, encoded, could still name a UNC or absolute path.
    if path.contains([':', '\\']) {
        return None;
    }
    Some((path, fragment.filter(|f| !f.is_empty())))
}

/// `text` with its percent escapes decoded, or `None` when they do not form UTF-8.
pub(super) fn decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(b)) => {
                out.push(b);
                i += 3;
            }
            (b, _) => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

/// Where a place in the text sits: 1-based line and character column.
pub(in crate::lint) type Place = (usize, usize);

/// The HTML comments in `text` outside fenced code, from `<!--` to the end of `-->` or WHATWG
/// `--!>`. A `<!--` inside a code span opens nothing; a comment left open runs to the end of
/// the text. A fence line among `html_lines`, the ordered 1-based lines of an HTML block, opens
/// no fence.
pub(in crate::lint) fn comment_spans(text: &str, html_lines: &[usize]) -> Vec<(Place, Place)> {
    let mut spans = Vec::new();
    let mut open: Option<Place> = None;
    let mut fence: Option<&str> = None;
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if open.is_none() {
            if let Some(marker) = fence {
                if trimmed.starts_with(marker) {
                    fence = None;
                }
                continue;
            }
            if (trimmed.starts_with("```") || trimmed.starts_with("~~~"))
                && html_lines.binary_search(&(index + 1)).is_err()
            {
                fence = Some(&trimmed[..3]);
                continue;
            }
        }
        let chars: Vec<char> = line.chars().collect();
        let mut in_code = vec![false; chars.len()];
        for (start, end) in code_spans(&chars) {
            in_code[start..end].fill(true);
        }
        let mut i = 0;
        while i < chars.len() {
            match open {
                None if starts_with(&chars, i, "<!--") && !in_code[i] => {
                    open = Some((index + 1, i + 1));
                    // `<!-->` and `<!--->` close at once; `--!>` needs two dashes after `<!--`.
                    i += 2;
                }
                Some(start) => {
                    let allow_bang = start.0 != index + 1 || i >= start.1 + 3;
                    if let Some(len) = comment_close_len(&chars, i, allow_bang) {
                        spans.push((start, (index + 1, i + len)));
                        open = None;
                        i += len;
                    } else {
                        i += 1;
                    }
                }
                None => i += 1,
            }
        }
    }
    spans.extend(open.map(|start| (start, (usize::MAX, usize::MAX))));
    spans
}
