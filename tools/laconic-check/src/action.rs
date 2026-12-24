// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `laconic-check action-lint`: what the composite Action's retired `lint.sh` did. It runs `lint`,
//! with the binary in `LACONIC_CHECK`, on the files named in `LACONIC_FILES`, one path a line,
//! or on every Markdown file Git tracks, and prints each finding as a workflow annotation: an
//! error, or a warning for an advisory finding. `LACONIC_ARGS` holds further `lint` options.
//! The exit status is lint's highest across the calls. The Action is the only caller, so the
//! command is not in `--help` or the completions.

use std::collections::HashSet;
use std::env;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use crate::lint::RuleId;
use crate::settings::{self, Settings};

/// Windows caps a command line at 32,767 characters, so `lint` runs on batches of files whose
/// paths take at most this many UTF-16 units, counting 3 for each path's separator and quotes.
/// The rest holds the binary's path and the options.
const BATCH_LIMIT: usize = 24_000;

const CANNOT_LIST: &str = "::error::cannot list the Markdown files Git tracks; check out the repository first, or name files in the files input";

/// The Action's lint step, which passes its inputs in `LACONIC_FILES` and `LACONIC_ARGS`, and
/// the binary the install step verified in `LACONIC_CHECK`.
pub fn from_env() -> ExitCode {
    let var = |name| {
        env::var_os(name)
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    let exe = var("LACONIC_CHECK");
    if exe.is_empty() {
        println!("::error::LACONIC_CHECK names no binary to lint with");
        return ExitCode::from(2);
    }
    ExitCode::from(run(
        &var("LACONIC_FILES"),
        &var("LACONIC_ARGS"),
        Path::new(&exe),
        &mut io::stdout().lock(),
    ))
}

/// Runs the Action's lint step for `files` (`LACONIC_FILES`) and `args` (`LACONIC_ARGS`),
/// writing its output to `out`, and returns the exit status.
pub fn run(files: &str, args: &str, exe: &Path, out: &mut impl Write) -> u8 {
    run_with(files, args, out, |a, b| lint(exe, a, b))
}

fn run_with(
    files: &str,
    args: &str,
    out: &mut impl Write,
    mut invoke: impl FnMut(&[&str], &[String]) -> Result<(u8, String), String>,
) -> u8 {
    let mut files = match listed(files) {
        Ok(files) => files,
        Err(message) => return fail(out, &message),
    };
    // The Action splits args at spaces, tabs and new lines.
    let args: Vec<&str> = args
        .split([' ', '\t', '\n', '\r'])
        .filter(|arg| !arg.is_empty())
        .collect();
    let mut warn = false;
    let mut iter = args.iter();
    while let Some(&arg) = iter.next() {
        if arg == "--" {
            break;
        }
        if matches!(arg, "--json" | "--sarif") {
            let message = format!(
                "::error::the Action reads lint's text output, so args cannot include {arg}"
            );
            return fail(out, &message);
        }
        if arg == "--format" {
            if iter.next().copied() != Some("text") {
                return fail(
                    out,
                    "::error::the Action reads lint's text output, so args cannot include --format other than text",
                );
            }
        } else if let Some(fmt) = arg.strip_prefix("--format=") {
            if fmt != "text" {
                let message = format!(
                    "::error::the Action reads lint's text output, so args cannot include {arg}"
                );
                return fail(out, &message);
            }
        } else if matches!(
            arg,
            "--config" | "--profile" | "--max-findings" | "--only" | "--disable"
        ) {
            iter.next();
        } else if arg == "--warn" {
            warn = true;
        }
    }
    if files.is_empty() {
        let _ = writeln!(out, "No Markdown files to lint.");
        return 0;
    }
    for file in &mut files {
        if file.contains(['\n', '\r']) {
            let message = "::error::the Action cannot annotate a filename containing a line break";
            return fail(out, message);
        }
        if file.starts_with('-') {
            file.insert_str(0, "./");
        }
    }
    let settings = lint_settings(&args);
    let mut totals = Totals::default();
    let (mut start, mut size) = (0, 0);
    for (index, file) in files.iter().enumerate() {
        let units = file.encode_utf16().count() + 3;
        if index > start && size + units > BATCH_LIMIT {
            if let Err(message) =
                totals.call(&args, &files[start..index], &settings, out, &mut invoke)
            {
                return fail(out, &format!("::error::{message}"));
            }
            (start, size) = (index, 0);
        }
        size += units;
    }
    if let Err(message) = totals.call(&args, &files[start..], &settings, out, &mut invoke) {
        return fail(out, &format!("::error::{message}"));
    }
    let Totals {
        mut status,
        calls,
        failing,
    } = totals;
    // --max-findings applies to each call, so when every call passed without --warn, the
    // failing findings of all the calls are judged against it here.
    let max = settings.max_findings;
    if !warn && calls > 1 && status == 0 && failing > max {
        let _ = writeln!(
            out,
            "::error::{failing} failing findings across all the files, more than --max-findings allows ({max})"
        );
        status = 1;
    }
    status
}

/// What the `lint` calls came to: the highest exit status wins, 2 (an error) over 1 (too many
/// findings) over 0. A call that cannot run ends the step with 2, the highest status.
#[derive(Default)]
struct Totals {
    status: u8,
    calls: usize,
    failing: usize,
}

impl Totals {
    fn call(
        &mut self,
        args: &[&str],
        batch: &[String],
        settings: &Settings,
        out: &mut impl Write,
        invoke: &mut impl FnMut(&[&str], &[String]) -> Result<(u8, String), String>,
    ) -> Result<(), String> {
        let (code, text) = invoke(args, batch)?;
        // `args` may name files too.
        let files = batch
            .iter()
            .map(String::as_str)
            .chain(args.iter().copied())
            .collect();
        self.failing += annotate(&text, &files, settings, out);
        self.status = self.status.max(code);
        self.calls += 1;
        Ok(())
    }
}

fn fail(out: &mut impl Write, message: &str) -> u8 {
    let _ = writeln!(out, "{message}");
    2
}

/// The files to lint: those `list` names, one a line and each once, or else every Markdown file
/// Git tracks.
fn listed(list: &str) -> Result<Vec<String>, String> {
    if list.is_empty() {
        let output = Command::new("git")
            .args(["ls-files", "-z", "--", "*.md", "*.markdown"])
            .stderr(Stdio::inherit())
            .output();
        return match output {
            Ok(output) if output.status.success() => Ok(String::from_utf8_lossy(&output.stdout)
                .split('\0')
                .filter(|file| !file.is_empty())
                .map(str::to_owned)
                .collect()),
            _ => Err(CANNOT_LIST.into()),
        };
    }
    let mut seen = HashSet::new();
    Ok(list
        .split('\n')
        .map(|file| file.strip_suffix('\r').unwrap_or(file))
        .filter(|file| !file.is_empty() && seen.insert(*file))
        .map(str::to_owned)
        .collect())
}

/// Runs `lint` on `files`, returning its exit status and its standard output and error in the
/// order it wrote them.
fn lint(exe: &Path, args: &[&str], files: &[String]) -> Result<(u8, String), String> {
    let (reader, writer) = io::pipe().map_err(|e| format!("cannot read lint's output: {e}"))?;
    let mut command = Command::new(exe);
    command.arg("lint").args(args).args(files);
    command.stdout(writer.try_clone().map_err(|e| e.to_string())?);
    command.stderr(writer);
    let spawned = command.spawn();
    // The command holds the pipe's write ends; the reader sees the end once it is dropped.
    drop(command);
    let mut child = spawned.map_err(|e| format!("cannot run {}: {e}", exe.display()))?;
    let bytes = drain(reader)?;
    let status = child.wait().map_err(|e| e.to_string())?;
    Ok((
        exit_code(status.code(), signal(&status)),
        String::from_utf8_lossy(&bytes).into_owned(),
    ))
}

/// Every byte `reader` holds.
fn drain(mut reader: impl Read) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    reader
        .read_to_end(&mut bytes)
        .map_err(|e| format!("cannot read lint's output: {e}"))?;
    Ok(bytes)
}

/// The signal that ended a process, where the system says.
#[cfg(unix)]
fn signal(status: &std::process::ExitStatus) -> Option<i32> {
    std::os::unix::process::ExitStatusExt::signal(status)
}

#[cfg(not(unix))]
fn signal(_: &std::process::ExitStatus) -> Option<i32> {
    None
}

/// `lint`'s exit status, as a shell reports it: 128 plus the signal that ended it. Any other
/// status outside 0 to 255, such as a Windows crash code, counts as an error.
fn exit_code(code: Option<i32>, signal: Option<i32>) -> u8 {
    match (code, signal) {
        (Some(code), _) => u8::try_from(code).unwrap_or(2),
        (None, Some(signal)) => u8::try_from(128 + signal).unwrap_or(2),
        (None, None) => 2,
    }
}

/// Prints each line of lint's output, and an annotation for each finding in `files`. Returns the
/// number of failing findings. `settings` decide which those are, as a message may quote
/// '(advisory)' from the linted text.
pub fn annotate(
    text: &str,
    files: &HashSet<&str>,
    settings: &Settings,
    out: &mut impl Write,
) -> usize {
    let mut failing = 0;
    for line in text
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .filter(|line| !line.is_empty())
    {
        // Filename and message text must not be interpreted as workflow commands.
        let _ = writeln!(out, "laconic-check: {line}");
        let Some(finding) = Finding::parse(line, files) else {
            continue;
        };
        let level =
            if RuleId::named(finding.rule).is_some_and(|id| settings.is_advisory(&id.into())) {
                "warning"
            } else {
                failing += 1;
                "error"
            };
        let _ = writeln!(
            out,
            "::{level} file={},line={},col={},title={}::{}",
            property(finding.file),
            finding.line,
            finding.column,
            property(&format!("laconic-check {}", finding.rule)),
            message(finding.message)
        );
    }
    failing
}

/// A finding line, `file:line:column: rule: message`.
struct Finding<'a> {
    file: &'a str,
    line: &'a str,
    column: &'a str,
    rule: &'a str,
    message: &'a str,
}

impl<'a> Finding<'a> {
    /// The file is the longest of `files` that fits. Both a file name and a message, which may
    /// quote the linted text, can hold `:1:2: rule:`, so the line alone does not show where the
    /// name ends. `rule` is a built-in slug or `project/<id>`.
    fn parse(line: &'a str, files: &HashSet<&str>) -> Option<Finding<'a>> {
        line.match_indices(':').rev().find_map(|(at, _)| {
            if !files.contains(&line[..at]) {
                return None;
            }
            let (number, rest) = digits(&line[at + 1..])?;
            let (column, rest) = digits(rest.strip_prefix(':')?)?;
            let rest = rest.strip_prefix(": ")?;
            let (rule, message) = rest.split_once(": ")?;
            is_rule_name(rule).then_some(Finding {
                file: &line[..at],
                line: number,
                column,
                rule,
                message,
            })
        })
    }
}

fn is_rule_name(rule: &str) -> bool {
    if let Some(id) = rule.strip_prefix("project/") {
        return !id.is_empty()
            && !id.starts_with('-')
            && !id.ends_with('-')
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    }
    !rule.is_empty() && rule.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
}

/// A leading run of ASCII digits, and the rest.
fn digits(text: &str) -> Option<(&str, &str)> {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    (end > 0).then(|| text.split_at(end))
}

/// Workflow commands need '%', CR and LF escaped in messages.
fn message(text: &str) -> String {
    text.replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

/// And ',' and ':' too in properties.
fn property(text: &str) -> String {
    message(text).replace(',', "%2C").replace(':', "%3A")
}

/// The settings that decide which of `lint`'s findings fail: those of the project file
/// (`--config`'s, or the one in this directory), under the last `--max-findings` and `--profile`
/// before any `--` in `args`. `lint` itself rejects a bad option, value or project file, and
/// then reports no findings, so one is passed over here.
fn lint_settings(args: &[&str]) -> Settings {
    let (mut max, mut config, mut profile) = (None, None, None);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match *arg {
            "--" => break,
            "--max-findings" => max = rest.next().copied(),
            "--config" => config = rest.next().copied(),
            "--profile" => profile = rest.next().copied(),
            "--disable" | "--only" | "--format" => {
                rest.next();
            }
            _ => {
                if let Some(value) = arg.strip_prefix("--max-findings=") {
                    max = Some(value);
                } else if let Some(value) = arg.strip_prefix("--config=") {
                    config = Some(value);
                } else if let Some(value) = arg.strip_prefix("--profile=") {
                    profile = Some(value);
                }
            }
        }
    }
    let path = config
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .or_else(|| settings::find_in(Path::new(".")).map(|p| p.to_string_lossy().into_owned()));
    let mut settings = path
        .as_deref()
        .and_then(|path| Settings::read(path).ok())
        .unwrap_or_default();
    if let Some(value) = max.filter(|value| !value.is_empty()) {
        // A count too large to hold is beyond any count of findings.
        settings.max_findings = settings::count(value).unwrap_or(usize::MAX);
    }
    if let Some(profile) = profile.and_then(|name| settings::profile(name).ok()) {
        settings.profile = Some(profile);
    }
    settings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_finding_with_the_longest_file_name() {
        let found = Finding::parse(
            "a:1:2: x: b:3:4: color-rule: say 'colour'",
            &HashSet::from(["a", "a:1:2: x: b"]),
        )
        .unwrap();
        assert_eq!(
            (
                found.file,
                found.line,
                found.column,
                found.rule,
                found.message
            ),
            ("a:1:2: x: b", "3", "4", "color-rule", "say 'colour'")
        );
    }

    #[test]
    fn a_message_that_quotes_a_finding_stays_a_message() {
        let mut out = Vec::new();
        let line = "docs/a.md:1:4: broken-anchor: '#a:3:4: bad: hmm' matches no heading or id in this file";
        assert_eq!(
            annotate(
                line,
                &HashSet::from(["docs/a.md"]),
                &Settings::default(),
                &mut out
            ),
            1
        );
        let text = String::from_utf8(out).unwrap();
        assert!(
            text.contains(
                "\n::error file=docs/a.md,line=1,col=4,title=laconic-check broken-anchor::'#a:3:4: bad: hmm'"
            ),
            "{text}"
        );
    }

    #[test]
    fn a_line_that_is_no_finding_has_no_annotation() {
        for line in [
            "",
            ":1:2: rule: text",
            "a.md:1:2: project/: text",
            "a.md:1:2: project/-bad: text",
            "a.md:1:2: project/bad-: text",
            "a.md:1:2: project/a/b: text",
            "a.md:1:2: project/Bad: text",
            "a.md:1:2: Rule: text",
            "a.md:x:2: rule: text",
            "a.md:1:2:rule: text",
            "a.md:1:2: : text",
            "a.md: unreadable",
            "b.md:1:2: rule: text",
        ] {
            assert!(
                Finding::parse(line, &HashSet::from(["a.md"])).is_none(),
                "{line:?}"
            );
        }
    }

    #[test]
    fn project_rule_lines_parse_and_count_as_failing() {
        let parsed = Finding::parse(
            "a.md:1:2: project/no-pass-2: text (advisory)",
            &HashSet::from(["a.md"]),
        )
        .unwrap();
        assert_eq!(parsed.file, "a.md");
        assert_eq!(parsed.line, "1");
        assert_eq!(parsed.column, "2");
        assert_eq!(parsed.rule, "project/no-pass-2");
        assert_eq!(parsed.message, "text (advisory)");

        let mut out = Vec::new();
        let failing = annotate(
            "a.md:1:2: project/plain: 'utilise' (advisory)\r\nb.md:2:3: stacked-hedge: msg (advisory)\r\n",
            &HashSet::from(["a.md", "b.md"]),
            &Settings::default(),
            &mut out,
        );
        assert_eq!(failing, 1);
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains(
            "::error file=a.md,line=1,col=2,title=laconic-check project/plain::'utilise' (advisory)"
        ));
        assert!(text.contains(
            "::warning file=b.md,line=2,col=3,title=laconic-check stacked-hedge::msg (advisory)"
        ));
    }

    #[test]
    fn a_quoted_advisory_tag_does_not_excuse_a_failing_finding() {
        let mut out = Vec::new();
        let line =
            "a.md:1:4: broken-anchor: '#foo(advisory)' matches no heading or id in this file";
        assert_eq!(
            annotate(
                line,
                &HashSet::from(["a.md"]),
                &Settings::default(),
                &mut out
            ),
            1
        );
        let text = String::from_utf8(out).unwrap();
        assert!(
            text.contains(
                "\n::error file=a.md,line=1,col=4,title=laconic-check broken-anchor::'#foo(advisory)'"
            ),
            "{text}"
        );
    }

    #[test]
    fn crlf_lists_strip_trailing_cr_whilst_interior_cr_is_kept() {
        assert_eq!(
            listed("a.md\r\n\r\nb.md\r\na.md\r\n").unwrap(),
            vec!["a.md", "b.md"]
        );
        assert_eq!(listed("two\rclean.md\r\n").unwrap(), vec!["two\rclean.md"]);
        assert_eq!(
            run(
                "two\rclean.md\r\n",
                "--only\r\nplain\r\n",
                Path::new("missing"),
                &mut Vec::new()
            ),
            2
        );
    }

    #[test]
    fn escapes_follow_the_workflow_command_rules() {
        assert_eq!(message("100%\r\nx,y:z"), "100%25%0D%0Ax,y:z");
        assert_eq!(property("100%\r\nx,y:z"), "100%25%0D%0Ax%2Cy%3Az");
    }

    #[test]
    fn output_that_cannot_be_read_is_an_error() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("gone"))
            }
        }
        assert_eq!(drain(&b"ok"[..]), Ok(b"ok".to_vec()));
        assert_eq!(
            drain(Broken),
            Err("cannot read lint's output: gone".to_owned())
        );
    }

    #[test]
    fn a_lint_binary_that_cannot_run_fails_the_step_at_its_batch() {
        let exe = Path::new("/nonexistent/laconic-check");
        let mut out = Vec::new();
        assert_eq!(run("a.md", "", exe, &mut out), 2);
        let text = String::from_utf8(out).unwrap();
        assert!(
            text.starts_with("::error::cannot run /nonexistent/laconic-check: "),
            "{text}"
        );
        // Past the batch limit, the first batch fails before the rest is tried.
        let many: String = (0..BATCH_LIMIT / 8)
            .map(|n| format!("f{n:05}.md\n"))
            .collect();
        let mut out = Vec::new();
        assert_eq!(run(&many, "", exe, &mut out), 2);
        let text = String::from_utf8(out).unwrap();
        assert_eq!(text.lines().count(), 1, "{text}");
        assert!(text.starts_with("::error::cannot run "), "{text}");
    }

    #[test]
    fn the_last_max_findings_before_a_double_dash_counts() {
        let max = |args: &[&str]| lint_settings(args).max_findings;
        let args = [
            "--max-findings",
            "9",
            "--max-findings",
            "+02",
            "--",
            "--max-findings",
            "1",
        ];
        assert_eq!(max(&args), 2);
        assert_eq!(max(&["--max-findings=3", "--max-findings=007"]), 7);
        // Other options and operands leave the count alone.
        assert_eq!(max(&["--max-findings=5", "--warn", "a.md"]), 5);
        // An option's value is not an option, as in lint.
        assert_eq!(max(&["--only", "--max-findings", "--max-findings", "4"]), 4);
        assert_eq!(max(&["--max-findings=99999999999999999999999"]), usize::MAX);
    }

    #[test]
    fn the_active_profile_decides_which_findings_are_advisory() {
        let file = env::temp_dir().join(format!("laconic-action-{}.cfg", std::process::id()));
        std::fs::write(&file, "profile = chat\nmax-findings = 3\n").unwrap();
        let path_str = file.to_str().unwrap();
        let config = format!("--config={path_str}");
        let line = "a.md:1:4: bold-label: text";
        for (args, failing) in [
            (&[][..], 0),
            (&["--profile", "chat"], 1),
            (&["--profile=chat"], 1),
            (&["--profile=chat", "--profile", "docs"], 0),
            (&["--", "--profile=chat"], 0),
            (&["--config", path_str], 1),
            (&[&config], 1),
            (&[&config, "--profile=docs"], 0),
        ] {
            let settings = lint_settings(args);
            assert_eq!(
                annotate(line, &HashSet::from(["a.md"]), &settings, &mut Vec::new()),
                failing,
                "{args:?}"
            );
        }
        assert_eq!(lint_settings(&["--config", path_str]).max_findings, 3);
        assert_eq!(lint_settings(&[&config]).max_findings, 3);
        std::fs::remove_file(&file).unwrap();
    }

    #[test]
    fn a_status_outside_0_to_255_is_an_error() {
        let given = [
            Some(0),
            Some(1),
            Some(2),
            Some(-1_073_741_571),
            Some(256),
            None,
        ];
        assert_eq!(given.map(|code| exit_code(code, None)), [0, 1, 2, 2, 2, 2]);
        assert_eq!(
            [exit_code(None, Some(15)), exit_code(None, Some(9))],
            [143, 137]
        );
    }

    #[test]
    fn a_list_names_each_file_once() {
        assert_eq!(listed("a.md\n\nb.md\na.md\n").unwrap(), ["a.md", "b.md"]);
    }

    #[test]
    fn batches_follow_the_exact_limit_and_single_calls_skip_cross_call_check() {
        let sizes = |list: &str| {
            let mut batches = Vec::new();
            let code = run_with(list, "", &mut Vec::new(), |_, batch| {
                batches.push(batch.len());
                Ok((0, String::new()))
            });
            assert_eq!(code, 0);
            batches
        };
        assert_eq!(sizes(&"a".repeat(BATCH_LIMIT)), [1]);
        let exact = format!("{}\nbbbb\n", "a".repeat(BATCH_LIMIT - 10));
        assert_eq!(sizes(&exact), [2]);
        let over = format!("{}\nbbbbb\n", "a".repeat(BATCH_LIMIT - 10));
        assert_eq!(sizes(&over), [1, 1]);

        let mut out = Vec::new();
        let code = run_with("a.md", "--max-findings 0", &mut out, |_, _| {
            Ok((0, "a.md:1:1: us-spelling: color\n".into()))
        });
        assert_eq!(code, 0);
        let text = String::from_utf8(out).unwrap();
        assert!(!text.contains("across all the files"), "{text}");
    }
}
