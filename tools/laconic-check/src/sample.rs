// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `lint --sample`: which rules fire on a body of text, and how often. It is built from the
//! findings `lint` keeps, so every rule, a project file's included, is profiled the same way.

use std::collections::{BTreeMap, BTreeSet};

use crate::mcp::Json;

/// The version of the `sample` object's JSON shape; it rises when a field changes or goes.
pub const SCHEMA: usize = 1;

/// The most example lines kept for a rule.
const EXAMPLES: usize = 2;

/// One rule's findings in a sample.
#[derive(Debug, Default)]
struct RuleSample {
    hits: usize,
    files: BTreeSet<usize>,
    /// File, line number and trimmed text of the first lines the rule fired on.
    examples: Vec<(String, usize, String)>,
}

/// The findings of a `lint` run, by rule, and the words they were found in.
#[derive(Debug, Default)]
pub struct Sample {
    files: usize,
    words: usize,
    rules: BTreeMap<String, RuleSample>,
}

/// One rule's row: its name, hits, files hit, hits per 1,000 words and examples.
type Row<'a> = (
    &'a str,
    usize,
    usize,
    Option<String>,
    &'a [(String, usize, String)],
);

impl Sample {
    /// Starts the next file, which holds `words` words.
    pub fn add_file(&mut self, words: usize) {
        self.files += 1;
        self.words += words;
    }

    /// Counts a finding of `rule` in the current file, on line `line`, whose text is `text`.
    pub fn add(&mut self, file: &str, rule: &str, line: usize, text: &str) {
        let entry = self.rules.entry(rule.to_owned()).or_default();
        entry.hits += 1;
        entry.files.insert(self.files);
        let seen = entry
            .examples
            .iter()
            .any(|(f, l, _)| f == file && *l == line);
        if entry.examples.len() < EXAMPLES && !seen {
            entry
                .examples
                .push((file.to_owned(), line, text.trim().to_owned()));
        }
    }

    /// The rules that fired, most hits first; a tie keeps the rules' alphabetical order.
    fn rows(&self) -> Vec<Row<'_>> {
        let mut rows: Vec<Row<'_>> = self
            .rules
            .iter()
            .map(|(rule, s)| {
                // No rate without words to divide by.
                let rate = (self.words > 0)
                    .then(|| format!("{:.2}", s.hits as f64 * 1000.0 / self.words as f64));
                (rule.as_str(), s.hits, s.files.len(), rate, &s.examples[..])
            })
            .collect();
        rows.sort_by_key(|row| std::cmp::Reverse(row.1));
        rows
    }

    /// The table `lint --sample` prints to standard error.
    pub fn to_text(&self) -> String {
        let rows = self.rows();
        let width = rows.iter().map(|r| r.0.len()).max().unwrap_or(0).max(4);
        let mut out = format!(
            "sample: files {}, words {}\n{:<width$}  {:>5}  {:>5}  {:>15}  examples\n",
            self.files, self.words, "rule", "hits", "files", "per 1,000 words"
        );
        for (rule, hits, files, rate, examples) in rows {
            let rate = rate.as_deref().unwrap_or("-");
            let mut lead = format!("{rule:<width$}  {hits:>5}  {files:>5}  {rate:>15}");
            for (file, line, text) in examples {
                out.push_str(&format!("{lead}  {file}:{line}: {text}\n"));
                lead = " ".repeat(lead.len());
            }
        }
        out
    }

    /// The `sample` object `lint --json --sample` adds.
    pub fn to_json(&self) -> Json {
        let number = |n: usize| Json::Number(n.to_string());
        let rules = self
            .rows()
            .into_iter()
            .map(|(rule, hits, files, rate, examples)| {
                let examples = examples
                    .iter()
                    .map(|(file, line, text)| {
                        Json::Object(vec![
                            ("file".into(), Json::String(file.clone())),
                            ("line".into(), number(*line)),
                            ("text".into(), Json::String(text.clone())),
                        ])
                    })
                    .collect();
                Json::Object(vec![
                    ("rule".into(), Json::String(rule.to_owned())),
                    ("hits".into(), number(hits)),
                    ("files".into(), number(files)),
                    (
                        "per_1000_words".into(),
                        rate.map_or(Json::Null, Json::Number),
                    ),
                    ("examples".into(), Json::Array(examples)),
                ])
            })
            .collect();
        Json::Object(vec![
            ("schema".into(), number(SCHEMA)),
            ("files".into(), number(self.files)),
            ("words".into(), number(self.words)),
            ("rules".into(), Json::Array(rules)),
        ])
    }
}
