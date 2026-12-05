// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use super::*;

type Calls = Mutex<Vec<Vec<String>>>;

/// A checker that lists `listed` for git and gives `lint` for each laconic-check call,
/// recording every command.
fn stub(
    listed: Result<&'static str, &'static str>,
    lint: (i32, &'static str),
) -> (Calls, impl Fn(&Calls, &[String]) -> Result<Output, Failure>) {
    let reply = move |calls: &Calls, command: &[String]| {
        calls.lock().unwrap().push(command.to_vec());
        match command[0].as_str() {
            "git" => match listed {
                Ok(files) => done(0, files, ""),
                Err(error) => Err(Failure::Spawn(error.into())),
            },
            _ if command[1] == "--version" => done(0, "laconic-check 9.9.9\n", ""),
            _ => done(lint.0, "a.md:1:1: em-dash: finding", lint.1),
        }
    };
    (Mutex::new(Vec::new()), reply)
}

fn speed(
    args: &[&str],
    listed: Result<&'static str, &'static str>,
    lint: (i32, &'static str),
) -> (Result<u8, Stop>, String, Vec<Vec<String>>) {
    let (calls, reply) = stub(listed, lint);
    let checker = |command: &[String], _: &Input| reply(&calls, command);
    let tools = Tools {
        checker: &checker,
        ..NONE
    };
    let (status, printed) = call(args, &tools);
    (status, printed, calls.into_inner().unwrap())
}

#[test]
fn lint_speed_times_one_lint_of_the_tracked_markdown_per_run() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a.md"), "abc").unwrap();
    fs::create_dir(dir.path().join("docs")).unwrap();
    fs::write(dir.path().join("docs/b.md"), "hello").unwrap();
    let root = arg(dir.path());
    let (status, printed, calls) = speed(
        &["lint-speed", "--root", &root, "--runs", "3"],
        Ok("a.md\0docs/b.md\0"),
        (0, ""),
    );
    assert_eq!(status, Ok(0));
    assert!(
        printed.starts_with(
            "2 Markdown files, 8 bytes; lint wall time of laconic-check 9.9.9 over 3 runs: median "
        ),
        "{printed}"
    );
    assert!(printed.ends_with(" s.\n"), "{printed}");
    let git = ["git", "-C", &root, "ls-files", "-z", "--", "*.md"].map(String::from);
    let version = ["laconic-check", "--version"].map(String::from);
    let lint = [
        "laconic-check".to_owned(),
        "lint".into(),
        "--warn".into(),
        arg(&dir.path().join("a.md")),
        arg(&dir.path().join("docs/b.md")),
    ];
    assert_eq!(calls, [&git[..], &version, &lint, &lint, &lint]);
}

#[test]
fn lint_speed_defaults_to_this_repository_and_5_runs() {
    let (status, printed, calls) = speed(&["lint-speed"], Ok("README.md\0"), (0, ""));
    assert_eq!(status, Ok(0));
    assert!(printed.contains(" over 5 runs: "), "{printed}");
    assert_eq!(calls[0][2], arg(&cases::root()));
    assert_eq!(calls.len(), 7);
    assert!(Cli::try_parse_from(["laconic-evals", "lint-speed", "--runs", "0"]).is_err());
}

#[test]
fn lint_speed_stops_when_a_step_fails() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("a.md"), "abc").unwrap();
    let root = arg(dir.path());
    let args = ["lint-speed", "--root", &root];
    let failed = |listed, lint| speed(&args, listed, lint).0;
    assert_eq!(
        failed(Err("not found"), (0, "")),
        Err(Stop::Failed("cannot run git: not found".into()))
    );
    assert_eq!(
        failed(Ok(""), (0, "")),
        Err(Stop::Failed(format!(
            "git tracks no Markdown files in {root}"
        )))
    );
    assert_eq!(
        failed(Ok("a.md\0"), (2, "laconic-check: cannot read a.md\n")),
        Err(Stop::Failed(
            "laconic-check exited 2: laconic-check: cannot read a.md".into()
        ))
    );
    let missing = arg(&dir.path().join("gone.md"));
    assert!(matches!(
        failed(Ok("gone.md\0"), (0, "")),
        Err(Stop::Failed(message)) if message.starts_with(&format!("{missing}: "))
    ));
    let (calls, reply) = stub(Ok("a.md\0"), (0, ""));
    let checker = |command: &[String], _: &Input| reply(&calls, command);
    let tools = Tools {
        checker: &checker,
        ..NONE
    };
    assert!(fails_on_a_closed_output(&args, &tools));
}

#[test]
fn lint_speed_median_averages_the_middle_pair_of_an_even_count() {
    use crate::lint_speed::median;
    assert_eq!(median(&[1.0]), 1.0);
    assert_eq!(median(&[1.0, 2.0, 9.0]), 2.0);
    assert_eq!(median(&[1.0, 2.0]), 1.5);
    assert_eq!(median(&[1.0, 2.0, 4.0, 9.0]), 3.0);
}
