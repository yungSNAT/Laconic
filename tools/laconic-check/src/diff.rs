// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! The edit hunks between an original and an edited text, by line, each marked when it holds an
//! item `preserve` reports dropped or added from the whole pair: a number, quotation, negation,
//! code and the rest. A hunk holds an item when applying that hunk alone to the original, with
//! every unchanged line in place, drops or adds it, so a changed line inside a fence or a
//! quotation wrapped across lines is read in its context. An item no single hunk holds, such as
//! a figure that 2 hunks both remove, is listed after the hunks. A moved line shows as a deletion
//! and an insertion, and marks nothing when `preserve` finds nothing lost.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::mcp::{self, Json};
use crate::preserve::{
    Extracted, added_extracted, changed_extracted, item_key, meaning_entry_index,
    meaning_word_name, missing_extracted, split_code_has_unmatched,
};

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
    let ctx = LocalContext::new(original, &a, &b, &orig, &global);
    let mut placed = HashSet::new();
    let mut placed_hunks = Vec::with_capacity(raw_hunks.len());
    let mut marked_hunks = 0;
    for &hunk @ ((a0, a1), (b0, b1)) in &raw_hunks {
        let found: Vec<Entry> = if global.is_empty() {
            Vec::new()
        } else if let Some(entries) = try_local_hunk(&ctx, hunk) {
            entries
        } else {
            let text = apply_hunk(&a[..a0], &b[b0..b1], &a[a1..]);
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

fn apply_hunk(before: &[&str], replacement: &[&str], after: &[&str]) -> String {
    let mut text = before.concat();
    // Appending after a final line without a terminator must start a new line.
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.extend(replacement.iter().chain(after).copied());
    text
}

fn is_blank_line(line: &str) -> bool {
    line == "\n" || line == "\r\n"
}

fn strictly_inside_code(ranges: &[(usize, usize)], pos: usize) -> bool {
    let idx = ranges.partition_point(|&(_, end)| end <= pos);
    ranges.get(idx).is_some_and(|&(start, _)| start < pos)
}

fn enclosing_code_span(
    original: &str,
    ranges: &[(usize, usize)],
    start: usize,
    end: usize,
) -> Option<usize> {
    let idx = ranges.partition_point(|&(_, e)| e <= start);
    let &(s, e) = ranges.get(idx)?;
    let run = original[s..e].bytes().take_while(|&b| b == b'`').count();
    (s + run <= start && end <= e - run).then_some(idx)
}

fn compute_line_starts(lines: &[&str]) -> Vec<usize> {
    let mut starts = Vec::with_capacity(lines.len() + 1);
    let mut pos = 0;
    for line in lines {
        starts.push(pos);
        pos += line.len();
    }
    starts.push(pos);
    starts
}

struct LocalContext<'a, 'b> {
    original: &'a str,
    a: &'b [&'a str],
    b: &'b [&'a str],
    line_starts: Vec<usize>,
    orig: &'b Extracted<'a>,
    orig_pounds: &'b HashSet<String>,
    global: &'b [Entry],
    orig_counts: HashMap<&'static str, HashMap<String, usize>>,
    orig_unsigned: Option<HashMap<String, usize>>,
    need_local: bool,
    need_blank: bool,
    code_span_safe: bool,
}

impl<'a, 'b> LocalContext<'a, 'b> {
    fn new(
        original: &'a str,
        a: &'b [&'a str],
        b: &'b [&'a str],
        orig: &'b Extracted<'a>,
        global: &'b [Entry],
    ) -> Self {
        let global_has_changed = global.iter().any(|(verb, _, _)| *verb == "changed");
        let need_local = !global.is_empty() && !global_has_changed;
        let orig_pounds = orig.pound_amounts();
        let line_starts = if need_local {
            compute_line_starts(a)
        } else {
            Vec::new()
        };
        let mut orig_counts: HashMap<&'static str, HashMap<String, usize>> = HashMap::new();
        let mut orig_unsigned: Option<HashMap<String, usize>> = None;
        let mut need_blank = false;
        if need_local {
            for &(_, kind, _) in global {
                if kind == "quotation" {
                    need_blank = true;
                }
                if kind != "meaning word" {
                    orig_counts
                        .entry(kind)
                        .or_insert_with(|| orig.key_counts_with_pounds(kind, orig_pounds));
                    if kind == "quantity" && orig_unsigned.is_none() {
                        orig_unsigned = Some(orig.unsigned_number_counts_with_pounds(orig_pounds));
                    }
                }
            }
        }
        let code_span_safe = need_local
            && !global.iter().any(|(_, kind, item)| {
                matches!(*kind, "url" | "number" | "quantity")
                    || (*kind == "meaning word"
                        && matches!(meaning_word_name(item), Some("may" | "will")))
            });
        Self {
            original,
            a,
            b,
            line_starts,
            orig,
            orig_pounds,
            global,
            orig_counts,
            orig_unsigned,
            need_local,
            need_blank,
            code_span_safe,
        }
    }
}

fn try_local_hunk(ctx: &LocalContext<'_, '_>, ((a0, a1), (b0, b1)): Hunk) -> Option<Vec<Entry>> {
    if !ctx.need_local
        || ctx.a[a0..a1].iter().any(|l| l.contains('£'))
        || ctx.b[b0..b1].iter().any(|l| l.contains('£'))
    {
        return None;
    }
    let (hunk_start, hunk_end) = (ctx.line_starts[a0], ctx.line_starts[a1]);
    let has_bt = ctx.a[a0..a1].iter().any(|l| l.contains('`'))
        || ctx.b[b0..b1].iter().any(|l| l.contains('`'));
    // Fast path for edits strictly inside one code span (e.g. a fenced code block) that do not
    // touch backticks, when no global item depends on raw text (URLs, numbers, quantities, or
    // `may`/`will` non-modal counts).
    if !has_bt
        && ctx.code_span_safe
        && let Some(idx) =
            enclosing_code_span(ctx.original, &ctx.orig.code_ranges, hunk_start, hunk_end)
    {
        return Some(code_span_hunk_entries(
            ctx,
            idx,
            hunk_start,
            hunk_end,
            (b0, b1),
        ));
    }
    if has_bt
        && (ctx.orig.has_unmatched_backticks() || split_code_has_unmatched(&ctx.b[b0..b1].concat()))
    {
        return None;
    }
    let (lo, hi) = safe_window(
        ctx.a,
        &ctx.line_starts,
        &ctx.orig.code_ranges,
        a0,
        a1,
        ctx.need_blank,
    )?;
    let local_orig_text = ctx.a[lo..hi].concat();
    let local_edit_text = apply_hunk(&ctx.a[lo..a0], &ctx.b[b0..b1], &ctx.a[a1..hi]);
    let fixed_pounds = Some(ctx.orig_pounds);
    let local_orig = Extracted::new_with_pounds(&local_orig_text, fixed_pounds);
    let local_edit = Extracted::new_with_pounds(&local_edit_text, fixed_pounds);
    local_hunk_entries(ctx, &local_orig, &local_edit)
}

fn code_span_hunk_entries(
    ctx: &LocalContext<'_, '_>,
    idx: usize,
    hunk_start: usize,
    hunk_end: usize,
    (b0, b1): (usize, usize),
) -> Vec<Entry> {
    let (s, e) = ctx.orig.code_ranges[idx];
    let run = ctx.original[s..e]
        .bytes()
        .take_while(|&c| c == b'`')
        .count();
    let old_span = ctx.orig.code_span(idx);
    let mut new_span = String::with_capacity(e - s - 2 * run);
    new_span.push_str(&ctx.original[s + run..hunk_start]);
    new_span.extend(ctx.b[b0..b1].iter().copied());
    new_span.push_str(&ctx.original[hunk_end..e - run]);
    let code_counts = ctx.orig_counts.get("code");
    let mut out = Vec::new();
    for (verb, kind, item) in ctx.global {
        if *kind != "code" {
            continue;
        }
        let dropped = *verb == "dropped"
            && item == old_span
            && code_counts.and_then(|c| c.get(old_span)).copied() == Some(1);
        let added = *verb == "added" && item == &new_span;
        if dropped || added {
            out.push((*verb, *kind, item.clone()));
        }
    }
    out
}

/// Counts alphanumeric prose bytes and words on `line` outside `code_ranges` and URLs.
fn prose_guard_stats(
    line: &str,
    line_start: usize,
    code_ranges: &[(usize, usize)],
) -> (usize, usize) {
    let line_end = line_start + line.len();
    let idx = code_ranges.partition_point(|&(_, e)| e <= line_start);
    let mut pos = line_start;
    let (mut bytes, mut words) = (0usize, 0usize);
    let mut add_slice = |from: usize, to: usize| {
        for tok in line[from - line_start..to - line_start].split_whitespace() {
            if !tok.contains("http://")
                && !tok.contains("https://")
                && tok.chars().any(char::is_alphanumeric)
            {
                bytes += tok.len();
                words += 1;
            }
        }
    };
    let spans = code_ranges[idx..]
        .iter()
        .take_while(|&&(start, _)| (..line_end).contains(&start));
    for &(start, end) in spans {
        add_slice(pos, start.max(pos));
        pos = end.min(line_end);
    }
    add_slice(pos, line_end);
    (bytes, words)
}

/// Scan outwards from a hunk. Each step pairs the line with its outer boundary.
fn guard_edge(
    lines: &[&str],
    starts: &[usize],
    code: &[(usize, usize)],
    mut need_blank: bool,
    steps: impl Iterator<Item = (usize, usize)>,
) -> Option<usize> {
    let (mut bytes, mut words) = (0, 0);
    for (line, edge) in steps {
        if is_blank_line(lines[line]) && !strictly_inside_code(code, starts[line]) {
            need_blank = false;
        }
        let (b, w) = prose_guard_stats(lines[line], starts[line], code);
        bytes += b;
        words += w;
        if !need_blank && bytes >= 64 && words >= 5 && !strictly_inside_code(code, starts[edge]) {
            return Some(edge);
        }
    }
    None
}

/// Returns a line window `lo..hi` around `a0..a1` whose guard zones contain at least 64 bytes and
/// 5 alphanumeric prose words outside code spans and URLs (plus a blank line outside code spans
/// when `need_blank` is set), or `None` when a hunk boundary falls strictly inside a code span.
fn safe_window(
    a: &[&str],
    line_starts: &[usize],
    code_ranges: &[(usize, usize)],
    a0: usize,
    a1: usize,
    need_blank: bool,
) -> Option<(usize, usize)> {
    if strictly_inside_code(code_ranges, line_starts[a0])
        || strictly_inside_code(code_ranges, line_starts[a1])
    {
        return None;
    }
    let left = (0..a0).rev().map(|i| (i, i));
    let right = (a1..a.len()).map(|i| (i, i + 1));
    let lo = guard_edge(a, line_starts, code_ranges, need_blank, left).unwrap_or(0);
    let hi = guard_edge(a, line_starts, code_ranges, need_blank, right).unwrap_or(a.len());
    Some((lo, hi))
}

fn local_hunk_entries(
    ctx: &LocalContext<'_, '_>,
    local_orig: &Extracted<'_>,
    local_edit: &Extracted<'_>,
) -> Option<Vec<Entry>> {
    let mut local_orig_keys: HashMap<&'static str, HashMap<String, usize>> = HashMap::new();
    let mut local_edit_keys: HashMap<&'static str, HashMap<String, usize>> = HashMap::new();
    let mut local_orig_unsigned: Option<HashMap<String, usize>> = None;
    let mut local_edit_unsigned: Option<HashMap<String, usize>> = None;
    let mut out = Vec::new();
    for (verb, kind, item) in ctx.global {
        if *kind == "meaning word" {
            let word = meaning_word_name(item).expect("valid meaning word entry");
            let idx = meaning_entry_index(word).expect("known meaning word");
            let full_raw = ctx.orig.raw_meaning_count(idx);
            let full_nm = ctx.orig.not_modal_count(word);
            let full_before = full_raw.saturating_sub(full_nm);
            let raw_delta = local_edit.raw_meaning_count(idx) as isize
                - local_orig.raw_meaning_count(idx) as isize;
            let nm_delta = local_edit.not_modal_count(word) as isize
                - local_orig.not_modal_count(word) as isize;
            let full_after = full_raw
                .saturating_add_signed(raw_delta)
                .saturating_sub(full_nm.saturating_add_signed(nm_delta));
            if (*verb == "dropped" && full_after < full_before)
                || (*verb == "added" && full_after > full_before)
            {
                out.push((
                    *verb,
                    *kind,
                    format!("'{word}' ({full_before} before, {full_after} after)"),
                    0,
                ));
            }
            continue;
        }
        let mut qty_ok = |is_drop: bool| {
            let Some(o_u) = ctx.orig_unsigned.as_ref().filter(|_| *kind == "quantity") else {
                return true;
            };
            let num = item.split(' ').next().unwrap_or(item.as_str());
            if !is_drop {
                return o_u.contains_key(num);
            }
            let count = *o_u.get(num).unwrap_or(&0);
            let before =
                local_orig_unsigned.get_or_insert_with(|| local_orig.unsigned_number_counts());
            let after =
                local_edit_unsigned.get_or_insert_with(|| local_edit.unsigned_number_counts());
            count + after.get(num).copied().unwrap_or(0) > before.get(num).copied().unwrap_or(0)
        };
        if *verb == "dropped" {
            let key = item_key(kind, item);
            let lo_c = *local_orig_keys
                .entry(kind)
                .or_insert_with(|| local_orig.key_counts(kind))
                .get(&key)
                .unwrap_or(&0);
            let le_c = *local_edit_keys
                .entry(kind)
                .or_insert_with(|| local_edit.key_counts(kind))
                .get(&key)
                .unwrap_or(&0);
            // The same clipped value may occur on both sides of a window edge.
            // Only the net loss counts against the whole document.
            if let Some(&total) = ctx.orig_counts[kind].get(&key)
                && lo_c.checked_sub(le_c) == Some(total)
                && qty_ok(true)
            {
                out.push((*verb, *kind, item.clone(), 0));
            }
        } else if let Some(at) = local_edit.item_position(kind, item)
            && !ctx.orig_counts[kind].contains_key(&item_key(kind, item))
            && qty_ok(false)
        {
            // A clipped unit can look new at a window edge.
            if local_orig.item_position(kind, item).is_some() {
                return None;
            }
            out.push((*verb, *kind, item.clone(), at));
        }
    }
    // Keep drops first and preserve their order. An earlier hunk can introduce
    // the same additions in a different order. Use their first positions here
    // instead of extracting the whole document again.
    out.sort_by_key(|&(verb, kind, _, at)| (verb == "added", kind, at));
    Some(
        out.into_iter()
            .map(|(verb, kind, item, _)| (verb, kind, item))
            .collect(),
    )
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
        if d > 0 {
            trace.extend_from_slice(&v[at(-(d - 1))..=at(d - 1)]);
        }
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
        let before = if d > 0 {
            let start = ((d - 1) * (d - 1)) as usize;
            &trace[start..start + (2 * d - 1) as usize]
        } else {
            &[]
        };
        let bat = |k: isize| (k + d - 1) as usize;
        let k = x - y;
        let (px, py, ex, ey) = if d == 0 {
            (0, 0, 0, 0)
        } else if k == -d || (k != d && before[bat(k - 1)] < before[bat(k + 1)]) {
            let px = before[bat(k + 1)];
            (px, px - (k + 1), px, px - (k + 1) + 1)
        } else {
            let px = before[bat(k - 1)];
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applying_a_hunk_preserves_line_breaks_at_both_edges() {
        assert_eq!(apply_hunk(&[], &["x\n"], &["y"]), "x\ny");
        assert_eq!(apply_hunk(&["x"], &["y"], &[]), "x\ny");
        assert_eq!(apply_hunk(&["x\r\n"], &["y"], &[]), "x\r\ny");
        assert_eq!(apply_hunk(&["x\n"], &[], &["z"]), "x\nz");
    }

    fn window(text: &str, line: usize, blank: bool) -> Option<(usize, usize)> {
        let lines: Vec<_> = text.split_inclusive('\n').collect();
        let starts = compute_line_starts(&lines);
        let ranges = Extracted::new(text).code_ranges;
        safe_window(&lines, &starts, &ranges, line, line + 1, blank)
    }

    #[test]
    fn each_guard_needs_64_bytes_and_five_words() {
        let cases = [
            (format!("{} b c d e", "a".repeat(60)), (2, 5)),
            (format!("{} b c d e", "a".repeat(59)), (0, 7)),
            (format!("{} b c d", "a".repeat(61)), (0, 7)),
        ];
        for (guard, expected) in cases {
            let text = format!("outer\n\n{guard}\nedit\n{guard}\n\r\nouter");
            assert_eq!(window(&text, 3, false), Some(expected));
        }
        let half = format!("{} b c", "a".repeat(30));
        let split = format!("outside\n{half}\n{half}\nedit\n{half}\n{half}\noutside");
        assert_eq!(window(&split, 3, false), Some((1, 6)));
    }

    #[test]
    fn guards_cross_code_spans_but_only_count_blank_lines_in_prose() {
        let pad = format!("{} b c d e", "a".repeat(60));
        let text = format!("out\n\n`start\n\nend` {pad}\nedit\n{pad} `start\n\nend`\n\r\nout");
        assert_eq!(window(&text, 5, false), Some((2, 9)));
        assert_eq!(window(&text, 5, true), Some((1, 10)));
        assert_eq!(window(&text, 4, false), None);
        assert_eq!(window(&text, 6, false), None);
    }

    #[test]
    fn a_unit_change_requires_the_figure_on_both_sides() {
        let original = "Weigh 5 kg.\n";
        let orig = Extracted::new(original);
        let a = [original];
        for (verb, item, edited, marked) in [
            ("dropped", "5 kg", "Weigh 6 kg.\n", false),
            ("dropped", "5 kg", "Weigh 5 g.\n", true),
            ("added", "6 kg", "Weigh 6 kg.\n", false),
            ("added", "5 g", "Weigh 5 g.\n", true),
        ] {
            let b = [edited];
            let global = [(verb, "quantity", item.to_owned())];
            let ctx = LocalContext::new(original, &a, &b, &orig, &global);
            let found = try_local_hunk(&ctx, ((0, 1), (0, 1))).unwrap();
            assert_eq!(!found.is_empty(), marked, "{verb} {item}");
        }
    }

    #[test]
    fn local_window_matches_full_extraction_with_pounds_and_quantities() {
        let orig = "Header context line that keeps the guard zone wide enough.\n\n\
                    It costs £5 and weighs 5 kg on delivery.\n\n\
                    Middle paragraph with plenty of filler words for spacing.\n\n\
                    Another line that has 10 kg in storage.\n\n\
                    Footer context line that keeps the guard zone wide enough.\n";
        let edit = orig
            .replace("10 kg in storage", "10 g in storage")
            .replace("5 kg on delivery", "5 kg on pickup")
            .replace("Another line", "Line 7");
        let rep = report(orig, &edit);
        assert!(
            rep.lines.iter().any(
                |l| l.contains("dropped quantity: 10 kg") && l.contains("added quantity: 10 g")
            ),
            "{:?}",
            rep.lines
        );
        assert_eq!(rep.marked, 1, "{:?}", rep.lines);
    }

    #[test]
    fn local_window_handles_quotations_meaning_words_and_fences() {
        let orig = "Intro line with plenty of padding words before the fence.\n\n\
                    ```sh\n\
                    cargo build --release\n\
                    ```\n\n\
                    Run `make old` on Monday and we must keep this quotation intact.\n\n\
                    The chair said 'proceed carefully' yesterday.\n\n\
                    Closing line with plenty of padding words after the quote.\n";
        let edit = orig
            .replace("cargo build --release", "cargo build")
            .replace("`make old`", "`make new`")
            .replace("Monday", "Tuesday")
            .replace("must keep", "may keep")
            .replace("'proceed carefully'", "'proceed slowly'");
        let rep = report(orig, &edit);
        assert!(
            rep.lines.iter().any(|l| l.contains("dropped code:")),
            "{:?}",
            rep.lines
        );
        assert!(
            rep.lines
                .iter()
                .any(|l| l.contains("dropped meaning word: 'must' (1 before, 0 after)")),
            "{:?}",
            rep.lines
        );
        assert!(
            rep.lines
                .iter()
                .any(|l| l.contains("dropped quotation: proceed carefully")),
            "{:?}",
            rep.lines
        );
        assert_eq!(rep.marked, 3, "{:?}", rep.lines);
    }

    #[test]
    fn local_window_falls_back_on_unmatched_backticks_and_missing_newline() {
        // Unmatched backtick forces full-document fallback, including missing trailing newline.
        let orig = "Use ``unmatched here.\nPay 5";
        let edit = "Use ``unmatched here.\nPay 5\n10 `days` later";
        let rep = report(orig, edit);
        assert!(
            rep.lines.iter().any(|l| l.contains("added number: 10")),
            "{:?}",
            rep.lines
        );
        assert_eq!(rep.marked, 1, "{:?}", rep.lines);

        // Editing a line containing a backtick strictly inside a fenced code block falls back.
        let fenced_orig = "Start.\n\n````md\nline `one` here\nkeep\n````\n\nEnd.\n";
        let fenced_edit = "Start.\n\n````md\nline `two` here\nkeep\n````\n\nEnd.\n";
        let fenced = report(fenced_orig, fenced_edit);
        assert!(
            fenced.lines.iter().any(|l| l.contains("dropped code:")),
            "{:?}",
            fenced.lines
        );

        // Replacing balanced text with an unmatched backtick falls back safely.
        let bal_orig = "Intro line with padding words before the sample text.\n\n\
                        Run `ok` now.\n\n\
                        Outro line with padding words after the sample text.\n";
        let bal_edit = bal_orig.replace("Run `ok` now.", "Run `broken now.");
        let bal = report(bal_orig, &bal_edit);
        assert!(
            bal.lines.iter().any(|l| l.contains("dropped code: ok")),
            "{:?}",
            bal.lines
        );
    }

    #[test]
    fn local_window_expands_past_adjacent_code_block() {
        let orig = "First filler line for window size padding.\n\n\
                    ```text\nalpha\nbeta\ngamma\ndelta\n```\n\n\
                    Target line stays plain with 42 items.\n\n\
                    ```text\nepsilon\nzeta\neta\ntheta\n```\n\n\
                    Last filler line for window size padding.\n";
        let edit = orig.replace("42 items", "43 items");
        let rep = report(orig, &edit);
        assert!(
            rep.lines
                .iter()
                .any(|l| l.contains("dropped number: 42") && l.contains("added number: 43")),
            "{:?}",
            rep.lines
        );
        assert_eq!(rep.marked, 1, "{:?}", rep.lines);
    }

    fn full_doc_report(original: &str, edited: &str) -> Report {
        let a: Vec<&str> = original.split_inclusive('\n').collect();
        let b: Vec<&str> = edited.split_inclusive('\n').collect();
        let ka: Vec<&str> = a.iter().map(|l| l.trim_end_matches(['\r', '\n'])).collect();
        let kb: Vec<&str> = b.iter().map(|l| l.trim_end_matches(['\r', '\n'])).collect();
        let raw_hunks = hunks(&ka, &kb);
        let orig = Extracted::new(original);
        let edit = Extracted::new(edited);
        let global: Vec<Entry> = entries("dropped", missing_extracted(&orig, &edit))
            .chain(entries("changed", changed_extracted(&orig, &edit)))
            .chain(entries("added", added_extracted(&orig, &edit)))
            .collect();
        let wanted: HashSet<String> = global.iter().map(entry_key).collect();
        let mut placed = HashSet::new();
        let mut lines = Vec::new();
        let mut marked_hunks = 0;
        for &((a0, a1), (b0, b1)) in &raw_hunks {
            let mut text = a[..a0].concat();
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.extend(b[b0..b1].iter().chain(&a[a1..]).copied());
            let hunk_edit = Extracted::new(&text);
            let found: Vec<Entry> = entries("dropped", missing_extracted(&orig, &hunk_edit))
                .chain(entries("changed", changed_extracted(&orig, &hunk_edit)))
                .chain(entries("added", added_extracted(&orig, &hunk_edit)))
                .filter(|e| wanted.contains(&entry_key(e)))
                .collect();
            if !found.is_empty() {
                marked_hunks += 1;
            }
            placed.extend(found.iter().map(entry_key));
            let range = |(from, to): (usize, usize)| {
                format!("{},{}", from + usize::from(to > from), to - from)
            };
            let header = format!("@@ -{} +{} @@", range((a0, a1)), range((b0, b1)));
            if found.is_empty() {
                lines.push(header);
            } else {
                let joined = found.iter().map(entry_label).collect::<Vec<_>>().join("; ");
                lines.push(format!("! {header} {}", one_line(&joined)));
            }
            lines.extend(ka[a0..a1].iter().map(|l| format!("- {l}")));
            lines.extend(kb[b0..b1].iter().map(|l| format!("+ {l}")));
        }
        let unplaced: Vec<Entry> = global
            .into_iter()
            .filter(|e| !placed.contains(&entry_key(e)))
            .collect();
        if raw_hunks.is_empty() && unplaced.is_empty() {
            return Report {
                lines: vec!["No changes.".to_string()],
                marked: 0,
            };
        }
        lines.extend(
            unplaced
                .iter()
                .map(|e| format!("! {}", one_line(&entry_label(e)))),
        );
        let n = raw_hunks.len();
        lines.push(format!(
            "{n} hunk{}, {} marked, {} unplaced.",
            if n == 1 { "" } else { "s" },
            marked_hunks,
            unplaced.len()
        ));
        Report {
            lines,
            marked: marked_hunks + unplaced.len(),
        }
    }

    fn assert_matches_full_doc(original: &str, edited: &str) {
        let got = report(original, edited);
        let want = full_doc_report(original, edited);
        assert_eq!(
            got.marked, want.marked,
            "orig={original:?}\nedit={edited:?}"
        );
        assert_eq!(got.lines, want.lines, "orig={original:?}\nedit={edited:?}");
    }

    #[test]
    fn an_added_value_belongs_to_the_hunk_that_changes_its_unit() {
        let line =
            "The original paragraph finishes with the ordinary word that represents thirty\n";
        assert_matches_full_doc(
            &format!("{line}per cent\n"),
            &format!("Start.\n{line}done\n"),
        );
    }

    #[test]
    fn repeated_additions_follow_the_order_in_each_hunk() {
        let original = "Anchor.\n";
        let edited = "5 days.\nAnchor.\n12 hours and 5 days.\n";
        assert_matches_full_doc(original, edited);

        let orig = Extracted::new(original);
        let global: Vec<_> =
            entries("added", added_extracted(&orig, &Extracted::new(edited))).collect();
        let a = [original];
        let b = ["5 days.\n", original, "12 hours and 5 days.\n"];
        let ctx = LocalContext::new(original, &a, &b, &orig, &global);
        let local = Extracted::new("Anchor.\n12 hours and 5 days.\n");
        let expected: Vec<_> = entries("added", added_extracted(&orig, &local)).collect();
        assert_ne!(global, expected);
        assert_eq!(local_hunk_entries(&ctx, &orig, &local), Some(expected));
    }

    #[test]
    fn a_percentage_across_the_window_edge_cannot_hide_a_dropped_number() {
        let text =
            "The unchanged paragraph deliberately finishes with the percentage thirty\nper cent\n";
        assert_matches_full_doc(&format!("30\n{text}"), text);
    }

    #[test]
    fn currency_in_another_hunk_does_not_make_a_repeated_number_new() {
        let gap = "An entire unchanged paragraph separates these edits to the original document.\n";
        assert_matches_full_doc(
            &format!("5 pounds.\n{gap}"),
            &format!("£5 for 5 pounds.\n{gap}5 days.\n"),
        );
    }

    #[test]
    fn local_window_matches_full_doc_on_all_soundness_edge_cases() {
        // 1. `not_modal` > local raw count for `may` and `will` across hunks.
        let may_orig = "On 5 May Jones left.\n\n\
                        It may ship soon if checked with care and patience.\n\n\
                        Footer text with plenty of ordinary words.\n";
        let may_edit = may_orig
            .replace("On 5 May Jones left.", "Later they left.")
            .replace("It may ship", "It ships");
        assert_matches_full_doc(may_orig, &may_edit);

        let may_fence_orig = "Header line with plenty of padding words here.\n\n\
                              ```text\nMay Smith reviewed it.\n```\n\n\
                              It may run today after setup is complete.\n";
        let may_fence_edit = may_fence_orig.replace("May Smith", "Jane Doe");
        assert_matches_full_doc(may_fence_orig, &may_fence_edit);

        // 2. Edit strictly inside a fenced code block changing URL, number and `Will Smith`.
        let fence_orig = "Intro line with plenty of ordinary prose words.\n\n\
                          ```sh\n\
                          curl https://example.com/v1\n\
                          echo 42\n\
                          Will Smith signed\n\
                          ```\n\n\
                          Outro line with plenty of ordinary prose words.\n";
        let fence_edit = fence_orig
            .replace("https://example.com/v1", "https://example.com/v2")
            .replace("echo 42", "echo 99")
            .replace("Will Smith signed", "Jane Doe signed");
        assert_matches_full_doc(fence_orig, &fence_edit);

        // 3. Blank line strictly inside a fenced code block must not count as a paragraph break.
        let blank_fence_orig = "Start line with enough prose words before the quote.\n\n\
                                The chair said 'keep this\n\n\
                                ```text\nline one\n\nline two\n```\n\n\
                                safe forever' yesterday.\n";
        let blank_fence_edit = blank_fence_orig.replace("safe forever'", "safe today'");
        assert_matches_full_doc(blank_fence_orig, &blank_fence_edit);

        // 4. 64-byte code span and bare `-` lines must not satisfy the prose guard zone.
        let pad_code = format!("`{}`", "x".repeat(70));
        let dashes = "- ".repeat(35);
        for (orig, edit) in [
            (
                format!("Due 2026\n{pad_code}\n{dashes}\nMay arrive soon.\n"),
                format!("Due 2026\n{pad_code}\n{dashes}\nLater arrive soon.\n"),
            ),
            (
                format!("Allow 45\n{pad_code}\n{dashes}\nminutes today.\n"),
                format!("Allow 45\n{pad_code}\n{dashes}\nhours today.\n"),
            ),
            (
                format!("Scale up\n{pad_code}\n{dashes}\nto ten units.\n"),
                format!("Scale up\n{pad_code}\n{dashes}\nfor ten units.\n"),
            ),
        ] {
            assert_matches_full_doc(&orig, &edit);
        }

        // 5. Added surface-form mismatches across separate hunks and within a single hunk.
        let quote_orig = "Opening line with enough words for guard zone.\n\n\
                          Middle plain paragraph with no quote at all.\n\n\
                          Closing line with enough words for guard zone.\n";
        let quote_edit = quote_orig
            .replace("Opening line", "Opening said 'can I afford it'")
            .replace("Closing line", "Closing asked 'Can I afford it?'");
        assert_matches_full_doc(quote_orig, &quote_edit);

        let same_hunk_edit = quote_orig.replace(
            "Middle plain paragraph with no quote at all.",
            "Pay 1000 and 1,000. Said 'can I afford it' and 'Can I afford it?'.",
        );
        assert_matches_full_doc(quote_orig, &same_hunk_edit);

        // 6. Code-span fast path with non-code items, multiple code spans, unplaced items and
        // blank fence line after the hunk.
        let code_mix_orig = "Intro prose line with enough words for the guard zone.\n\n\
                             ```sh\ncargo build --release\n```\n\n\
                             Run `make old` and keep 'exact quote' intact.\n\n\
                             Long prose guard line containing substantially more than sixty four alphanumeric prose bytes before `open\n\
                             closed` trailing prose line for the guard zone.\n";
        let code_mix_edit = code_mix_orig
            .replace("cargo build --release", "cargo build")
            .replace("`make old`", "`make new`")
            .replace("'exact quote'", "'other quote'");
        assert_matches_full_doc(code_mix_orig, &code_mix_edit);
        assert_matches_full_doc("5\nx\n5\n", "6\nx\n6\n");

        // 7. Missing trailing newline and unmatched backticks.
        assert_matches_full_doc("Pay 5", "Pay 5\n10\n");
        assert!(!split_code_has_unmatched("no backticks here"));
        assert!(!split_code_has_unmatched("a ``x`y`` b `z` c"));
        assert!(split_code_has_unmatched("a `unmatched b"));
    }

    #[test]
    fn local_helpers_enforcing_boundaries_and_guards() {
        assert_eq!(compute_line_starts(&["ab\n", "c", "def\r\n"]), [0, 3, 4, 9]);
        assert!(is_blank_line("\n"));
        assert!(is_blank_line("\r\n"));
        assert!(!is_blank_line(" \n"));
        assert!(!is_blank_line("\r"));

        let ranges = [(2, 8), (12, 16)];
        assert!(!strictly_inside_code(&ranges, 1));
        assert!(!strictly_inside_code(&ranges, 2));
        assert!(strictly_inside_code(&ranges, 3));
        assert!(strictly_inside_code(&ranges, 7));
        assert!(!strictly_inside_code(&ranges, 8));
        assert!(!strictly_inside_code(&ranges, 12));
        assert!(strictly_inside_code(&ranges, 13));

        let fenced = "x ```ab\ncd``` y ``z`` w";
        let f_ranges = [(2, 13), (16, 21)];
        assert_eq!(enclosing_code_span(fenced, &f_ranges, 5, 10), Some(0));
        assert_eq!(enclosing_code_span(fenced, &f_ranges, 4, 10), None);
        assert_eq!(enclosing_code_span(fenced, &f_ranges, 5, 11), None);
        assert_eq!(enclosing_code_span(fenced, &f_ranges, 13, 14), None);
        assert_eq!(enclosing_code_span(fenced, &f_ranges, 18, 19), Some(1));
        assert_eq!(enclosing_code_span(fenced, &f_ranges, 22, 23), None);

        // prose_guard_stats: plain, leading code, middle code, full code, future range, URLs/punct.
        assert_eq!(prose_guard_stats("alpha beta ---\n", 0, &[]), (9, 2));
        assert_eq!(prose_guard_stats("code` end\n", 10, &[(5, 15)]), (3, 1));
        assert_eq!(
            prose_guard_stats("pre `code` post http://x https://y ...\n", 0, &[(4, 10)]),
            (7, 2)
        );
        assert_eq!(prose_guard_stats("inside\n", 10, &[(5, 20)]), (0, 0));
        assert_eq!(prose_guard_stats("abc\n", 0, &[(4, 10)]), (3, 1));
        assert_eq!(prose_guard_stats("abc\n", 0, &[(5, 10)]), (3, 1));

        // Direct LocalContext + try_local_hunk assertions on eligible and ineligible hunks.
        let orig_txt = "Intro words.\n\n```sh\ncargo build --release\n```\n\n\
                        End words.\n";
        let edit_txt = orig_txt.replace("cargo build --release", "cargo build");
        let a: Vec<&str> = orig_txt.split_inclusive('\n').collect();
        let b: Vec<&str> = edit_txt.split_inclusive('\n').collect();
        let orig = Extracted::new(orig_txt);
        let edit = Extracted::new(&edit_txt);
        let global: Vec<Entry> = entries("dropped", missing_extracted(&orig, &edit))
            .chain(entries("changed", changed_extracted(&orig, &edit)))
            .chain(entries("added", added_extracted(&orig, &edit)))
            .collect();
        let ctx = LocalContext::new(orig_txt, &a, &b, &orig, &global);
        assert!(ctx.need_local);
        assert!(ctx.code_span_safe);
        assert!(!ctx.need_blank);
        assert!(ctx.orig_unsigned.is_none());
        let found = try_local_hunk(&ctx, ((3, 4), (3, 4))).expect("code span fast path");
        assert_eq!(found.len(), 2, "{found:?}");

        // Ineligible: empty global, changed entry, pound in removed/added line, unmatched bt.
        let empty_ctx = LocalContext::new(orig_txt, &a, &b, &orig, &[]);
        assert!(!empty_ctx.need_local);
        assert!(try_local_hunk(&empty_ctx, ((3, 4), (3, 4))).is_none());

        let changed_global = vec![("changed", "quantifier", "narrowed".to_string())];
        let changed_ctx = LocalContext::new(orig_txt, &a, &b, &orig, &changed_global);
        assert!(!changed_ctx.need_local);
        assert!(!changed_ctx.code_span_safe);

        let quote_global = vec![("dropped", "quotation", "x".to_string())];
        let quote_ctx = LocalContext::new(orig_txt, &a, &b, &orig, &quote_global);
        assert!(quote_ctx.need_blank);
        assert!(quote_ctx.code_span_safe);

        let qty_global = vec![("dropped", "quantity", "5 kg".to_string())];
        let qty_ctx = LocalContext::new(orig_txt, &a, &b, &orig, &qty_global);
        assert!(qty_ctx.orig_unsigned.is_some());
        assert!(!qty_ctx.code_span_safe);

        for bad in [
            ("url", "https://example.com"),
            ("number", "5"),
            ("meaning word", "'may' (1 before, 0 after)"),
            ("meaning word", "'will' (1 before, 0 after)"),
        ] {
            let g = vec![("dropped", bad.0, bad.1.to_string())];
            let c = LocalContext::new(orig_txt, &a, &b, &orig, &g);
            assert!(!c.code_span_safe, "{bad:?}");
        }

        let pound_a = ["Cost £5.\n"];
        let pound_b = ["Cost $5.\n"];
        let p_orig = Extracted::new("Cost £5.\n");
        let p_global = vec![("dropped", "number", "£5".to_string())];
        let p_ctx = LocalContext::new("Cost £5.\n", &pound_a, &pound_b, &p_orig, &p_global);
        assert!(try_local_hunk(&p_ctx, ((0, 1), (0, 1))).is_none());
        let plain_a = ["Cost $5.\n"];
        let p_ins_ctx = LocalContext::new("Cost $5.\n", &plain_a, &pound_a, &p_orig, &p_global);
        assert!(try_local_hunk(&p_ins_ctx, ((0, 1), (0, 1))).is_none());

        // has_bt on removed line only vs added line only with unmatched backticks.
        let um_orig_txt = "Use ``unmatched here.\nPlain line.\n";
        let um_a: Vec<&str> = um_orig_txt.split_inclusive('\n').collect();
        let um_b = ["Clean line.\n", "Plain line.\n"];
        let um_orig = Extracted::new(um_orig_txt);
        let um_global = vec![("dropped", "code", "x".to_string())];
        let um_ctx = LocalContext::new(um_orig_txt, &um_a, &um_b, &um_orig, &um_global);
        assert!(try_local_hunk(&um_ctx, ((0, 1), (0, 1))).is_none());
        let um_clean_txt = "Plain line.\nAnother plain line.\n";
        let um_clean_a: Vec<&str> = um_clean_txt.split_inclusive('\n').collect();
        let um_ins_b = ["Plain line.\n", "Added `unmatched.\n"];
        let um_clean_orig = Extracted::new(um_clean_txt);
        let um_ins_ctx = LocalContext::new(
            um_clean_txt,
            &um_clean_a,
            &um_ins_b,
            &um_clean_orig,
            &um_global,
        );
        assert!(try_local_hunk(&um_ins_ctx, ((1, 2), (1, 2))).is_none());

        // Balanced inline backtick in both orig and edited line stays on the local fast path.
        let bal_txt = "Intro prose line with enough words for the guard zone.\n\n\
                       Run `ok` now.\n\n\
                       Outro prose line with enough words for the guard zone.\n";
        let bal_edit = bal_txt.replace("`ok`", "`go`");
        let ba: Vec<&str> = bal_txt.split_inclusive('\n').collect();
        let bb: Vec<&str> = bal_edit.split_inclusive('\n').collect();
        let b_orig = Extracted::new(bal_txt);
        let b_edit = Extracted::new(&bal_edit);
        let b_global: Vec<Entry> = entries("dropped", missing_extracted(&b_orig, &b_edit))
            .chain(entries("added", added_extracted(&b_orig, &b_edit)))
            .collect();
        let b_ctx = LocalContext::new(bal_txt, &ba, &bb, &b_orig, &b_global);
        let b_found = try_local_hunk(&b_ctx, ((2, 3), (2, 3))).expect("balanced local hunk");
        assert_eq!(
            b_found,
            vec![
                ("dropped", "code", "ok".to_string()),
                ("added", "code", "go".to_string())
            ]
        );
    }

    #[test]
    fn randomized_multi_hunk_markdown_matches_full_doc() {
        let fragments = [
            "The team may ship 1000 items within 45-60 minutes.\n",
            "On 5 May Jones left after paying £5 and 5 pounds.\n",
            "Will Smith must not skip `cargo test` at https://example.com/a.\n",
            "She said 'can I afford it' before lunch.\n",
            "He asked \"Can I afford it?\" after 10 kg arrived.\n",
            "Run ``a`b`` for up to 4 retries and pay 1,000 today.\n",
            "```sh\ncurl https://example.org/v1\necho 42\nMay Smith\n\nline two\n```\n",
            "--- ... --- ... --- ... ---\n",
            "\n",
            "Keep the closing sentence plain and brief.\n",
        ];
        let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for _ in 0..600 {
            let n = 4 + (next() as usize % 8);
            let mut orig_lines: Vec<&str> = (0..n)
                .map(|_| fragments[next() as usize % fragments.len()])
                .collect();
            let mut edit_lines = orig_lines.clone();
            let edits = 1 + (next() as usize % 4);
            for _ in 0..edits {
                let idx = next() as usize % edit_lines.len().max(1);
                match next() % 3 {
                    0 if !edit_lines.is_empty() => {
                        edit_lines[idx] = fragments[next() as usize % fragments.len()];
                    }
                    1 if !edit_lines.is_empty() => {
                        edit_lines.remove(idx);
                    }
                    _ => {
                        edit_lines.insert(idx, fragments[next() as usize % fragments.len()]);
                    }
                }
            }
            if next() % 5 == 0 {
                orig_lines.push("No trailing newline");
            }
            let original = orig_lines.concat();
            let edited = edit_lines.concat();
            assert_matches_full_doc(&original, &edited);
        }
    }
}
