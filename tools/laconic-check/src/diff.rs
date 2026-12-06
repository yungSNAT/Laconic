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

use crate::preserve::{added, changed, missing, negation_checks};

/// What `diff` prints, and how many hunks or items it marked.
pub struct Report {
    pub lines: Vec<String>,
    pub marked: usize,
}

/// A hunk: original lines `a.0..a.1` became edited lines `b.0..b.1`.
type Hunk = ((usize, usize), (usize, usize));

/// The most edits (deleted plus inserted lines) the line matching searches for; beyond it the
/// lines between the shared head and tail form one hunk, which still marks correctly.
const MAX_EDITS: usize = 1000;

pub fn report(original: &str, edited: &str) -> Report {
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
    let hunks = hunks(&ka, &kb);
    let global: Vec<String> = labels("dropped", missing(original, edited))
        .chain(labels("changed", changed(original, edited)))
        .chain(labels("added", added(original, edited)))
        .collect();
    // A change of line end alone is no hunk but can still change an item, such as a fenced block.
    if hunks.is_empty() && global.is_empty() {
        return Report {
            lines: vec!["No changes.".to_string()],
            marked: 0,
        };
    }
    let wanted: HashSet<&str> = global.iter().map(|l| key(l)).collect();
    let mut placed = HashSet::new();
    let (mut lines, mut marked) = (Vec::new(), 0);
    for &((a0, a1), (b0, b1)) in &hunks {
        let found: Vec<String> = if global.is_empty() {
            Vec::new()
        } else {
            let mut text = a[..a0].concat();
            // The original's last line has no line end and the hunk inserts after it.
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.extend(b[b0..b1].iter().chain(&a[a1..]).copied());
            labels("dropped", missing(original, &text))
                .chain(labels("changed", changed(original, &text)))
                .chain(labels("added", added(original, &text)))
                .filter(|l| wanted.contains(key(l)))
                .collect()
        };
        placed.extend(found.iter().map(|l| key(l).to_string()));
        let range =
            |(from, to): (usize, usize)| format!("{},{}", from + usize::from(to > from), to - from);
        let header = format!("@@ -{} +{} @@", range((a0, a1)), range((b0, b1)));
        if found.is_empty() {
            lines.push(header);
        } else {
            marked += 1;
            lines.push(format!("! {header} {}", one_line(&found.join("; "))));
        }
        lines.extend(ka[a0..a1].iter().map(|l| format!("- {l}")));
        lines.extend(kb[b0..b1].iter().map(|l| format!("+ {l}")));
    }
    let unplaced: Vec<&String> = global.iter().filter(|l| !placed.contains(key(l))).collect();
    lines.extend(unplaced.iter().map(|l| format!("! {}", one_line(l))));
    // A negation reworded with the same meaning marks nothing but is listed to check.
    lines.extend(negation_checks(original, edited).unwrap_or_default());
    let n = hunks.len();
    lines.push(format!(
        "{n} hunk{}, {marked} marked, {} unplaced.",
        if n == 1 { "" } else { "s" },
        unplaced.len()
    ));
    Report {
        lines,
        marked: marked + unplaced.len(),
    }
}

/// One `dropped kind: item` label for each item.
fn labels(
    verb: &'static str,
    items: BTreeMap<&'static str, Vec<String>>,
) -> impl Iterator<Item = String> {
    items
        .into_iter()
        .flat_map(move |(kind, list)| list.into_iter().map(move |i| format!("{verb} {kind}: {i}")))
}

/// An item that spans lines, such as a fenced block, written on one line.
fn one_line(text: &str) -> String {
    text.replace('\n', "\\n")
}

/// A label without a meaning word's counts, which differ between a hunk and the whole pair.
fn key(label: &str) -> &str {
    if label.starts_with("dropped meaning word: ") || label.starts_with("added meaning word: ") {
        label.rsplit_once(" (").map_or(label, |(word, _)| word)
    } else {
        label
    }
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
