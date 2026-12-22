// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! The edit hunks between an original and an edited text, by line, each marked when it holds an
//! item `preserve` reports dropped or added from the whole pair: a number, quotation, negation,
//! code and the rest. A hunk holds an item when applying that hunk alone to the original, with
//! every unchanged line in place, drops or adds it, so a changed line inside a fence or a
//! quotation wrapped across lines is read in its context. An item no single hunk holds, such as
//! a figure that 2 hunks both remove, is listed after the hunks. A moved line shows as a deletion
//! and an insertion, and marks nothing when `preserve` finds nothing lost.

use std::collections::{BTreeMap, HashSet};

use crate::mcp::{self, Json};
use crate::preserve::{Extracted, added_extracted, changed_extracted, missing_extracted};

/// Output format for `laconic-check diff --receipt`.
#[derive(Clone, Copy)]
pub enum ReceiptFormat {
    Markdown,
    Json,
}

/// One changed, dropped or added protected item recorded in a preservation receipt.
pub struct ReceiptItem {
    pub verb: &'static str,
    pub kind: &'static str,
    pub item: String,
    pub original_lines: Option<(usize, usize)>,
    pub edited_lines: Option<(usize, usize)>,
}

/// Structured preservation receipt for a pair of texts.
pub struct Receipt {
    pub hunks: usize,
    pub marked: usize,
    pub unplaced: usize,
    pub items: Vec<ReceiptItem>,
}

/// What `diff` prints, and how many hunks or items it marked.
pub struct Report {
    pub lines: Vec<String>,
    pub marked: usize,
}

/// A hunk: original lines `a.0..a.1` became edited lines `b.0..b.1`.
type Hunk = ((usize, usize), (usize, usize));
type Entry = (&'static str, &'static str, String);

/// The most edits (deleted plus inserted lines) the line matching searches for; beyond it the
/// lines between the shared head and tail form one hunk, which still marks correctly.
const MAX_EDITS: usize = 1000;

struct Analysis<'a> {
    ka: Vec<&'a str>,
    kb: Vec<&'a str>,
    hunks: Vec<(Hunk, Vec<Entry>)>,
    unplaced: Vec<Entry>,
    marked_hunks: usize,
}

fn analyse<'a>(original: &'a str, edited: &'a str) -> Analysis<'a> {
    // Raw lines keep their line ends, so a hunk applied alone rebuilds the text exactly; they are
    // compared without them, so a change of line end alone is no hunk.
    let (a, b): (Vec<&str>, Vec<&str>) = (
        original.split_inclusive('\n').collect(),
        edited.split_inclusive('\n').collect(),
    );
    let (ka, kb): (Vec<&str>, Vec<&str>) = (
        a.iter().map(|l| l.trim_end_matches(['\r', '\n'])).collect(),
        b.iter().map(|l| l.trim_end_matches(['\r', '\n'])).collect(),
    );
    let raw_hunks = hunks(&ka, &kb);
    let orig = Extracted::new(original);
    let edit = Extracted::new(edited);
    let global: Vec<Entry> = entries("dropped", missing_extracted(&orig, &edit))
        .chain(entries("changed", changed_extracted(&orig, &edit)))
        .chain(entries("added", added_extracted(&orig, &edit)))
        .collect();
    let wanted: HashSet<String> = global.iter().map(entry_key).collect();
    let mut placed = HashSet::new();
    let mut placed_hunks = Vec::with_capacity(raw_hunks.len());
    let mut marked_hunks = 0;
    for &hunk @ ((a0, a1), (b0, b1)) in &raw_hunks {
        let found: Vec<Entry> = if global.is_empty() {
            Vec::new()
        } else {
            let mut text = a[..a0].concat();
            // The original's last line has no line end and the hunk inserts after it.
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.extend(b[b0..b1].iter().chain(&a[a1..]).copied());
            let hunk_edit = Extracted::new(&text);
            entries("dropped", missing_extracted(&orig, &hunk_edit))
                .chain(entries("changed", changed_extracted(&orig, &hunk_edit)))
                .chain(entries("added", added_extracted(&orig, &hunk_edit)))
                .filter(|e| wanted.contains(&entry_key(e)))
                .collect()
        };
        if !found.is_empty() {
            marked_hunks += 1;
        }
        placed.extend(found.iter().map(entry_key));
        placed_hunks.push((hunk, found));
    }
    let unplaced = global
        .into_iter()
        .filter(|e| !placed.contains(&entry_key(e)))
        .collect();
    Analysis {
        ka,
        kb,
        hunks: placed_hunks,
        unplaced,
        marked_hunks,
    }
}

pub fn report(original: &str, edited: &str) -> Report {
    let analysis = analyse(original, edited);
    // A change of line end alone is no hunk but can still change an item, such as a fenced block.
    if analysis.hunks.is_empty() && analysis.unplaced.is_empty() {
        return Report {
            lines: vec!["No changes.".to_string()],
            marked: 0,
        };
    }
    let mut lines = Vec::new();
    for &(((a0, a1), (b0, b1)), ref found) in &analysis.hunks {
        let range =
            |(from, to): (usize, usize)| format!("{},{}", from + usize::from(to > from), to - from);
        let header = format!("@@ -{} +{} @@", range((a0, a1)), range((b0, b1)));
        if found.is_empty() {
            lines.push(header);
        } else {
            let joined = found.iter().map(entry_label).collect::<Vec<_>>().join("; ");
            lines.push(format!("! {header} {}", one_line(&joined)));
        }
        lines.extend(analysis.ka[a0..a1].iter().map(|l| format!("- {l}")));
        lines.extend(analysis.kb[b0..b1].iter().map(|l| format!("+ {l}")));
    }
    lines.extend(
        analysis
            .unplaced
            .iter()
            .map(|e| format!("! {}", one_line(&entry_label(e)))),
    );
    let n = analysis.hunks.len();
    lines.push(format!(
        "{n} hunk{}, {} marked, {} unplaced.",
        if n == 1 { "" } else { "s" },
        analysis.marked_hunks,
        analysis.unplaced.len()
    ));
    Report {
        lines,
        marked: analysis.marked_hunks + analysis.unplaced.len(),
    }
}

/// Builds a structured preservation receipt for an original and edited text pair.
pub fn receipt(original: &str, edited: &str) -> Receipt {
    let analysis = analyse(original, edited);
    let span = |(from, to): (usize, usize)| (to > from).then_some((from + 1, to));
    let mut items = Vec::new();
    for ((a_range, b_range), found) in analysis.hunks.iter() {
        let orig = span(*a_range);
        let edit = span(*b_range);
        for (verb, kind, item) in found {
            items.push(ReceiptItem {
                verb,
                kind,
                item: item.clone(),
                original_lines: orig,
                edited_lines: edit,
            });
        }
    }
    for (verb, kind, item) in &analysis.unplaced {
        items.push(ReceiptItem {
            verb,
            kind,
            item: item.clone(),
            original_lines: None,
            edited_lines: None,
        });
    }
    Receipt {
        hunks: analysis.hunks.len(),
        marked: analysis.marked_hunks,
        unplaced: analysis.unplaced.len(),
        items,
    }
}

impl Receipt {
    /// Renders the receipt in the requested format.
    pub fn format(&self, format: ReceiptFormat, original_path: &str, edited_path: &str) -> String {
        match format {
            ReceiptFormat::Markdown => self.to_markdown(original_path, edited_path),
            ReceiptFormat::Json => self.to_json(original_path, edited_path),
        }
    }

    fn to_markdown(&self, original_path: &str, edited_path: &str) -> String {
        let mut out = format!(
            "# Preservation receipt\n\n- Original: {}\n- Edited: {}\n- Summary: {} hunk{}, {} marked, {} unplaced\n",
            md_code(original_path, false),
            md_code(edited_path, false),
            self.hunks,
            if self.hunks == 1 { "" } else { "s" },
            self.marked,
            self.unplaced
        );
        if self.items.is_empty() {
            out.push_str("\nNo protected items changed.\n");
            return out;
        }
        out.push_str(
            "\n| Change | Kind | Item | Original | Edited |\n| --- | --- | --- | --- | --- |\n",
        );
        for item in &self.items {
            out.push_str(&format!(
                "| {} | {} | {} | {} | {} |\n",
                item.verb,
                item.kind,
                md_code(&item.item, true),
                fmt_span(item.original_lines),
                fmt_span(item.edited_lines)
            ));
        }
        out
    }

    fn to_json(&self, original_path: &str, edited_path: &str) -> String {
        let span_json = |s: Option<(usize, usize)>| match s {
            Some((from, to)) => Json::Array(vec![
                Json::Number(from.to_string()),
                Json::Number(to.to_string()),
            ]),
            None => Json::Null,
        };
        let items: Vec<Json> = self
            .items
            .iter()
            .map(|i| {
                mcp::object(vec![
                    ("change", mcp::text(i.verb)),
                    ("kind", mcp::text(i.kind)),
                    ("item", mcp::text(&i.item)),
                    ("original_lines", span_json(i.original_lines)),
                    ("edited_lines", span_json(i.edited_lines)),
                    (
                        "unplaced",
                        Json::Bool(i.original_lines.is_none() && i.edited_lines.is_none()),
                    ),
                ])
            })
            .collect();
        let doc = mcp::object(vec![
            ("original", mcp::text(original_path)),
            ("edited", mcp::text(edited_path)),
            (
                "summary",
                mcp::object(vec![
                    ("hunks", Json::Number(self.hunks.to_string())),
                    ("marked", Json::Number(self.marked.to_string())),
                    ("unplaced", Json::Number(self.unplaced.to_string())),
                ]),
            ),
            ("items", Json::Array(items)),
        ]);
        mcp::to_string(&doc)
    }
}

/// Wraps `text` in a CommonMark inline code span after reversibly escaping backslashes,
/// carriage returns and newlines (and pipes when `table_cell` is true).
fn md_code(text: &str, table_cell: bool) -> String {
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '\r' => escaped.push_str("\\r"),
            '\n' => escaped.push_str("\\n"),
            '|' if table_cell => escaped.push_str("\\|"),
            _ => escaped.push(ch),
        }
    }
    let (mut max_ticks, mut run) = (0usize, 0usize);
    for ch in escaped.chars() {
        if ch == '`' {
            run += 1;
            max_ticks = max_ticks.max(run);
        } else {
            run = 0;
        }
    }
    let fence = "`".repeat(max_ticks + 1);
    if max_ticks > 0 || escaped.starts_with(' ') || escaped.ends_with(' ') {
        format!("{fence} {escaped} {fence}")
    } else {
        format!("{fence}{escaped}{fence}")
    }
}

fn fmt_span(span: Option<(usize, usize)>) -> String {
    match span {
        None => "-".into(),
        Some((s, e)) if s == e => format!("L{s}"),
        Some((s, e)) => format!("L{s}-L{e}"),
    }
}

/// Structured `(verb, kind, item)` entries for each changed protected item.
fn entries(
    verb: &'static str,
    items: BTreeMap<&'static str, Vec<String>>,
) -> impl Iterator<Item = Entry> {
    items
        .into_iter()
        .flat_map(move |(kind, list)| list.into_iter().map(move |i| (verb, kind, i)))
}

fn entry_label((verb, kind, item): &Entry) -> String {
    format!("{verb} {kind}: {item}")
}

/// An item that spans lines, such as a fenced block, written on one line.
fn one_line(text: &str) -> String {
    text.replace('\n', "\\n")
}

/// A label without a meaning word's counts, which differ between a hunk and the whole pair.
fn entry_key((verb, kind, item): &Entry) -> String {
    let body = if *kind == "meaning word" && (*verb == "dropped" || *verb == "added") {
        item.rsplit_once(" (")
            .map_or(item.as_str(), |(word, _)| word)
    } else {
        item.as_str()
    };
    format!("{verb} {kind}: {body}")
}

/// Runs of changed lines between the shared head and tail.
fn hunks(a: &[&str], b: &[&str]) -> Vec<Hunk> {
    let head = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let tail = a[head..]
        .iter()
        .rev()
        .zip(b[head..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let (n, m) = (a.len() - tail, b.len() - tail);
    let mut out = Vec::new();
    let (mut i, mut j) = (head, head);
    for (x, y) in matches(&a[head..n], &b[head..m]) {
        let (x, y) = (x + head, y + head);
        if (i, j) != (x, y) {
            out.push(((i, x), (j, y)));
        }
        (i, j) = (x + 1, y + 1);
    }
    if (i, j) != (n, m) {
        out.push(((i, n), (j, m)));
    }
    out
}

/// Index pairs of equal lines in a shortest edit script (Myers), ascending, or none when the
/// script needs more than `MAX_EDITS` edits. Memory is at most about `MAX_EDITS` squared.
fn matches(a: &[&str], b: &[&str]) -> Vec<(usize, usize)> {
    let (n, m) = (a.len() as isize, b.len() as isize);
    let cap = ((n + m) as usize).min(MAX_EDITS) as isize;
    let at = |k: isize| (k + cap + 1) as usize;
    let mut v = vec![0isize; 2 * cap as usize + 3];
    let mut trace = Vec::new();
    let mut found = None;
    'search: for d in 0..=cap {
        trace.push(v.clone());
        for k in (-d..=d).step_by(2) {
            let mut x = if k == -d || (k != d && v[at(k - 1)] < v[at(k + 1)]) {
                v[at(k + 1)]
            } else {
                v[at(k - 1)] + 1
            };
            while x < n && x - k < m && a[x as usize] == b[(x - k) as usize] {
                x += 1;
            }
            v[at(k)] = x;
            if x >= n && x - k >= m {
                found = Some(d);
                break 'search;
            }
        }
    }
    let Some(edits) = found else {
        return Vec::new();
    };
    let (mut x, mut y, mut out) = (n, m, Vec::new());
    for d in (0..=edits).rev() {
        let before = &trace[d as usize];
        let k = x - y;
        let (px, py, ex, ey) = if d == 0 {
            (0, 0, 0, 0)
        } else if k == -d || (k != d && before[at(k - 1)] < before[at(k + 1)]) {
            let px = before[at(k + 1)];
            (px, px - (k + 1), px, px - (k + 1) + 1)
        } else {
            let px = before[at(k - 1)];
            (px, px - (k - 1), px + 1, px - (k - 1))
        };
        while x > ex && y > ey {
            (x, y) = (x - 1, y - 1);
            out.push((x as usize, y as usize));
        }
        (x, y) = (px, py);
    }
    out.reverse();
    out
}
