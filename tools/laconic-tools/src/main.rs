// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Maintainer tooling for Laconic. Only maintainers and CI run it, so it stays
//! apart from the shipped `laconic-check` binary.
//!
//!   laconic-tools sync-rules [--check]   copy rules/laconic.md into every
//!                                        always-on snippet in INSTALL.md and
//!                                        the Cursor plugin's always-on rule
//!   laconic-tools check-pi [--runtime pi|omp]
//!                                        smoke-test the Pi or OMP package over RPC
//!   laconic-tools check-context-compat   check the Pi/OMP context compatibility helper
//!   laconic-tools gen-au-words <scowl-pre.txt> <style-manual.txt>
//!                                        regenerate laconic-check's US word list
//!   laconic-tools mcpb-manifest <version> <bundle-dir>
//!                                        write the MCP bundle's manifest.json
//!   laconic-tools package-manifests <version> <dist> <out>
//!                                        write a release's package manifests
//!   laconic-tools calibrate [--check] <human_detectors.json>
//!                                        measure each rule on an outside human corpus
//!   laconic-tools build-plugin-dist <destination>
//!                                        write the skills-only plugin that the
//!                                        Claude plugin directory reads
//!   laconic-tools vale-style [--check]   write vale/Laconic, a Vale style
//!                                        generated from laconic-check's rules
//!   laconic-tools web-page <wasm> <out>  build the browser checker from web/index.html
//!                                        and laconic-web's WebAssembly

mod au_words;
mod calibrate;
mod context_compat;
#[cfg(test)]
mod contracts;
mod packages;
mod pi_check;
mod plugin_dist;
mod vale_style;
mod web_page;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// An always-on snippet is a fenced Markdown block that starts with this heading.
const OPEN: &str = "```markdown\n## Output style\n\n";
const CLOSE: &str = "\n```";
/// One snippet per agent route; a changed marker must not silently drop a route.
const SNIPPETS: usize = 9;
/// rules/laconic.md is loaded into every session; keep it short.
const MAX_WORDS: usize = 240;
const RUN: &str = "cargo run --manifest-path tools/laconic-tools/Cargo.toml -- sync-rules";
/// The Cursor plugin's always-on rule, which `.cursor-plugin/plugin.json` names.
const CURSOR_RULE: &str = ".cursor-plugin/rules/laconic.mdc";

/// The Cursor rule for the compact rules `body`: Cursor's frontmatter, then the body.
fn cursor_rule(body: &str) -> String {
    format!(
        "---\ndescription: Laconic prose rules for concise, answer-first output in correct Australian English\nalwaysApply: true\n---\n\n{body}\n"
    )
}

/// The repository root: two levels above this crate.
fn root() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .ancestors()
        .nth(2)
        .unwrap_or(manifest)
        .to_path_buf()
}

/// `text` with CRLF and lone CR line endings as LF, as the Python script read it.
fn lf(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// The compact rules: rules/laconic.md without its title line.
fn rules_body(rules: &str) -> Result<String, String> {
    let (_, body) = rules
        .split_once('\n')
        .ok_or("rules/laconic.md has no rules under its title")?;
    Ok(body.trim().to_owned())
}

/// `install` with every snippet's body replaced by `body`, and the number of snippets.
fn synced(install: &str, body: &str) -> (String, usize) {
    let mut out = String::with_capacity(install.len());
    let mut rest = install;
    let mut count = 0;
    while let Some(start) = rest.find(OPEN) {
        let inner = start + OPEN.len();
        let Some(len) = rest[inner..].find(CLOSE) else {
            break;
        };
        out.push_str(&rest[..inner]);
        out.push_str(body);
        out.push_str(CLOSE);
        // Past the closing fence, so it cannot open the next snippet.
        rest = &rest[inner + len + CLOSE.len()..];
        count += 1;
    }
    out.push_str(rest);
    (out, count)
}

/// Writes the synced INSTALL.md and Cursor rule, or with `check` only reports whether either
/// differs.
fn sync_rules(root: &Path, check: bool) -> Result<String, String> {
    let read = |name: &str| {
        fs::read_to_string(root.join(name))
            .map(|text| lf(&text))
            .map_err(|e| format!("cannot read {name}: {e}"))
    };
    let body = rules_body(&read("rules/laconic.md")?)?;
    let words = body.split_whitespace().count();
    if words > MAX_WORDS {
        return Err(format!(
            "rules/laconic.md has {words} words; it is loaded into every session, so keep it to {MAX_WORDS}"
        ));
    }
    let install = read("INSTALL.md")?;
    let (updated, count) = synced(&install, &body);
    if count != SNIPPETS {
        return Err(format!(
            "expected {SNIPPETS} always-on snippets in INSTALL.md, found {count}"
        ));
    }
    let rule = cursor_rule(&body);
    // A missing rule file counts as out of date, so a fresh checkout's run writes it.
    let current = read(CURSOR_RULE).unwrap_or_default();
    if updated == install && current == rule {
        Ok("INSTALL.md snippets and the Cursor rule match rules/laconic.md".into())
    } else if check {
        Err(format!(
            "INSTALL.md snippets or the Cursor rule differ from rules/laconic.md; run {RUN}"
        ))
    } else {
        fs::write(root.join("INSTALL.md"), updated)
            .map_err(|e| format!("cannot write INSTALL.md: {e}"))?;
        let path = root.join(CURSOR_RULE);
        path.parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&path, rule))
            .map_err(|e| format!("cannot write {CURSOR_RULE}: {e}"))?;
        Ok("INSTALL.md snippets and the Cursor rule updated".into())
    }
}

const USAGE: &str = "usage: laconic-tools <sync-rules [--check] | check-pi [--runtime pi|omp] \
 | check-context-compat \
 | gen-au-words <scowl-pre.txt> <style-manual.txt> \
 | mcpb-manifest <version> <bundle-dir> \
 | package-manifests <version> <dist> <out> \
 | calibrate [--check] <human_detectors.json> \
 | build-plugin-dist <destination> | vale-style [--check] | web-page <wasm> <out>>";

fn run_check_command(args: &[&str]) -> Option<Result<String, String>> {
    Some(match args {
        ["sync-rules"] => sync_rules(&root(), false),
        ["sync-rules", "--check"] => sync_rules(&root(), true),
        ["check-pi"] => pi_check::run(&root(), "pi"),
        ["check-pi", "--runtime", runtime] => pi_check::run(&root(), runtime),
        ["check-context-compat"] => context_compat::run(&root()),
        ["calibrate", json] => calibrate::run(&root(), Path::new(json), false),
        ["calibrate", "--check", json] => calibrate::run(&root(), Path::new(json), true),
        ["vale-style"] => vale_style::run(&root(), false),
        ["vale-style", "--check"] => vale_style::run(&root(), true),
        _ => return None,
    })
}

fn run_build_command(args: &[&str]) -> Option<Result<String, String>> {
    Some(match args {
        ["gen-au-words", esdb, manual] => au_words::run(&root(), esdb, manual),
        ["mcpb-manifest", version, dir] => packages::write_mcpb_manifest(version, Path::new(dir)),
        ["package-manifests", version, dist, out] => {
            packages::write_manifests(version, Path::new(dist), Path::new(out))
        }
        ["build-plugin-dist", destination] => plugin_dist::build(&root(), Path::new(destination)),
        ["web-page", wasm, out] => web_page::run(&root(), Path::new(wasm), Path::new(out)),
        _ => return None,
    })
}

fn dispatch(args: &[&str]) -> Result<String, String> {
    run_check_command(args)
        .or_else(|| run_build_command(args))
        .unwrap_or_else(|| Err(USAGE.into()))
}

fn main() -> ExitCode {
    // `env::args` panics on an argument that is not valid Unicode.
    let args: Vec<String> = match std::env::args_os()
        .skip(1)
        .map(std::ffi::OsString::into_string)
        .collect()
    {
        Ok(args) => args,
        Err(arg) => {
            eprintln!(
                "laconic-tools: an argument is not valid Unicode: {}",
                arg.to_string_lossy()
            );
            return ExitCode::FAILURE;
        }
    };
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match dispatch(&arg_refs) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snippet(body: &str) -> String {
        format!("{OPEN}{body}{CLOSE}")
    }

    #[test]
    fn repository_snippets_match_the_rules() {
        assert_eq!(
            sync_rules(&root(), true),
            Ok("INSTALL.md snippets and the Cursor rule match rules/laconic.md".into())
        );
    }

    #[test]
    fn rules_body_drops_the_title_and_surrounding_space() {
        assert_eq!(lf("a\r\nb\rc\n"), "a\nb\nc\n");
        assert_eq!(
            rules_body(&lf("# Clear prose\r\n\r\nOne.\r\nTwo.\r\n")),
            Ok("One.\nTwo.".into())
        );
        assert!(rules_body("# Title only").is_err());
    }

    #[test]
    fn a_closing_fence_does_not_open_the_next_snippet() {
        // The Python regex consumed the closing fence, so this holds 1 snippet, not 2.
        let install = format!("{OPEN}old\n{OPEN}old{CLOSE}");
        let (out, count) = synced(&install, "new");
        assert_eq!(count, 1);
        assert_eq!(
            out,
            format!("{OPEN}new{CLOSE}markdown\n## Output style\n\nold{CLOSE}")
        );
    }

    #[test]
    fn synced_replaces_only_snippet_bodies() {
        let install = format!(
            "intro\n{}\nmiddle\n```markdown\nother block\n```\n{}\nend\n",
            snippet("old one"),
            snippet("old\ntwo")
        );
        let (out, count) = synced(&install, "new");
        assert_eq!(count, 2);
        assert_eq!(
            out,
            format!(
                "intro\n{}\nmiddle\n```markdown\nother block\n```\n{}\nend\n",
                snippet("new"),
                snippet("new")
            )
        );
    }

    #[test]
    fn synced_leaves_an_unclosed_snippet_alone() {
        let install = format!("{}\n{OPEN}never closed", snippet("old"));
        let (out, count) = synced(&install, "new");
        assert_eq!(count, 1);
        assert_eq!(out, format!("{}\n{OPEN}never closed", snippet("new")));
    }

    #[test]
    fn sync_rules_writes_reports_and_refuses() {
        let temp = pi_check::TempDir::new("laconic-tools-").unwrap();
        let dir = temp.0.clone();
        fs::create_dir_all(dir.join("rules")).unwrap();
        fs::write(dir.join("rules/laconic.md"), "# Title\n\nKeep it short.\n").unwrap();
        let stale = (0..SNIPPETS)
            .map(|_| snippet("old"))
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(dir.join("INSTALL.md"), &stale).unwrap();

        assert!(sync_rules(&dir, true).unwrap_err().contains("differ"));
        assert_eq!(fs::read_to_string(dir.join("INSTALL.md")).unwrap(), stale);
        assert!(!dir.join(CURSOR_RULE).exists());
        assert_eq!(
            sync_rules(&dir, false),
            Ok("INSTALL.md snippets and the Cursor rule updated".into())
        );
        assert!(sync_rules(&dir, true).is_ok());
        assert_eq!(
            fs::read_to_string(dir.join(CURSOR_RULE)).unwrap(),
            "---\ndescription: Laconic prose rules for concise, answer-first output in correct Australian English\nalwaysApply: true\n---\n\nKeep it short.\n"
        );
        // A hand edit to the Cursor rule alone is caught too.
        fs::write(dir.join(CURSOR_RULE), "edited").unwrap();
        assert!(sync_rules(&dir, true).unwrap_err().contains("Cursor rule"));
        assert!(sync_rules(&dir, false).is_ok());

        fs::write(dir.join("INSTALL.md"), snippet("old")).unwrap();
        assert!(sync_rules(&dir, false).unwrap_err().contains("found 1"));
        assert_eq!(
            fs::read_to_string(dir.join("INSTALL.md")).unwrap(),
            snippet("old")
        );

        let long = format!("# Title\n\n{}", "word ".repeat(MAX_WORDS + 1));
        fs::write(dir.join("rules/laconic.md"), long).unwrap();
        assert!(sync_rules(&dir, true).unwrap_err().contains("241 words"));
        fs::remove_dir_all(&dir).unwrap();
    }
}
