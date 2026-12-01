// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! The edit hunks between an original and an edited text, by line, each marked when it drops or
//! adds a protected item that `preserve` tracks: a number, quotation, negation, code and the
//! rest. A moved line is a deletion and an insertion, so each side is marked for what it holds.

use crate::preserve::{added, missing};

/// What `diff` prints, and whether any hunk was marked.
pub struct Report {
    pub lines: Vec<String>,
    pub marked: usize,
}

/// A hunk: original lines `a.0..a.1` became edited lines `b.0..b.1`.
type Hunk = ((usize, usize), (usize, usize));

pub fn report(original: &str, edited: &str) -> Report {
    let (a, b): (Vec<&str>, Vec<&str>) = (original.lines().collect(), edited.lines().collect());
    let hunks = hunks(&a, &b);
    if hunks.is_empty() {
        return Report {
            lines: vec!["No changes.".to_string()],
            marked: 0,
        };
    }
    let mut lines = Vec::new();
    let mut marked = 0;
    for &((a0, a1), (b0, b1)) in &hunks {
        let (old, new) = (a[a0..a1].join("\n"), b[b0..b1].join("\n"));
        let found: Vec<String> = [
            ("dropped", missing(&old, &new)),
            ("added", added(&old, &new)),
        ]
        .into_iter()
        .flat_map(|(verb, items)| {
            items
                .into_iter()
                .map(move |(kind, list)| format!("{verb} {kind}: {}", list.join(", ")))
        })
        .collect();
        let range =
            |(from, to): (usize, usize)| format!("{},{}", from + usize::from(to > from), to - from);
        let header = format!("@@ -{} +{} @@", range((a0, a1)), range((b0, b1)));
        if found.is_empty() {
            lines.push(header);
        } else {
            marked += 1;
            lines.push(format!("! {header} {}", found.join("; ")));
        }
        lines.extend(a[a0..a1].iter().map(|l| format!("- {l}")));
        lines.extend(b[b0..b1].iter().map(|l| format!("+ {l}")));
    }
    let n = hunks.len();
    lines.push(format!(
        "{n} hunk{}, {marked} marked.",
        if n == 1 { "" } else { "s" }
    ));
    Report { lines, marked }
}

/// Runs of changed lines, from the longest common subsequence of the lines between the shared
/// head and tail.
fn hunks(a: &[&str], b: &[&str]) -> Vec<Hunk> {
    let head = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let tail = a[head..]
        .iter()
        .rev()
        .zip(b[head..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let (n, m) = (a.len() - tail, b.len() - tail);
    // `lcs[i][j]`: the common length of a[i..n] and b[j..m], flattened.
    let width = m - head + 1;
    let at = |i: usize, j: usize| (i - head) * width + (j - head);
    let mut lcs = vec![0u32; (n - head + 1) * width];
    for i in (head..n).rev() {
        for j in (head..m).rev() {
            lcs[at(i, j)] = if a[i] == b[j] {
                lcs[at(i + 1, j + 1)] + 1
            } else {
                lcs[at(i + 1, j)].max(lcs[at(i, j + 1)])
            };
        }
    }
    let mut out = Vec::new();
    let (mut i, mut j, mut open) = (head, head, None);
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            if let Some((si, sj)) = open.take() {
                out.push(((si, i), (sj, j)));
            }
            (i, j) = (i + 1, j + 1);
            continue;
        }
        open.get_or_insert((i, j));
        if j == m || (i < n && lcs[at(i + 1, j)] >= lcs[at(i, j + 1)]) {
            i += 1;
        } else {
            j += 1;
        }
    }
    if let Some((si, sj)) = open {
        out.push(((si, n), (sj, m)));
    }
    out
}
