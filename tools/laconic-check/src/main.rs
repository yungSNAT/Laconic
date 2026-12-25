// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! laconic-check: deterministic candidates for Laconic's house style.
//!
//! `lint` reports candidates in the original prose of Markdown files; a match is a
//! reason to look, not proof of a defect. `preserve` compares an original and an
//! edit and reports numbers, quantities, months, code spans, URLs, quotations, meaning words and
//! bounds the edit
//! dropped, and, as advice, those it added. `mcp` serves both as MCP tools on standard
//! input and output, and `lsp` publishes `lint`'s findings to an editor.

use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::process::ExitCode;

use laconic_check::mcp::Json;
use laconic_check::metrics::ProseMetrics;
use laconic_check::settings::{self, LineProtectCache, Settings};
use laconic_check::{
    VERSION, action, completions, diff, hook, instructions, lint, lsp, mcp, preserve, sample, sarif,
};

fn usage_text() -> String {
    let advisory: Vec<&str> = lint::RULES
        .iter()
        .filter(|r| r.advisory)
        .map(|r| r.name)
        .collect();
    format!(
        "usage:\n  laconic-check lint [options] <file.md | ->...\n  laconic-check preserve [--strict] [--loose] <original> <edited>\n  laconic-check diff [--receipt[=markdown|json]] <original> <edited>\n  laconic-check mcp\n  laconic-check lsp\n  laconic-check hook\n  laconic-check completions <bash|zsh|fish|powershell>\n  laconic-check instructions [config|rules]\n\n\
         lint options:\n  \
           --format <name>     output format: text (default), json or sarif\n  \
           --json              print one JSON document instead of a line a finding\n  \
           --sarif             print a SARIF 2.1.0 log instead of a line a finding\n  \
           --metrics           print distributional prose metrics per file and overall\n  \
           --statistics        print a count of findings by rule\n  \
           --sample            profile the rules that fire: hits, files, rate and examples\n  \
           --profile <name>    apply a register preset (email, report, docs, chat, essay)\n  \
           --disable <rules>   drop these rules' findings (comma-separated, repeatable)\n  \
           --only <rules>      keep only these rules' findings (comma-separated, repeatable)\n  \
           --max-findings <n>  fail only on more than n failing findings (default 0)\n  \
           --warn              never fail on findings\n  \
           --commit-msg        read each file as a Git commit message\n  \
           --config <file>     read settings from this file instead of laconic.toml or .laconic-check\n\n\
         lint exits 1 when it finds more candidates than --max-findings allows, unless\n\
         --warn is given; advisory findings ({}) never fail it. Each finding names\n\
         its rule, described under that name in {}\n\
         or a rule of the project file's [rules] section, named project/<id>.\n\
         preserve exits 1 when the edit dropped a protected item, replaced or swapped a\n\
         clear party (changed name), or narrowed 'each', 'every' or 'all' to 'most',\n\
         'some' or 'many' (changed quantifier). It also lists items the edit added, which\n\
         fail only with --strict (for a rewrite that must add nothing), other names to\n\
         check and possible negation reversals (check reversal). With --loose, a narrowed\n\
         quantifier (check quantifier) and a lost word of frequency, quantity, ability,\n\
         prediction, cause or hedging, such as 'often' or 'can', are listed to check\n\
         instead; a swap such as 'all' to 'some' adds a word, which --strict fails on.\n\
         A clean result does not check meaning.\n\
         diff prints the edit hunks of 2 texts by line and marks each that holds an item preserve\n\
         reports dropped, changed or added; with --receipt (markdown by default, or json) it prints a\n\
         structured preservation receipt with file names and line spans. It exits 1 when a hunk\n\
         or item is marked, so it is stricter than preserve without --strict, which ignores\n\
         additions. A moved line shows as a deletion and an insertion.\n\
         mcp serves lint and preserve as MCP tools over standard input and output; its\n\
         lint applies the laconic.toml or .laconic-check file in the directory it runs in.\n\
         lsp is a language server over standard input and output: it publishes lint's\n\
         findings for open Markdown documents, and their fixes as quick fixes, with the\n\
         settings of the laconic.toml or .laconic-check file in the workspace folder that holds each one.\n\
         hook reads a Claude Code or Codex Stop event on standard input and, once a turn,\n\
         asks the agent to look at lint's failing findings in the uncommitted Markdown of\n\
         the repository that holds the event's directory before it finishes.\n\
         completions prints a shell completion script for bash, zsh, fish or powershell.\n\
         instructions prints what a coding agent needs to use laconic-check in a repository;\n\
         its topics cover the project file and every rule.\n\
         --version prints the version and --help this text.",
        advisory.join(", "),
        lint::RULES_URL
    )
}

fn usage() -> ExitCode {
    eprintln!("{}", usage_text());
    ExitCode::from(2)
}

/// Reads a file, or standard input when the path is `-`.
fn read_raw(path: &str) -> io::Result<String> {
    if path == "-" {
        let mut text = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut text).map(|_| text)
    } else {
        fs::read_to_string(path)
    }
}

fn read(path: &str) -> Result<String, ExitCode> {
    read_raw(path).map_err(|e| {
        eprintln!("{path}: {e}");
        ExitCode::from(2)
    })
}

/// Reads a pair of files for `preserve` or `diff`, refusing `-` twice since standard input
/// can be read once.
fn read_pair(original: &str, edited: &str) -> Result<(String, String), ExitCode> {
    if original == "-" && edited == "-" {
        return Err(usage());
    }
    match (read(original), read(edited)) {
        (Ok(o), Ok(e)) => Ok((o, e)),
        (Err(code), _) | (_, Err(code)) => Err(code),
    }
}

/// `lint`'s options: the project file's settings, then the command line's.
#[derive(Debug, Default, PartialEq)]
struct Options {
    warn: bool,
    json: bool,
    sarif: bool,
    metrics: bool,
    statistics: bool,
    sample: bool,
    commit_msg: bool,
    settings: Settings,
    files: Vec<String>,
}

/// `lint`'s arguments, applied over the project file. Options may come anywhere before `--`;
/// after it, every argument is a file.
fn options(args: &[String]) -> Result<Options, String> {
    let mut cli = Options::default();
    let (mut config, mut max_findings, mut profile, mut format, mut operands) =
        (None, None, None, None, false);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if operands || arg == "-" || !arg.starts_with('-') {
            cli.files.push(arg.clone());
            continue;
        }
        let (name, inline) = match arg.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (arg.as_str(), None),
        };
        let takes_value = matches!(
            name,
            "--disable" | "--only" | "--max-findings" | "--config" | "--profile" | "--format"
        );
        if !takes_value
            && !matches!(
                name,
                "--" | "--warn"
                    | "--json"
                    | "--sarif"
                    | "--metrics"
                    | "--statistics"
                    | "--sample"
                    | "--commit-msg"
            )
        {
            return Err(format!("unknown option '{name}'"));
        }
        let value = match (takes_value, inline) {
            (true, Some(value)) => value,
            (true, None) => rest.next().ok_or(format!("{name} needs a value"))?,
            (false, Some(_)) => return Err(format!("{name} takes no value")),
            (false, None) => "",
        };
        match name {
            "--" => operands = true,
            "--warn" => cli.warn = true,
            "--json" => cli.json = true,
            "--sarif" => cli.sarif = true,
            "--metrics" => cli.metrics = true,
            "--statistics" => cli.statistics = true,
            "--sample" => cli.sample = true,
            "--commit-msg" => cli.commit_msg = true,
            "--disable" => cli.settings.disable.extend(settings::rule_names(value)),
            "--only" => cli.settings.only.extend(settings::rule_names(value)),
            "--max-findings" => max_findings = Some(settings::count(value)?),
            "--profile" => profile = Some(settings::profile(value)?),
            "--format" => match value {
                "text" | "json" | "sarif" => format = Some(value.to_owned()),
                _ => {
                    return Err(format!(
                        "unknown format '{value}'; expected text, json or sarif"
                    ));
                }
            },
            _ => config = Some(value.to_owned()),
        }
    }
    if let Some(fmt) = format.as_deref() {
        match fmt {
            "text" if cli.json || cli.sarif => {
                return Err("--format=text cannot be combined with --json or --sarif".into());
            }
            "json" => cli.json = true,
            "sarif" => cli.sarif = true,
            _ => {}
        }
    }
    if cli.json && cli.sarif {
        return Err("--json and --sarif cannot be combined".into());
    }
    if cli.sarif && cli.metrics {
        return Err("--sarif and --metrics cannot be combined".into());
    }
    let path = config.or_else(|| {
        settings::find_in(std::path::Path::new(".")).map(|p| p.to_string_lossy().into_owned())
    });
    let mut settings = match path {
        Some(path) => Settings::read(&path)?,
        None => Settings::default(),
    };
    // A rule named on the command line may be one of the project file's.
    for name in cli.settings.disable.iter().chain(&cli.settings.only) {
        settings.check_rule(name)?;
    }
    settings.disable.extend(cli.settings.disable);
    settings.only.extend(cli.settings.only);
    settings.max_findings = max_findings.unwrap_or(settings.max_findings);
    settings.profile = profile.or(settings.profile);
    Ok(Options { settings, ..cli })
}

/// Git's scissors line: it drops this line and everything after it from a commit message.
const SCISSORS: &str = "# ------------------------ >8 ------------------------";

/// The part of a commit message Git keeps when it opens an editor: lines from the scissors
/// line on are dropped and comment lines are blanked, so line numbers still match the file.
fn commit_message(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    for line in text.lines().take_while(|line| *line != SCISSORS) {
        if !line.starts_with('#') {
            kept.push_str(line);
        }
        kept.push('\n');
    }
    kept
}

struct LineOut<W> {
    out: W,
    open: bool,
    failed: bool,
}

impl<W: Write> LineOut<W> {
    fn new(out: W) -> Self {
        Self {
            out,
            open: true,
            failed: false,
        }
    }

    fn line(&mut self, line: std::fmt::Arguments<'_>) {
        if !self.open {
            return;
        }
        match writeln!(self.out, "{line}") {
            Ok(()) => {}
            Err(err) if err.kind() == io::ErrorKind::BrokenPipe => self.open = false,
            Err(err) => {
                eprintln!("laconic-check: {err}");
                self.open = false;
                self.failed = true;
            }
        }
    }
    fn flush(&mut self) {
        if !self.open {
            return;
        }
        match self.out.flush() {
            Ok(()) => {}
            Err(err) if err.kind() == io::ErrorKind::BrokenPipe => self.open = false,
            Err(err) => {
                eprintln!("laconic-check: {err}");
                self.open = false;
                self.failed = true;
            }
        }
    }
}

fn run_lint(options: &Options) -> ExitCode {
    let mut out = io::BufWriter::with_capacity(65_536, io::stdout().lock());
    run_lint_to(options, &mut out)
}

fn run_lint_to(options: &Options, out: &mut impl Write) -> ExitCode {
    let (mut findings, mut failing, mut suppressed, mut unread) = (Vec::new(), 0, 0, false);
    let mut out = LineOut::new(out);
    let (mut file_metrics, mut overall) = (Vec::new(), ProseMetrics::default());
    // `--statistics` counts each rule's findings after filtering.
    let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
    // `--sample` profiles the same findings, with the words they were found in.
    let mut profile = sample::Sample::default();
    let include_opt_in = options.settings.needs_opt_in();
    // `broken-link` resolves targets within the current folder, and only when it is on.
    let workspace = (options.settings.enables(lint::RuleId::BrokenLink) && !options.commit_msg)
        .then(|| lint::Workspace::new(std::path::Path::new(".")))
        .flatten();
    for file in &options.files {
        // Flush stdout before reporting an unreadable file so merged pipes keep exact order.
        let text = match read_raw(file) {
            Ok(t) if options.commit_msg => commit_message(&t),
            Ok(t) => t,
            Err(e) => {
                out.flush();
                eprintln!("{file}: {e}");
                unread = true;
                continue;
            }
        };
        if options.metrics || options.sample {
            let measured = ProseMetrics::measure(&text);
            profile.add_file(measured.words());
            overall.merge(&measured);
            file_metrics.push((file.clone(), measured));
        }
        // SARIF, samples, accepted words and protected phrases need the text of a finding's line.
        let lines: Vec<&str> = if options.sarif
            || options.sample
            || !options.settings.accept.is_empty()
            || !options.settings.protect.is_empty()
        {
            text.lines().collect()
        } else {
            Vec::new()
        };
        let uri = if options.sarif {
            sarif::artifact_uri(file)
        } else {
            String::new()
        };
        let folder = workspace
            .as_ref()
            .filter(|_| file != "-")
            .and_then(|w| w.folder_of(std::path::Path::new(file)));
        let place = workspace.as_ref().zip(folder.as_deref());
        let (found, silenced) =
            lint::lint_in(&text, &options.settings.rules, include_opt_in, place);
        suppressed += silenced;
        let mut protect_cache = LineProtectCache::default();
        for mut f in found {
            let line = f.line.checked_sub(1).and_then(|i| lines.get(i)).copied();
            if !options
                .settings
                .keeps_cached(&f, line.unwrap_or(""), &mut protect_cache)
            {
                continue;
            }
            let name = f.rule.name().to_owned();
            let advisory = options.settings.is_advisory(&f.rule);
            if options.statistics {
                *counts.entry(name.clone()).or_default() += 1;
            }
            if options.sample {
                profile.add(file, &name, f.line, line.unwrap_or(""));
            }
            f.message = options.settings.format_message(&f.rule, &f.message);
            if !advisory {
                failing += 1;
            }
            if options.json {
                let severity = if advisory { "note" } else { "warning" };
                let confidence = f.rule.confidence().as_str();
                findings.push(Json::Object(vec![
                    ("file".into(), Json::String(file.clone())),
                    ("line".into(), Json::Number(f.line.to_string())),
                    ("column".into(), Json::Number(f.column.to_string())),
                    ("rule".into(), Json::String(name)),
                    ("advisory".into(), Json::Bool(advisory)),
                    ("severity".into(), Json::String(severity.into())),
                    ("confidence".into(), Json::String(confidence.into())),
                    ("message".into(), Json::String(f.message)),
                    ("url".into(), f.rule.url().map_or(Json::Null, Json::String)),
                ]));
            } else if options.sarif {
                findings.push(sarif::result(
                    &uri,
                    f,
                    line.unwrap_or(""),
                    &options.settings.rules,
                    advisory,
                ));
            } else {
                out.line(format_args!(
                    "{file}:{}:{}: {name}: {}",
                    f.line, f.column, f.message
                ));
            }
        }
    }
    // Most findings first; a tie keeps the rules' alphabetical order.
    let mut counts: Vec<(String, usize)> = counts.into_iter().collect();
    counts.sort_by_key(|a| std::cmp::Reverse(a.1));
    if options.json {
        let mut fields = vec![
            ("scope".into(), Json::String(lint::SCOPE_NOTE.into())),
            ("findings".into(), Json::Array(findings)),
            ("failing".into(), Json::Number(failing.to_string())),
            ("suppressed".into(), Json::Number(suppressed.to_string())),
        ];
        if options.metrics {
            let files_json = file_metrics
                .iter()
                .map(|(file, m)| m.to_json(Some(file)))
                .collect();
            fields.push((
                "metrics".into(),
                Json::Object(vec![
                    ("files".into(), Json::Array(files_json)),
                    ("overall".into(), overall.to_json(None)),
                ]),
            ));
        }
        if options.statistics {
            let rules = counts
                .iter()
                .map(|(rule, n)| {
                    Json::Object(vec![
                        ("rule".into(), Json::String(rule.clone())),
                        ("findings".into(), Json::Number(n.to_string())),
                    ])
                })
                .collect();
            fields.push(("statistics".into(), Json::Array(rules)));
        }
        if options.sample {
            fields.push(("sample".into(), profile.to_json()));
        }
        out.line(format_args!("{}", mcp::to_string(&Json::Object(fields))));
    } else if options.sarif {
        out.line(format_args!(
            "{}",
            mcp::to_string(&sarif::log(findings, !unread, &options.settings.rules))
        ));
    } else if options.metrics {
        for (file, m) in &file_metrics {
            out.line(format_args!("{}", m.format_line(file)));
        }
        if file_metrics.len() > 1 {
            out.line(format_args!("{}", overall.format_line("overall")));
        }
    }
    out.flush();
    // Outside JSON, the statistics go to standard error, so standard output is unchanged.
    if options.statistics && !options.json {
        let width = counts.iter().map(|(r, _)| r.len()).max().unwrap_or(0);
        eprintln!("{:<width$}  findings", "rule");
        for (rule, n) in &counts {
            eprintln!("{rule:<width$}  {n}");
        }
    }
    if options.sample && !options.json {
        eprint!("{}", profile.to_text());
    }
    if unread || out.failed {
        ExitCode::from(2)
    } else if failing > options.settings.max_findings && !options.warn {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn main() -> ExitCode {
    // `env::args` panics on an argument that is not valid Unicode.
    let args: Vec<String> = match env::args_os().skip(1).map(OsString::into_string).collect() {
        Ok(args) => args,
        Err(arg) => {
            eprintln!(
                "laconic-check: an argument is not valid Unicode: {}",
                arg.to_string_lossy()
            );
            return ExitCode::from(2);
        }
    };
    match args.first().map(String::as_str) {
        Some("lint") => match options(&args[1..]) {
            Ok(options) if !options.files.is_empty() => run_lint(&options),
            Ok(_) => usage(),
            Err(message) => {
                eprintln!("laconic-check: {message}");
                ExitCode::from(2)
            }
        },
        Some("preserve") => {
            // `--strict` and `--loose` may come anywhere before `--`; after it, every argument
            // is a file.
            let (mut strict, mut loose, mut options, mut files) = (false, false, true, Vec::new());
            for arg in &args[1..] {
                match arg.as_str() {
                    "--strict" if options => strict = true,
                    "--loose" if options => loose = true,
                    "--" if options => options = false,
                    _ => files.push(arg),
                }
            }
            let [original, edited] = files[..] else {
                return usage();
            };
            let (original, edited) = match read_pair(original, edited) {
                Ok(pair) => pair,
                Err(code) => return code,
            };
            let report = preserve::report(&original, &edited, loose);
            for line in &report.lines {
                println!("{line}");
            }
            if report.dropped || (strict && report.added) {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            }
        }
        Some("diff") => {
            let (mut receipt_fmt, mut options, mut files) = (None, true, Vec::new());
            let mut rest = args[1..].iter().peekable();
            while let Some(arg) = rest.next() {
                if options && arg == "--" {
                    options = false;
                } else if options && arg == "--receipt" {
                    let has_extra = {
                        let (mut ops, mut opts) = (files.len(), true);
                        for next in rest.clone() {
                            if opts && next == "--" {
                                opts = false;
                            } else if !opts
                                || (next != "--receipt" && !next.starts_with("--receipt="))
                            {
                                ops += 1;
                            }
                        }
                        ops > 2
                    };
                    let fmt = match rest.peek().filter(|_| has_extra).map(|s| s.as_str()) {
                        Some("markdown") => {
                            rest.next();
                            diff::ReceiptFormat::Markdown
                        }
                        Some("json") => {
                            rest.next();
                            diff::ReceiptFormat::Json
                        }
                        _ => diff::ReceiptFormat::Markdown,
                    };
                    receipt_fmt = Some(fmt);
                } else if let Some(val) = options.then(|| arg.strip_prefix("--receipt=")).flatten()
                {
                    receipt_fmt = match val {
                        "markdown" => Some(diff::ReceiptFormat::Markdown),
                        "json" => Some(diff::ReceiptFormat::Json),
                        _ => {
                            eprintln!(
                                "laconic-check: unknown receipt format '{val}'; expected markdown or json"
                            );
                            return ExitCode::from(2);
                        }
                    };
                } else {
                    files.push(arg);
                }
            }
            let [original_path, edited_path] = files[..] else {
                return usage();
            };
            let (original, edited) = match read_pair(original_path, edited_path) {
                Ok(pair) => pair,
                Err(code) => return code,
            };
            let marked = if let Some(fmt) = receipt_fmt {
                let r = diff::receipt(&original, &edited);
                let formatted = r.format(fmt, original_path, edited_path);
                if matches!(fmt, diff::ReceiptFormat::Json) {
                    println!("{formatted}");
                } else {
                    print!("{formatted}");
                }
                r.marked + r.unplaced
            } else {
                let report = diff::report(&original, &edited);
                for line in &report.lines {
                    println!("{line}");
                }
                report.marked
            };
            if marked > 0 {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            }
        }
        Some("mcp") if args.len() == 1 => serve(),
        Some("--version") if args.len() == 1 => {
            println!("laconic-check {VERSION}");
            ExitCode::SUCCESS
        }
        Some("lsp") if args.len() == 1 => {
            match lsp::serve(std::io::stdin().lock(), std::io::stdout().lock()) {
                // The protocol's exit status: 0 after shutdown, 1 for an exit without one.
                Ok(true) => ExitCode::SUCCESS,
                Ok(false) => ExitCode::from(1),
                Err(e) => {
                    eprintln!("lsp: {e}");
                    ExitCode::from(2)
                }
            }
        }
        Some("hook") if args.len() == 1 => stop_hook(),
        Some("action-lint") if args.len() == 1 => action::from_env(),
        Some("completions") if args.len() == 2 => match completions::Shell::parse(&args[1]) {
            Some(shell) => {
                print!("{}", completions::script(shell));
                ExitCode::SUCCESS
            }
            None => {
                eprintln!(
                    "laconic-check: unknown shell '{}' (expected bash, zsh, fish or powershell)",
                    args[1]
                );
                ExitCode::from(2)
            }
        },
        Some("instructions") if args.len() <= 2 => {
            let topic = args.get(1).map(String::as_str);
            let topic = topic.filter(|t| !matches!(*t, "-h" | "--help"));
            match instructions::render(topic) {
                Some(text) => {
                    print!("{text}");
                    ExitCode::SUCCESS
                }
                None => {
                    eprint!(
                        "laconic-check: unknown topic '{}'\n{}",
                        args[1],
                        instructions::topics()
                    );
                    ExitCode::from(2)
                }
            }
        }
        Some("--help") if args.len() == 1 => {
            println!("{}", usage_text());
            ExitCode::SUCCESS
        }
        _ => usage(),
    }
}

/// Answers MCP requests, one JSON-RPC message a line, until standard input closes. A line
/// that is not UTF-8 is read with replacement characters and answered like any other.
fn serve() -> ExitCode {
    match mcp::serve(std::io::stdin().lock(), std::io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mcp: {e}");
            ExitCode::from(2)
        }
    }
}

/// Answers one Stop event on standard input with a block decision or nothing. Claude Code
/// reports exit status 1 as a hook error without blocking the turn.
fn stop_hook() -> ExitCode {
    let mut input = String::new();
    let read = std::io::Read::read_to_string(&mut std::io::stdin(), &mut input);
    match read
        .map_err(|e| e.to_string())
        .and_then(|_| hook::stop(&input))
    {
        Ok(decision) => {
            if let Some(decision) = decision {
                println!("{decision}");
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("laconic-check hook: {message}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
#[path = "main/tests.rs"]
mod tests;
