// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Tests of the plugin directory build.

use super::icon::tests::png;
use super::wording::rows;
use super::*;
use crate::pi_check::TempDir;

fn plugin(extra: &[(&str, &str)]) -> Files {
    let mut files = Files::new();
    for (path, text) in [
        (MANIFEST, "{\"name\": \"laconic\"}\n"),
        ("README.md", "See [the skill](skills/laconic/SKILL.md).\n"),
        ("LICENSE", "licence\n"),
        (NOTICE_TEXT, "notice\n"),
        ("skills/laconic/SKILL.md", "---\nname: laconic\n---\n"),
        ("skills/laconic/LICENSE", "licence\n"),
        ("skills/laconic/references/a.yaml", "a: 1\n"),
    ]
    .iter()
    .chain(extra)
    {
        files.insert((*path).to_owned(), text.as_bytes().to_vec());
    }
    files.insert(ICON.to_owned(), png(1024, 1024));
    files
}

fn refused(path: &str, text: &str) -> String {
    check(&plugin(&[(path, text)])).expect_err(path)
}

#[test]
fn only_the_listing_icon_ships_as_an_image() {
    for (path, reason) in [
        ("icon.png", "outside skills/"),
        (".claude-plugin/logo.png", "outside skills/"),
        ("assets/icon.png", "outside skills/"),
        ("skills/laconic/icon.png", "the only image the build ships"),
    ] {
        let mut files = plugin(&[]);
        files.insert(path.to_owned(), png(1024, 1024));
        let error = check(&files).unwrap_err();
        assert!(error.contains(reason), "{path}: {error}");
    }
    let mut oblong = plugin(&[]);
    oblong.insert(ICON.to_owned(), png(1024, 1000));
    assert!(check(&oblong).unwrap_err().contains("square"));
}

#[test]
fn the_repository_builds_a_skills_only_plugin() {
    let temp = TempDir::new("laconic-plugin-dist-").unwrap();
    let out = temp.0.join("plugin");
    build(&crate::root(), &out).unwrap();
    for path in [
        MANIFEST,
        ICON,
        "README.md",
        "LICENSE",
        "NOTICE.txt",
        "skills/laconic/SKILL.md",
        "skills/laconic/NOTICE.txt",
        "skills/laconic-prose/SKILL.md",
        "skills/laconic-prose/NOTICE.txt",
    ] {
        assert!(out.join(path).is_file(), "{path}");
    }
    assert_eq!(
        fs::read(out.join(ICON)).unwrap(),
        fs::read(crate::root().join(ICON)).unwrap()
    );
    for path in [
        "hooks",
        "tools",
        ".cursor",
        "skills/laconic/agents",
        AUTHOR_CASES,
    ] {
        assert!(!out.join(path).exists(), "{path}");
    }
    let json = |path: &Path| -> Value { serde_json::from_slice(&fs::read(path).unwrap()).unwrap() };
    let read = |path: &str| fs::read_to_string(out.join(path)).unwrap();
    let main = fs::read_to_string(crate::root().join("skills/laconic/SKILL.md")).unwrap();
    assert!(main.contains("allowed-tools:"), "main keeps its tools");
    for skill in ["laconic", "laconic-prose"] {
        let text = read(&format!("skills/{skill}/SKILL.md"));
        assert!(!text.contains("allowed-tools"), "{skill}");
        assert!(text.contains("\nlicense: Apache-2.0 AND MIT\n"), "{skill}");
        let command = format!("`/{PLUGIN_NAME}:{skill}`");
        assert!(read("README.md").contains(&command), "{command}");
    }
    // The directory's policy asks for 3 working examples and a support channel.
    let readme = read("README.md");
    let section = |heading: &str| -> String {
        let (_, rest) = readme.split_once(heading).expect(heading);
        rest.split("\n## ").next().unwrap().to_owned()
    };
    let examples = section("\n## Examples\n");
    let prompt = format!("\n/{PLUGIN_NAME}:");
    assert!(examples.matches(&prompt).count() >= 3, "{examples}");
    let help = section("\n## Help\n");
    for link in ["Laconic/issues)", "/SECURITY.md)"] {
        assert!(help.contains(link), "Help lacks {link}");
    }
    let shipped = committed(&crate::root()).unwrap();
    for path in shipped.keys() {
        let name = path.rsplit('/').next().unwrap();
        assert!(name.contains('.') || name == LICENCE, "{path}");
        if path.ends_with(".md") {
            let text = read(path);
            let short = text.matches(NOTICE).count() - text.matches(NOTICE_TEXT).count();
            assert_eq!(short, 0, "{path} names NOTICE without its extension");
        }
    }
    assert!(read("skills/laconic-prose/SKILL.md").contains("[NOTICE.txt](NOTICE.txt)"));
    for (path, sentences) in rows(WORDING).unwrap() {
        let text = read(&path);
        for (source, directory) in sentences {
            assert!(text.contains(&directory), "{path} lacks {directory}");
            assert!(!text.contains(&source), "{path} has {source}");
        }
    }
    // `main`'s plugin name and its commands do not work in this edition.
    for (path, bytes) in &shipped {
        let text = String::from_utf8_lossy(bytes);
        for old in ["/laconic:", "laconic@laconic"] {
            assert!(!text.contains(old), "{path} has {old}");
        }
    }
    assert_eq!(json(&out.join(MANIFEST))["name"], PLUGIN_NAME);
    assert_eq!(json(&crate::root().join(MANIFEST))["name"], "laconic");
    // The build reads Git blobs. A Windows checkout can have different line endings.
    assert_eq!(fs::read(out.join(LICENCE)).unwrap(), shipped[LICENCE]);
    for skill in ["laconic", "laconic-prose"] {
        assert!(!out.join(format!("skills/{skill}/LICENSE")).exists());
    }
    fn mit_terms(text: &str) -> &str {
        text.split_once("MIT License\n\n")
            .unwrap()
            .1
            .split_once("\n\nAustralian Government Style Manual:")
            .unwrap()
            .0
    }
    for path in [
        NOTICE_TEXT,
        "skills/laconic/NOTICE.txt",
        "skills/laconic-prose/NOTICE.txt",
    ] {
        let original = std::str::from_utf8(&shipped[path]).unwrap();
        assert_eq!(mit_terms(&read(path)), mit_terms(original), "{path}");
    }
    for source in [
        "github.com/ryanduguid",
        "github.com/yungSNAT/laconic",
        "github.com/ayghri/i-have-adhd",
        "github.com/blader/humanizer",
        "github.com/conorbronsdon/avoid-ai-writing",
        "github.com/Nanako0129/sepia",
        "www.stylemanual.gov.au",
        "law.unimelb.edu.au",
        "keepachangelog.com/en/1.1.0/",
    ] {
        assert!(readme.contains(source), "missing source {source}");
    }
    let version = json(&out.join(MANIFEST))["version"].clone();
    assert!(version.is_string());
    assert_eq!(
        version,
        json(&crate::root().join(VERSION_SOURCE))["version"]
    );
    assert!(build(&crate::root(), &out).is_err(), "an existing folder");
}

#[test]
fn a_skills_only_plugin_passes() {
    assert_eq!(check(&plugin(&[])), Ok(12));
}

#[test]
fn disallowed_paths_are_refused() {
    for path in [
        "hooks/hooks.json",
        "tools/laconic-check/mcp/server.mjs",
        ".mcp.json",
        "skills/README.md",
        ".cursor/skills/laconic/SKILL.md",
        "skills/laconic/.claude/settings.json",
        "skills/laconic/.DS_Store",
        "skills/laconic/references/SKILL.md",
    ] {
        refused(path, "{}\n");
    }
}

#[test]
fn disallowed_file_types_are_refused() {
    for path in [
        "skills/laconic/scripts/run.sh",
        "skills/laconic/scripts/check.py",
        "skills/laconic/server.mjs",
        "skills/laconic/agents/gemini.toml",
        "skills/laconic/icon.png",
        "skills/laconic/bin/tool",
        "skills/laconic/NOTICE",
        "skills/laconic/references/LICENCE",
    ] {
        assert!(refused(path, "x\n").contains("not Markdown"), "{path}");
    }
}

#[test]
fn unreadable_large_or_script_text_is_refused() {
    let large = "x".repeat(MAX_BYTES + 1);
    assert!(refused("skills/laconic/big.md", &large).contains("bytes"));
    assert!(refused("skills/laconic/nul.md", "a\0b").contains("NUL"));
    assert!(refused("skills/laconic/run.md", "#!/bin/sh\n").contains("#!"));
    let mut binary = plugin(&[]);
    binary.insert("skills/laconic/bad.txt".into(), vec![0xff, 0xfe]);
    assert!(check(&binary).unwrap_err().contains("UTF-8"));
}

#[test]
fn skills_that_run_commands_are_refused() {
    let bang = refused("skills/laconic/more.md", "Status: !`git status`\n");
    assert!(bang.contains("!`"), "{bang}");
    let hooks = "---\nname: laconic-x\nhooks:\n  Stop: []\n---\nBody\n";
    assert!(refused("skills/laconic-x/SKILL.md", hooks).contains("hooks"));
    let crlf = hooks.replace('\n', "\r\n");
    assert!(refused("skills/laconic-x/SKILL.md", &crlf).contains("hooks"));
    let body = "---\nname: laconic-x\n---\nhooks: are fine in the body\n";
    assert!(check(&plugin(&[("skills/laconic-x/SKILL.md", body)])).is_ok());
}

#[test]
fn only_the_tools_the_directory_accepts_stay_pre_approved() {
    let skill = |list: &str| format!("---\nname: x\n{list}license: MIT\n---\n- Bash\n");
    for (list, left) in [
        (
            "allowed-tools:\n  - Bash(laconic-check lint --warn -)\n  - mcp__a__b\n",
            "",
        ),
        ("allowedTools:\n- Write\n", ""),
        (
            "allowed-tools:\n- Bash(git:*)\n-note: kept\n",
            "-note: kept\n",
        ),
        (
            "allowed-tools:\n-\tBash(git:*)\n-\tRead\n",
            "allowed-tools:\n-\tRead\n",
        ),
        ("allowed-tools:\n  - Write\n\n  - Edit\n", ""),
        ("ALLOWED-TOOLS:\n  - Bash\n", ""),
        ("allowedTools:\n- Bash\n# note\n- Edit\n", "# note\n"),
        ("'AllowedTools' :\n  - Bash\n  \n  - Edit\n", ""),
        (
            "aLLoWeD-tOOls:\n  - Read\n\n  - Bash\n  - Grep\n",
            "aLLoWeD-tOOls:\n  - Read\n  - Grep\n",
        ),
        (
            "allowed-tools:\n  - Read\n  - Bash(ls)\n  - Grep\n",
            "allowed-tools:\n  - Read\n  - Grep\n",
        ),
        ("tags:\n  - Bash\n", "tags:\n  - Bash\n"),
        ("allowed-tools: Bash(ls)\n", "allowed-tools: Bash(ls)\n"),
    ] {
        assert_eq!(directory_skill(&skill(list)), skill(left), "{list}");
        let crlf = |text: &str| skill(text).replace('\n', "\r\n");
        assert_eq!(directory_skill(&crlf(list)), crlf(left), "{list}");
    }
    let last = "---\nname: x\nallowed-tools:\n  - Bash\n---\nBody\n";
    assert_eq!(directory_skill(last), "---\nname: x\n---\nBody\n");
    for plain in [
        "allowed-tools:\n  - Bash\n",
        "---\nname: x\nallowed-tools:\n  - Bash\n",
        "Text\nallowed-tools:\n  - Bash\n---\nMore text\n",
    ] {
        assert_eq!(directory_skill(plain), plain, "no front matter");
    }
}

#[test]
fn tool_lists_leave_descriptions_and_sibling_fields_unchanged() {
    let prose = "---\ndescription: |\n  AllowedTools:\n  This is an example.\n  AllowedTools: Write\nname: demo\n---\n";
    let indented = "---\n# note\n\n  'allowedTools':\n    - Read\n    - Bash\n  name: demo\n---\n";
    let nested =
        "---\nname: x\nmetadata:\n  allowed-tools:\n    - Write\n  description: sample\n---\n";
    let safe = indented.replace("    - Bash\n", "");
    for (text, wanted) in [(prose, prose), (indented, safe.as_str()), (nested, nested)] {
        for end in ["\n", "\r\n"] {
            let output = directory_skill(&text.replace('\n', end));
            assert_eq!(output, wanted.replace('\n', end));
            assert_eq!(refused_tool(&output), None);
        }
    }
}

#[test]
fn only_a_complete_permission_key_can_preapprove_tools() {
    for sibling in [
        "disallowed-tools: Write",
        "unrelatedAllowedTools: Write",
        "'not-allowed-tools': Write",
        "description: \"allowed-tools: Write\"",
        "description: 'For example, allowedTools: Edit'",
        "description: \"Example {allowed-tools: Bash}\"",
    ] {
        for end in ["\n", "\r\n"] {
            let text = format!("---\n{sibling}\n'AllowedTools':\n  - Read\n  - Edit\n---\n");
            let input = text.replace('\n', end);
            assert_eq!(refused_tool(&input), Some("Edit"), "{sibling}");
            let safe = directory_skill(&input);
            assert_eq!(safe, text.replace("  - Edit\n", "").replace('\n', end));
            assert_eq!(refused_tool(&safe), None, "{sibling}");
        }
    }
}

#[test]
fn tool_comments_cannot_extend_a_multiline_description() {
    for (tools, kept) in [
        ("  - Edit\n", ""),
        ("  - Read\n  - Edit\n", "allowed-tools:\n  - Read\n"),
    ] {
        let description = "---\ndescription: |\n  Example\n";
        for end in ["\n", "\r\n"] {
            let input = format!("{description}allowed-tools:\n  # note\n{tools}---\n");
            let safe = directory_skill(&input.replace('\n', end));
            assert_eq!(
                safe,
                format!("{description}# note\n{kept}---\n").replace('\n', end)
            );
            assert_eq!(refused_tool(&safe), None);
        }
    }
}

#[test]
fn tool_examples_in_the_body_are_not_declarations() {
    for end in ["\n", "\r\n"] {
        let text = "---\nname: x\n---\nAllowedTools: Write\n".replace('\n', end);
        assert_eq!(directory_skill(&text), text);
        assert_eq!(refused_tool(&text), None);
        let field = "---\nname: x\n---extra: field\nAllowedTools: Write\n---\n";
        assert_eq!(refused_tool(&field.replace('\n', end)), Some("Write"));
    }
}

#[test]
fn filtering_the_last_field_keeps_body_examples_out_of_policy() {
    for comment in ["", "  # example\n"] {
        for end in ["\n", "\r\n"] {
            let input =
                format!("---\nallowed-tools:\n{comment}  - Write\n---\nAllowedTools: Bash\n");
            let body = format!("---\n{}---\nAllowedTools: Bash\n", comment.trim_start());
            let output = directory_skill(&input.replace('\n', end));
            assert_eq!(output, body.replace('\n', end));
            assert_eq!(refused_tool(&output), None);
        }
    }
}

#[test]
fn quoted_tools_and_comments_survive_filtering() {
    for list in [
        "allowed-tools:\n  - 'Read'\n  - \"LS\"\n  - Grep # search\n",
        "allowedTools: # safe tools\n  - Glob\n",
        "allowed-tools: # AllowedTools: Bash\n  - Read\n",
        "# allowed-tools: Write\nallowedTools:\n  - LS # example allowed-tools: Bash\n",
    ] {
        for end in ["\n", "\r\n"] {
            let input =
                format!("---\n{list}  - Write # forbidden\nname: x\n---\n").replace('\n', end);
            let safe = directory_skill(&input);
            assert_eq!(
                safe,
                format!("---\n{list}name: x\n---\n").replace('\n', end)
            );
            assert_eq!(refused_tool(&safe), None);
        }
    }
}

#[test]
fn tool_lists_reject_misaligned_entries_without_promoting_continuations() {
    for list in [
        "- Write\n  - Read",
        "  - Write\n- Read",
        "  - Read\n    - Grep",
        "-\tRead\n  # example\n  -\tLS",
        "- LS # example allowed-tools: Bash\n  - Write # forbidden",
        "  - Glob\n\n# example\n- Read",
    ] {
        for end in ["\n", "\r\n"] {
            let text = format!("---\nallowed-tools:\n{list}\nname: x\n---\n").replace('\n', end);
            let output = directory_skill(&text);
            assert_eq!(output, text, "{list}");
            assert!(refused_tool(&output).is_some(), "{list}");
        }
    }
}

#[test]
fn hashes_in_quoted_tools_are_not_comments() {
    for entry in [
        r#""Bash(echo # example)""#,
        "'Bash(echo # example)' # drop",
        r#""Bash(echo \"a # b\")" # drop"#,
        "'Bash(it''s # here)' # drop",
        "'Bash(echo test: # value)'",
        "\"Read # more\"",
    ] {
        for end in ["\n", "\r\n"] {
            let text = format!("---\nname: x\nallowed-tools:\n  - {entry}\n  - Read # keep\n---\n");
            let safe = directory_skill(&text.replace('\n', end));
            assert_eq!(
                safe,
                "---\nname: x\nallowed-tools:\n  - Read # keep\n---\n".replace('\n', end),
                "{entry}"
            );
            assert_eq!(refused_tool(&safe), None);
        }
    }
}

#[test]
fn unsupported_lists_reach_the_policy_check() {
    for list in [
        "  [Read, Bash]",
        "  - [Read, Bash]",
        "- Read\n-Bash(git:*)",
        "- Read\n-Bash(git:*) # note: x",
        "- Read\n-Bash(echo#x) # note: x",
        "- Read\n-Write # note: x",
        "- Read\n---Edit",
        "  {tool: Bash}",
        "  - tool: Bash",
        "  - tool:\tRead",
        "  - Read:",
        "  - - Bash",
        "  - - Read",
        "  -\t-\tRead",
        "  - ? Read",
        "  - # group\n    - Read",
        "  -\t# group\n    - LS",
        "  -   \n    - Glob",
        "- # group\n  - Grep",
        "  -\n    - Read",
        "  - # group\n    - Write",
        "  - &group\n    - Read",
        "  - !group\n    - Glob",
        "  - 'key': Read",
        "  - 'Read' trailing",
        "  - \"Bash(echo # missing quote)",
    ] {
        for end in ["\n", "\r\n"] {
            let input = format!("---\nallowed-tools:\n{list}\nname: x\n---\n").replace('\n', end);
            let output = directory_skill(&input);
            assert_eq!(output, input, "{list}");
            assert!(refused_tool(&output).is_some(), "{list}");
        }
    }
}

#[test]
fn a_tool_the_directory_refuses_fails_the_build() {
    for (list, tool) in [
        (
            "allowed-tools: Bash(laconic-check lint --warn -)",
            "Bash(laconic-check",
        ),
        ("allowedTools: Read, Write", "Write"),
        ("ALLOWED-TOOLS: Write", "Write"),
        ("'AllowedTools' :\n  - Read\n\n  - Edit", "Edit"),
        ("Å: {aLlOwEdToOlS: Bash}", "Bash}"),
        ("allowed-tools: Read\nALLOWED-TOOLS: Task", "Task"),
        (
            "allowed-tools:\n  - Read\n  - mcp__laconic-check__lint",
            "mcp__laconic-check__lint",
        ),
        ("allowed-tools:\n- Edit", "Edit"),
        ("allowed-tools:\n-\tBash(git:*)", "Bash(git:*)"),
        (
            "  \"Allowed-Tools\":\n  - Read\n  - Edit\n  name: x",
            "Edit",
        ),
        ("allowed-tools:\n-Write", "-Write"),
        ("allowed-tools:\n- Read\n-Bash(git:*)", "-Bash(git:*)"),
        ("allowed-tools:\n-Write # note: x", "-Write"),
        ("allowed-tools:\n---Edit", "---Edit"),
        ("allowed-tools:\n\n# note\n  - Read", "#"),
        ("allowed-tools:\n\tWebFetch", "WebFetch"),
        ("'allowed-tools' : Task", "Task"),
        ("\"allowedTools\": [Read]", "[Read]"),
        ("metadata: {allowed-tools: Read}", "Read}"),
        ("{note: 'part # one', allowedTools: Write}", "Write}"),
        ("{\n  allowed-tools: Write\n}", "Write"),
        ("allowed-tools: Read\nallowedTools: Bash", "Bash"),
    ] {
        for end in ["\n", "\r\n"] {
            let text = format!("---\n{list}\n---\n").replace('\n', end);
            let error = refused("skills/laconic/more.md", &text);
            assert!(error.contains(&format!("pre-approves {tool};")), "{error}");
        }
    }
    for fine in [
        "---\nallowed-tools: Read, Grep Glob,LS\nname: Write\n---\n",
        "---\nallowed-tools:\n  - Read\n  - LS\n---\nWrite\n",
        "---\nallowed-tools:\n- Read\n-note: kept\n---\n",
        "---\nallowed-tools:\n- Read\n-note:\n  example: Write\n---\n",
        "Set allowed-tools with care: Write is refused.\n",
    ] {
        assert!(
            check(&plugin(&[("skills/laconic/more.md", fine)])).is_ok(),
            "{fine}"
        );
    }
}

#[test]
fn text_over_the_directory_total_is_refused() {
    let used: usize = plugin(&[])
        .iter()
        .filter(|(path, _)| *path != ICON)
        .map(|(_, bytes)| bytes.len())
        .sum();
    let left = MAX_TEXT_BYTES - used;
    let (one, two) = ("x".repeat(MAX_BYTES), "x".repeat(left - MAX_BYTES));
    let extra = [
        ("skills/laconic/1.md", &*one),
        ("skills/laconic/2.md", &*two),
    ];
    assert!(check(&plugin(&extra)).is_ok());
    let more = [extra[0], extra[1], ("skills/laconic/3.md", "x")];
    let error = check(&plugin(&more)).unwrap_err();
    assert!(error.contains("besides its icon"), "{error}");
}

#[test]
fn only_regular_files_from_every_source_are_listed() {
    let record = |mode: &str, path: &str| format!("{mode} blob 0a1b\t{path}\0");
    let sources: String = [
        MANIFEST,
        ICON,
        "skills/laconic/SKILL.md",
        "LICENSE",
        "NOTICE",
        "docs/plugin-directory-readme.md",
    ]
    .iter()
    .map(|path| record("100644", path))
    .collect();
    let files = listed(&sources).unwrap();
    assert_eq!(files.len(), SOURCES.len());
    assert_eq!(files["README.md"], "0a1b");
    let with_copies = sources.clone()
        + &record("100644", "skills/laconic/LICENSE")
        + "100644 blob 9876\tskills/extra/LICENSE\0";
    let shipped = listed(&with_copies).unwrap();
    assert_eq!(shipped[LICENCE], "0a1b");
    assert!(!shipped.contains_key("skills/laconic/LICENSE"));
    assert_eq!(shipped["skills/extra/LICENSE"], "9876");
    let no_root = sources.replace(&record("100644", LICENCE), "");
    assert!(
        listed(&no_root)
            .unwrap_err()
            .contains("missing root licence")
    );
    for mode in ["100755", "120000", "160000"] {
        let listing = sources.clone() + &record(mode, "skills/laconic/x.md");
        assert!(listed(&listing).unwrap_err().contains(mode), "{mode}");
    }
    // Other hosts' metadata is left out before its mode is read.
    assert!(listed(&(sources.clone() + &record("120000", "skills/laconic/agents/a"))).is_ok());
    let without_notice = sources.replace(&record("100644", "NOTICE"), "");
    let error = listed(&without_notice).unwrap_err();
    assert!(error.contains("NOTICE is not committed"), "{error}");
    let without_icon = sources.replace(&record("100644", ICON), "");
    let error = listed(&without_icon).unwrap_err();
    assert!(error.contains("icon.png is not committed"), "{error}");
}

#[test]
fn every_reworded_sentence_must_be_there_once() {
    let table = rows(WORDING).unwrap();
    let mut sources = Files::new();
    for (path, sentences) in &table {
        let text: String = sentences
            .iter()
            .map(|(from, _)| format!("{from}\n"))
            .collect();
        sources.insert(path.clone(), text.into_bytes());
    }
    let mut files = sources.clone();
    reword(&mut files, WORDING).unwrap();
    for (path, sentences) in &table {
        let text = std::str::from_utf8(&files[path]).unwrap();
        for (source, directory) in sentences {
            assert!(text.contains(directory), "{path}: {text}");
            for (copies, change) in [(0, ""), (2, &*source.repeat(2))] {
                let was = String::from_utf8(sources[path].clone()).unwrap();
                let mut files = sources.clone();
                files.insert(path.clone(), was.replace(source, change).into_bytes());
                let error = reword(&mut files, WORDING).unwrap_err();
                let count = format!("{path} has {copies} copies");
                assert!(error.contains(&count), "{error}");
            }
        }
    }
}

#[test]
fn a_faulty_wording_table_is_refused() {
    for (table, reason) in [
        (
            r#"{"README.md": [], "README.md": []}"#,
            "wording.json: duplicate path README.md",
        ),
        (
            r#"{"README.md": [], "READ\u004dE.md": []}"#,
            "wording.json: duplicate path README.md",
        ),
        ("{} {}", "wording.json: trailing characters"),
        ("[]", "expected a map of plugin paths to wording changes"),
        (r#"{"gone.md": [["a", "b"]]}"#, "names gone.md, which"),
        (
            r#"{"README.md": [["a"]]}"#,
            "wording.json: invalid length 1",
        ),
        (r#"{"README.md": [["a", "b", "c"]]}"#, "wording.json: "),
        (r#"{"README.md": [["a", 1]]}"#, "wording.json: invalid type"),
        (r#"{"README.md": "a"}"#, "wording.json: invalid type"),
        ("[", "wording.json: "),
    ] {
        let error = reword(&mut plugin(&[]), table).unwrap_err();
        assert!(error.contains(reason), "{table}: {error}");
    }
    // Keep the table sorted by path and consistently formatted.
    let written = serde_json::to_string_pretty(&rows(WORDING).unwrap()).unwrap() + "\n";
    assert_eq!(written, WORDING.replace("\r\n", "\n"));
}

#[test]
fn text_the_policy_check_matches_is_refused() {
    for (text, word) in [
        ("Run `laconic-check lint -`.", "laconic-check"),
        ("Use mcp__Laconic-Check__lint.", "laconic-check"),
        ("Exempt it in `.laconic-check`.", "laconic-check"),
        ("Call laconic_check.", "laconic_check"),
        ("Exempt it in `laconic.toml`.", "laconic.toml"),
        ("Install the full plugin.", "install"),
        ("See INSTALL.md.", "install"),
        ("Nothing is installed.", "install"),
        ("Keep the download link.", "download"),
        (
            "Run `claude plugin marketplace add a/b`.",
            "marketplace add",
        ),
        ("Run `git clone a/b`.", "git clone"),
        ("Edit CLAUDE.md first.", "claude.md"),
        ("Add it to `.mcp.json`.", ".mcp.json"),
        ("A SessionStart hook.", "sessionstart"),
        ("Run `npx skills add a/b`.", "npx"),
        ("List `npm test`.", "npm"),
        ("The plugin has no MCP server.", "mcp"),
        ("The harness runs `pytest -k rounding`.", "pytest"),
        ("Keep `--dry-run` as it is.", "--dry-run"),
        ("Set `$TOKEN` first.", "$TOKEN"),
        ("Pass ${user_config.name} on.", "${user_config.name}"),
        ("Write `&ndash;` for it.", "&ndash;"),
        ("Run `$(date)`.", "$(date)"),
        ("Read `window.top` first.", "window.top"),
        ("Read `document.title` first.", "document.title"),
        (
            "See [x](https://example.com/a b).",
            "](https://example.com/a",
        ),
        (
            "See [x](<https://example.com>).",
            "](<https://example.com>).",
        ),
        ("See [x][y].", "][y]."),
        ("It&#39;s fine.", "&#39;s"),
        ("Look it up on stylemanual.gov.au.", "look it up"),
        ("Look up a rule this page lacks.", "look up a rule"),
        ("Search stylemanual.gov.au.", "search stylemanual"),
        ("Check that PDF.", "check that pdf"),
    ] {
        for path in ["README.md", "skills/laconic/more.md", "NOTICE.txt"] {
            let error = refused(path, text);
            assert!(error.contains(&format!("{path} has {word:?}")), "{error}");
        }
    }
    for word in "npx pnpm yarn pip pip3 pipx uv uvx cargo brew homebrew winget apt docker bun deno \
        curl wget bash sudo chmod claude.md claude.local.md agents.md gemini.md settings.json \
        settings.local.json sessionend subagentstop precompact pretooluse posttooluse \
        userpromptsubmit"
        .split_whitespace()
    {
        let error = refused("README.md", &format!("Uses {word} here."));
        assert!(error.contains(&format!("has {word:?}")), "{error}");
    }
    let fine = "| a | b |\n| --- | :--- |\nIt cost US$1,200 & $45.10; R&D rose. A pipe -- or a uvula. Close the window. Read the document. See [a](#use).\n";
    assert!(check(&plugin(&[("skills/laconic/more.md", fine)])).is_ok());
}

#[test]
fn links_must_stay_in_the_plugin() {
    for link in [
        "[r](../../rules/laconic.md)",
        "[x](missing.md#top)",
        "[o](../../../a)",
    ] {
        assert!(
            refused("skills/laconic/more.md", link).contains("does not ship"),
            "{link}"
        );
    }
    let fine = "[a](#use) [s](SKILL.md)\n```\n[f](gone.md)\n```\n";
    assert!(check(&plugin(&[("skills/laconic/more.md", fine)])).is_ok());
}

#[test]
fn directory_addresses_stay_in_the_listing_licence_or_manifest_links() {
    let allowed = plugin(&[
        ("README.md", "[Help](https://example.com/help)"),
        ("LICENSE", "https://example.org/licence"),
        (
            MANIFEST,
            r#"{"author":{"url":"https://example.org"},"homepage":"https://example.org","repository":"https://github.com/a/b"}"#,
        ),
    ]);
    check(&allowed).expect("listing, licence and typed links");
    for address in [
        "[source](https://example.org/doc)",
        "HTTP://EXAMPLE.ORG",
        "law.unimelb.edu.au",
        "See www.example.com",
        "//example.test/path",
        "See README.md",
        "See CHANGELOG.md",
        "See LICENSE",
        "Use the homepage field.",
        "See author.url.",
        "The repository field.",
        "See the `repository` field.",
        "Read the **repository**\nfield.",
    ] {
        for path in [
            "skills/a/SKILL.md",
            "skills/a/LICENSE",
            NOTICE_TEXT,
            "skills/a/README.md",
        ] {
            let error = refused(path, address);
            assert!(
                error.contains("directory link"),
                "{path} {address}: {error}"
            );
        }
    }
    for data in [
        r#"{"description":"https://example.org"}"#,
        r#"{"author":{"name":"example.org"}}"#,
        r#"{"keywords":["https:\u002f\u002fexample.org"]}"#,
        r#"{"homepage":{"note":"https://example.org"}}"#,
        r#"{"homepage":"https://"}"#,
        r#"{"repository":"https://example.org and more"}"#,
        r#"{"author":{"url":"javascript:alert(1)"}}"#,
    ] {
        assert!(refused(MANIFEST, data).contains("directory link"), "{data}");
    }
    assert!(refused(MANIFEST, "[]").contains("must be an object"));
    assert!(refused("skills/a/data.json", "{").contains("data.json"));
    let escaped = r#"{"source":"example\u002eorg"}"#;
    assert!(refused("skills/a/data.JSON", escaped).contains("directory link"));
}

#[test]
fn repeated_json_keys_cannot_conceal_addresses() {
    for json in [
        r#"{"description":"https://example.org","description":"OK"}"#,
        r#"{"nested":[{"url":"example\u002eorg","\u0075rl":"OK"}]}"#,
    ] {
        for path in [MANIFEST, "skills/a/data.json"] {
            assert!(refused(path, json).contains("duplicate"), "{path} {json}");
        }
        let error = manifest(json.as_bytes(), "1.2.3").expect_err("duplicate source field");
        assert!(error.contains("duplicate"), "{error}");
    }
    let literal =
        r#"{"quote":"a \"key\": value","time":"12:34","path":"a\\b","list":[{"a":1},{"a":2}]}"#;
    check(&plugin(&[("skills/a/data.json", literal)])).expect("distinct keys");
}

#[test]
fn too_many_entries_are_refused() {
    let names: Vec<String> = (0..MAX_ENTRIES)
        .map(|n| format!("skills/laconic/references/{n}.md"))
        .collect();
    let extra: Vec<(&str, &str)> = names.iter().map(|name| (name.as_str(), "x\n")).collect();
    assert!(
        check(&plugin(&extra))
            .unwrap_err()
            .contains("files and folders")
    );
}

#[test]
fn the_version_must_be_plain() {
    assert_eq!(
        package_version(br#"{"name": "x", "version": "0.5.10"}"#),
        Ok("0.5.10".to_owned())
    );
    for version in [
        r#""0.5""#,
        r#""0.5.0.1""#,
        r#""0.5.0-rc.1""#,
        r#""0.5.00""#,
        r#""01.2.3""#,
        r#""v1.2.3""#,
        r#"" 1.2.3""#,
        r#""1..3""#,
        r#""""#,
        "1",
        "null",
    ] {
        let package = format!(r#"{{"version": {version}}}"#);
        assert!(package_version(package.as_bytes()).is_err(), "{version}");
    }
    for package in ["{}", "[]", "not json"] {
        assert!(package_version(package.as_bytes()).is_err(), "{package}");
    }
}

#[test]
fn the_manifest_ships_only_descriptive_keys() {
    assert!(
        manifest(b"[]", "1.2.3")
            .unwrap_err()
            .contains("must be an object")
    );
    let shipped = manifest(
        br#"{"name": "laconic", "author": {"name": "yungSNAT"}}"#,
        "1.2.3",
    )
    .unwrap();
    let shipped: Value = serde_json::from_slice(&shipped).unwrap();
    assert_eq!(shipped["name"], PLUGIN_NAME);
    assert_eq!(shipped["author"]["name"], "yungSNAT");
    assert_eq!(shipped["version"], "1.2.3");
    for key in ["hooks", "mcpServers", "commands", "skills", "version"] {
        let text = format!(r#"{{"name": "laconic", "{key}": "./x"}}"#);
        assert!(
            manifest(text.as_bytes(), "1.2.3")
                .unwrap_err()
                .contains(key),
            "{key}"
        );
    }
}

#[test]
fn other_hosts_metadata_and_loose_files_are_left_out() {
    assert_eq!(shipped_path("skills/laconic/agents/gemini.toml"), None);
    assert_eq!(shipped_path("skills/plugin.json"), None);
    assert_eq!(
        shipped_path("skills/laconic/NOTICE").as_deref(),
        Some("skills/laconic/NOTICE.txt")
    );
    assert_eq!(shipped_path("NOTICE").as_deref(), Some("NOTICE.txt"));
    assert_eq!(
        shipped_path("skills/laconic/SKILL.md").as_deref(),
        Some("skills/laconic/SKILL.md")
    );
    assert_eq!(
        shipped_path("skills/laconic/agents").as_deref(),
        Some("skills/laconic/agents")
    );
    assert_eq!(
        shipped_path("docs/plugin-directory-readme.md").as_deref(),
        Some("README.md")
    );
}
