// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use super::*;
use crate::lint::{lint_all, lint_in};

mod definitions;

thread_local! {
    /// Set, `findings` reads every `](` whose target parses as closing link text, as main did.
    pub(super) static MAIN: Cell<bool> = const { Cell::new(false) };
}

/// Each `broken-anchor` or `broken-link` finding as (line, column, rule, message).
fn found(text: &str, place: Option<(&Workspace, &Path)>) -> Vec<(usize, usize, String, String)> {
    lint_in(text, &[], true, place)
        .0
        .into_iter()
        .filter(|f| f.rule == RuleId::BrokenAnchor || f.rule == RuleId::BrokenLink)
        .map(|f| (f.line, f.column, f.rule.name().to_owned(), f.message))
        .collect()
}

fn names(text: &str, place: Option<(&Workspace, &Path)>) -> Vec<String> {
    found(text, place).into_iter().map(|f| f.2).collect()
}

/// A fresh folder holding `files` (path, contents); folders end in `/`.
fn tree(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("laconic-links-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for (path, body) in files {
        let path = root.join(path);
        if path.to_string_lossy().ends_with('/') {
            std::fs::create_dir_all(&path).unwrap();
        } else {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, body).unwrap();
        }
    }
    root
}

#[test]
fn a_fragment_must_name_a_heading_or_id_in_the_file() {
    let text = "# Getting started\n\n## The `lint` command\n\n<a id=\"pinned\"></a>\n\nSee [start](#getting-started), [lint](#the-lint-command), [pin](#Pinned), [top](#top) and [gone](#usage).\n";
    assert_eq!(
        found(text, None),
        [(
            7,
            98,
            "broken-anchor".to_owned(),
            "'#usage' matches no heading or id in this file".to_owned()
        )]
    );
}

#[test]
fn repeated_headings_take_numbered_anchors() {
    let text =
        "## Notes\n\n## Notes\n\nSee [first](#notes), [second](#notes-1) and [third](#notes-2).\n";
    assert_eq!(names(text, None), ["broken-anchor"]);
    assert!(found(text, None)[0].3.contains("#notes-2"));
}

#[test]
fn setext_headings_custom_ids_and_github_prefixes_are_anchors() {
    let text = "Overview\n========\n\nDetails {#more}\n---\n\nSee [a](#overview), [b](#more), [c](#user-content-overview).\n";
    assert!(found(text, None).is_empty(), "{:?}", found(text, None));
}

#[test]
fn headings_in_code_and_frontmatter_are_not_anchors() {
    let text = "---\ntitle: x\n---\n\n```\n# Hidden\n```\n\nSee [h](#hidden).\n";
    assert_eq!(names(text, None), ["broken-anchor"]);
}

#[test]
fn a_byte_order_mark_hides_neither_a_heading_nor_frontmatter() {
    assert!(anchors("\u{feff}# Title\n").contains("title"));
    assert!(anchors("\u{feff}---\n# Hidden\n---\n").is_empty());
}

#[test]
fn a_reference_link_needs_a_definition() {
    let text = "Read [the guide][guide], [the notes][Missing Notes] and [Setup][].\n\nA [shortcut] and a footnote[^1] pass.\n\n[GUIDE]: docs/guide.md\n[setup]: <docs/set up.md>\n";
    assert_eq!(
        found(text, None),
        [(
            1,
            26,
            "broken-anchor".to_owned(),
            "'[Missing Notes]' has no definition such as '[Missing Notes]: target' in this file"
                .to_owned()
        )]
    );
}

#[test]
fn code_spans_fences_and_escapes_hold_no_links() {
    let text = "Write `[x](#nowhere)` or \\[y\\](#nowhere).\n\n```md\n[z](#nowhere)\n```\n\n    [w](#nowhere)\n";
    assert!(found(text, None).is_empty(), "{:?}", found(text, None));
}

#[test]
fn a_bracket_with_no_opener_starts_no_link() {
    // CommonMark 6.3: link text is enclosed in square brackets, so a `](` with no `[` before
    // it, or only an escaped one, opens no inline link.
    for text in [
        "Then x](#nowhere) y.\n",
        "a) b](#nowhere)\n",
        "\\[a](#nowhere)\n",
        "[a] b](#nowhere)\n",
        "[a] and [b] c](#nowhere)\n",
        "[a]\nb](#nowhere)\n",
    ] {
        assert!(names(text, None).is_empty(), "{text:?}");
    }
    // A guard: the `]` of a nested link leaves the outer `[` open.
    assert_eq!(names("[a] [b [c](#nowhere) d](#nowhere)\n", None).len(), 2);
    // A guard: an image's `[` opens its text.
    assert_eq!(names("Then ![x](#nowhere) y.\n", None), ["broken-anchor"]);
}

#[test]
fn a_malformed_tag_before_a_valid_tag_keeps_the_link_between_them() {
    assert_eq!(
        names("See <a [section](#nowhere) <b>\n", None),
        ["broken-anchor"]
    );
}

#[test]
fn a_bracket_that_lint_reads_apart_from_its_opener_still_closes_a_link() {
    // Lint reads a quotation line by line and cuts a paragraph at a hard break and after a line
    // that opens with a tag, so the `[` of a wrapped link may sit in an earlier piece, and a
    // quotation or tag line straight after a cut paragraph is read before its last piece, and
    // lint reads some lines of a paragraph as other blocks.
    // CommonMark 6.3: autolinks, raw HTML tags and an inner link's title bind more tightly than
    // link brackets, so a `]` inside one closes nothing. 4.8: a blank line or a heading ends a
    // paragraph, and with it the link text.
    let link: &[&str] = &["broken-anchor"];
    let wrong: Vec<_> = [
        ("> See [the installation\n> guide](#nowhere) first.\n", link),
        ("See [the long  \nguide](#nowhere).\n", link),
        ("<kbd>F1</kbd> opens [the\nhelp](#nowhere).\n", link),
        ("[a <b title=\"]\">c</b>](#nowhere)\n", link),
        ("[see <https://x.test/]y>](#nowhere)\n", link),
        ("[![alt](i.png \"a ] b\") text](#nowhere)\n", link),
        ("> See [the\n> very long\n> guide](#nowhere) first.\n", link),
        ("See [the  \nvery long  \nguide](#nowhere).\n", link),
        ("See [the long  \nguide](#nowhere).\n> Quote\n", link),
        (
            "<kbd>F1</kbd> opens [the\nhelp](#nowhere) now.\n<br>\n",
            link,
        ),
        ("> [a <b title=\"]\">c\n> d](#nowhere)\n", link),
        ("See [a  \nb](#nowhere)\n> [q\n", link),
        // Lines lint reads as a fence or raw HTML that CommonMark reads as paragraph text.
        ("See [the\n    ```\n    ```\nguide](#nowhere)\n", link),
        (
            "- a\n\n  > [!NOTE]\n  > <pre>\n > see [the\nguide](#nowhere)\n",
            link,
        ),
        // Code spans lint pairs in one piece alone, and a line CommonMark does not read as blank.
        (
            "> Use the `--long\n> flag` as in [the `cfg` guide](#nowhere)\n",
            link,
        ),
        (
            "<kbd>F1</kbd> runs `--long\nflag` as in [the `cfg` guide](#nowhere)\n",
            link,
        ),
        ("Run `a\\\nb` then [the `cfg` guide](#nowhere)\n", link),
        (
            "See <b title=\"`\">x</b> and [the `cfg` guide](#nowhere).\n",
            link,
        ),
        (
            "See <https://x.test/`> and [the `cfg` guide](#nowhere).\n",
            link,
        ),
        ("See [the\n\u{a0}\nguide](#nowhere)\n", link),
        ("An unmatched `\n> [the `cfg` guide](#nowhere)\n", link),
        ("> An unmatched `\n> > [the `cfg` guide](#nowhere)\n", link),
        ("> See [the\n> > guide](#nowhere)\n", &[]),
        ("See \\<a title=\"`\"> ` [x](#nowhere) `\n", link),
        ("Stray ](then[x](#nowhere))\n", link),
        ("A [stray bracket.\n\nThen x](#nowhere) y.\n", &[]),
        ("# See [notes\n\nThen x](#nowhere) y.\n", &[]),
        ("> See [the\n\n> guide](#nowhere) first.\n", &[]),
    ]
    .into_iter()
    .map(|(text, expected)| (text, names(text, None), expected))
    .filter(|(_, found, expected)| found != expected)
    .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// The findings of `found` as main read them: every `](` whose target parses closes link text.
/// Main's `collect` read inline targets as now, so for inputs with no definition this is main.
fn on_main(text: &str) -> Vec<(usize, usize, String, String)> {
    MAIN.set(true);
    let found = found(text, None);
    MAIN.set(false);
    found
}

/// Inputs of the form `<prefix>[<middle>](#nowhere)<suffix>`: the `[` is unescaped and no line
/// of `middle` is blank and it holds no `]`, so CommonMark's paragraph, if any, holds the `[` before the `](`.
fn generated() -> Vec<String> {
    const TOKENS: &[&str] = &[
        "[",
        "]",
        "(",
        ")",
        " `[` ",
        "x>",
        " ",
        "x",
        "\n",
        "\u{a0}",
        "  \n",
        "\\\n",
        "<b>",
        "<b title=\"`\">",
        "\n\n",
    ];
    let inner = &TOKENS[..TOKENS.len() - 1];
    let join = |tokens: &[&str], seq: &[usize]| seq.iter().map(|&k| tokens[k]).collect::<String>();
    let all = |tokens: &[&str], len: u32| -> Vec<String> {
        let n = tokens.len();
        (0..n.pow(len))
            .map(|mut k| {
                let seq: Vec<usize> = (0..len)
                    .map(|_| {
                        let t = k % n;
                        k /= n;
                        t
                    })
                    .collect();
                join(tokens, &seq)
            })
            .collect()
    };
    let upto = |tokens: &[&str], max: u32| -> Vec<String> {
        (0..=max).flat_map(|len| all(tokens, len)).collect()
    };
    let mut shapes: Vec<(String, String, String)> = upto(inner, 3)
        .into_iter()
        .map(|m| (String::new(), m, String::new()))
        .collect();
    for p in upto(TOKENS, 2) {
        let with = upto(inner, 1)
            .into_iter()
            .map(|m| (p.clone(), m, String::new()));
        shapes.extend(with);
    }
    // Longer shapes from a fixed xorshift sequence, so a failure reproduces.
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    let mut next = |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % n as u64) as usize
    };
    for _ in 0..4000 {
        let mut pick = |tokens: &[&str], max: usize| {
            let len = next(max + 1);
            let seq: Vec<usize> = (0..len).map(|_| next(tokens.len())).collect();
            join(tokens, &seq)
        };
        let shape = (pick(TOKENS, 4), pick(inner, 5), pick(TOKENS, 2));
        shapes.push(shape);
    }
    shapes
        .into_iter()
        .filter(|(prefix, middle, _)| {
            let lines: Vec<&str> = middle.split('\n').collect();
            let whole = lines.get(1..lines.len().saturating_sub(1)).unwrap_or(&[]);
            // A `]` in the middle may close the `[`: the pairing tests above cover those shapes.
            !prefix.contains("](")
                && !middle.contains(']')
                && whole
                    .iter()
                    .all(|l| !l.trim_matches([' ', '\t']).is_empty())
        })
        .map(|(prefix, middle, suffix)| format!("{prefix}[{middle}](#nowhere){suffix}\n"))
        .collect()
}

/// Main here is not a frozen copy of main: it is this branch's `collect` with the opener filter
/// switched off (`on_main`). So the test pins the filter alone; a change in `collect`,
/// `syntax.rs` or lint that both sides share passes it unseen.
#[test]
fn every_link_main_reads_is_still_read() {
    // The generated links use balanced code spans and no quote markers at the start of their
    // lines. The cases below check block quote boundaries and code precedence explicitly.
    let reviews = [
        "> See [the installation\n> guide](#nowhere) first.\n",
        "See [the long  \nguide](#nowhere).\n",
        "<kbd>F1</kbd> opens [the\nhelp](#nowhere).\n",
        "[a <b title=\"]\">c</b>](#nowhere)\n",
        "[see <https://x.test/]y>](#nowhere)\n",
        "[![alt](i.png \"a ] b\") text](#nowhere)\n",
        "> See [the\n> very long\n> guide](#nowhere) first.\n",
        "See [the  \nvery long  \nguide](#nowhere).\n",
        "See [the long  \nguide](#nowhere).\n> Quote\n",
        "<kbd>F1</kbd> opens [the\nhelp](#nowhere) now.\n<br>\n",
        "> [!NOTE]\n>    see [the\n>    very long\n>    guide](#nowhere).\n",
        "> [a <b title=\"]\">c\n> d](#nowhere)\n",
        "See [a  \nb](#nowhere)\n> [q\n",
        "See [the\n    ```\n    ```\nguide](#nowhere)\n",
        "- a\n\n  > [!NOTE]\n  > <pre>\n > see [the\nguide](#nowhere)\n",
        "> Use the `--long\n> flag` as in [the `cfg` guide](#nowhere)\n",
        "<kbd>F1</kbd> runs `--long\nflag` as in [the `cfg` guide](#nowhere)\n",
        "Run `a\\\nb` then [the `cfg` guide](#nowhere)\n",
        "See <b title=\"`\">x</b> and [the `cfg` guide](#nowhere).\n",
        "See <https://x.test/`> and [the `cfg` guide](#nowhere).\n",
        "See [the\n\u{a0}\nguide](#nowhere)\n",
        "See [the\n\u{3000}\nguide](#nowhere)\n",
        "See [the\n\u{c}\nguide](#nowhere)\n",
        "See [the\n    >\nguide](#nowhere)\n",
        "[a `]` b](#nowhere)\n",
        "> See [the\nguide](#nowhere)\n",
        "\\\\[a](#nowhere)\n",
        // Known limitations still shared with main.
        "- See [the\n- guide](#nowhere)\n",
        "<!-- [ -->x](#nowhere)\n",
    ];
    let generated = generated();
    let inputs = reviews
        .iter()
        .copied()
        .chain(generated.iter().map(String::as_str));
    let lost: Vec<_> = inputs
        .map(|text| (text, on_main(text), found(text, None)))
        .filter(|(_, main, now)| main != now)
        .collect();
    assert!(
        lost.is_empty(),
        "{} lost: {:?}",
        lost.len(),
        &lost[..lost.len().min(8)]
    );
    // Main's false positives that this change removes: a `](` with no unescaped `[` before it
    // since the last blank line is text in CommonMark (6.3, 4.8).
    for text in [
        "Then x](#nowhere) y.\n",
        "a) b](#nowhere)\n",
        "\\[a](#nowhere)\n",
        "\\\\\\[a](#nowhere)\n",
        "a \\[b\nc](#nowhere)\n",
        "A [stray bracket.\n\nThen x](#nowhere) y.\n",
        "An ordinary [paragraph\n> ends before this](#nowhere).\n",
        "# See [notes\n\nThen x](#nowhere) y.\n",
        "> See [the\n\n> guide](#nowhere) first.\n",
        "> See [the\n>\n> guide](#nowhere)\n",
        "See [the\n \t\nguide](#nowhere)\n",
        "[a] b](#nowhere)\n",
        "[a]\nb](#nowhere)\n",
        "> See [a](https://example.com)\n> then y](#nowhere)\n",
        "`[`x](#nowhere)\n",
    ] {
        assert!(
            !on_main(text).is_empty() && found(text, None).is_empty(),
            "{text:?}"
        );
    }
}

#[test]
fn a_bracket_inside_a_code_span_closes_no_link_text() {
    // Code spans bind tighter than link brackets (CommonMark 6.3), so the `]` in the span
    // leaves `[a `]` b]` as the text of a reference link to the undefined `c`.
    assert_eq!(names("[a `]` b][c]\n", None), ["broken-anchor"]);
}

#[test]
fn rules_stay_off_without_opt_in() {
    let text = "See [gone](#usage).\n";
    assert!(crate::lint::lint(text).is_empty());
    assert_eq!(
        lint_all(text)
            .iter()
            .map(|f| f.rule.name())
            .collect::<Vec<_>>(),
        ["broken-anchor"]
    );
}

#[test]
fn file_targets_are_checked_only_in_a_workspace() {
    let root = tree(
        "files",
        &[
            ("docs/guide.md", "# Install\n\n## Use it\n"),
            ("docs/img/", ""),
            ("docs/set up.md", "x"),
            ("README.md", ""),
        ],
    );
    let workspace = Workspace::new(&root).unwrap();
    let folder = workspace.folder_of(&root.join("README.md")).unwrap();
    let text = "[a](docs/guide.md) [b](docs/guide.md#use-it) [c](./docs/img/) [d](docs/set%20up.md?raw=1)\n\n[e](docs/missing.md) [f](docs/guide.md#nope) [g](nowhere/x.md)\n\n[h](https://example.com/x.md) [i](/docs/x.md) [j](mailto:a@b.c) [k](../outside.md)\n\n<img src=\"docs/logo.png\" alt=\"\">\n";
    let got = found(text, Some((&workspace, &folder)));
    let messages: Vec<&str> = got.iter().map(|f| f.3.as_str()).collect();
    assert_eq!(
        messages,
        [
            "'docs/missing.md': no file or folder named 'missing.md'",
            "'docs/guide.md#nope': '#nope' matches no heading or id in that file",
            "'nowhere/x.md': no file or folder named 'nowhere'",
            "'docs/logo.png': no file or folder named 'logo.png'",
        ]
    );
    assert!(got.iter().all(|f| f.2 == "broken-link"));
    assert_eq!((got[0].0, got[0].1), (3, 5));
    assert_eq!((got[3].0, got[3].1), (7, 11));
    // Without a workspace, as on standard input, file targets go unchecked.
    assert!(found(text, None).is_empty());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn repeated_paths_check_each_fragment_in_the_current_folder() {
    let root = tree(
        "repeated",
        &[("one/guide.md", "# First"), ("two/guide.md", "# Second")],
    );
    let workspace = Workspace::new(&root).unwrap();
    let text = "[a](guide.md#first) [b](guide.md#second) [c](Guide.md#first)\n";
    for (folder, missing) in [("one", "second"), ("two", "first")] {
        let folder = workspace
            .folder_of(&root.join(folder).join("guide.md"))
            .unwrap();
        let got = found(text, Some((&workspace, &folder)));
        // Resolve guide.md once for both fragments, then check Guide.md separately.
        assert_eq!(workspace.resolutions.replace(0), 2);
        assert_eq!(got.len(), 2);
        assert!(got[0].3.contains(&format!("'#{missing}'")));
        assert!(got[1].3.contains("case-sensitive"));
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_target_in_another_case_is_reported() {
    let root = tree("case", &[("docs/Guide.md", "x"), ("a.md", "")]);
    let workspace = Workspace::new(&root).unwrap();
    let folder = workspace.folder_of(&root.join("a.md")).unwrap();
    assert_eq!(
        found("[g](docs/guide.md)\n", Some((&workspace, &folder)))
            .into_iter()
            .map(|f| f.3)
            .collect::<Vec<_>>(),
        [
            "'docs/guide.md': 'guide.md' is 'Guide.md' on disk; a case-sensitive host will not find it"
        ]
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn nothing_outside_the_workspace_is_read() {
    let root = tree("outside", &[("ws/a.md", ""), ("secret.md", "# Key\n")]);
    let workspace = Workspace::new(&root.join("ws")).unwrap();
    let folder = workspace.folder_of(&root.join("ws/a.md")).unwrap();
    assert!(
        found(
            "[s](../secret.md#key) [t](../absent.md)\n",
            Some((&workspace, &folder))
        )
        .is_empty()
    );
    // A file outside the workspace has no place in it.
    assert_eq!(workspace.folder_of(&root.join("secret.md")), None);
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_out_of_the_workspace_is_not_followed() {
    let root = tree(
        "symlink",
        &[("ws/a.md", ""), ("ws/sub/c.md", ""), ("out/b.md", "# B\n")],
    );
    std::os::unix::fs::symlink(root.join("out"), root.join("ws/link")).unwrap();
    // Even a link that stays inside is not followed: learning where it leads means looking.
    std::os::unix::fs::symlink(root.join("ws/sub"), root.join("ws/inner")).unwrap();
    let workspace = Workspace::new(&root.join("ws")).unwrap();
    let folder = workspace.folder_of(&root.join("ws/a.md")).unwrap();
    assert!(
        found(
            "[b](link/b.md#nope) [c](link/none.md) [d](inner/none.md)\n",
            Some((&workspace, &folder))
        )
        .is_empty()
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn targets_that_are_not_relative_paths_are_skipped() {
    for target in [
        "https://example.com",
        "//cdn.example.com/x",
        "/abs.md",
        "mailto:a@b.c",
        "C:\\x.md",
        "{{ site.url }}/x",
        "%FF.md",
        "",
    ] {
        assert_eq!(split_target(target), None, "{target}");
    }
    assert_eq!(
        split_target("a%20b.md?raw=1#Part%202"),
        Some(("a b.md".to_owned(), Some("Part 2".to_owned())))
    );
    assert_eq!(split_target("#"), Some((String::new(), None)));
}

#[test]
fn slugs_follow_github() {
    assert_eq!(slug("The `lint` command"), "the-lint-command");
    assert_eq!(slug("What's new in 0.6?"), "whats-new-in-06");
    assert_eq!(
        slug("[Docs](x.md) and <b>bold</b> my_var"),
        "docs-and-bold-my_var"
    );
    assert_eq!(slug("Café olé"), "café-olé");
    // GitHub slugs the rendered text: emphasis marks and entity escapes go first.
    assert_eq!(slug("_Emph_ words"), "emph-words");
    assert_eq!(slug("__init__ and snake_case"), "init-and-snake_case");
    assert_eq!(
        slug("A &amp; B &#38; C &#x26; D &unknown; E & F"),
        "a--b--c--d-unknown-e--f"
    );
    // A code span and a backslash keep their text literal: no entity, tag, link or emphasis.
    assert_eq!(slug("The `&nbsp;` entity"), "the-nbsp-entity");
    assert_eq!(slug("A \\&eacute; b"), "a-eacute-b");
    assert_eq!(slug("The `__init__` method"), "the-__init__-method");
    assert_eq!(slug("Tag `<b>` and \\<i>"), "tag-b-and-i");
}

#[test]
fn entities_in_code_spans_and_after_a_backslash_stay_literal() {
    let wrong: Vec<_> = [
        ("The `&nbsp;` entity", "#the-nbsp-entity"),
        ("Use `&copy;`", "#use-copy"),
        ("A \\&eacute; b", "#a-eacute-b"),
    ]
    .into_iter()
    .filter(|(heading, fragment)| {
        let text = format!("## {heading}\n\nSee [e]({fragment}) and [f](#nowhere).\n");
        names(&text, None) != ["broken-anchor"]
    })
    .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn heading_anchors_match_github_for_emphasis_entities_and_attributes() {
    let text = "## Title {#custom}\n\n## _Emph_ words\n\n## A &amp; B\n\nSee [a](#custom), [b](#title-custom), [c](#emph-words), [d](#a--b) and [e](#title).\n";
    assert_eq!(names(text, None), ["broken-anchor"]);
    assert!(found(text, None)[0].3.contains("'#title'"));
}

#[test]
fn links_in_html_comments_are_not_read() {
    let text = "<!-- [a](#gone-one) -->\n\nText <!-- [b](#gone-two) --> and [c](#gone-three).\n\n<!--\n[d](#gone-four) [e][nowhere]\n\n[f](#gone-five)\n-->\n\n`<!--` opens nothing in code: [g](#gone-six).\n";
    let hits = found(text, None);
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!(hits[0].3.contains("#gone-three"), "{hits:?}");
    assert!(hits[1].3.contains("#gone-six"), "{hits:?}");
    // A comment left open hides the rest of the text.
    assert!(found("<!-- [h](#gone)\n", None).is_empty());
}

#[test]
fn links_after_whatwg_bang_comment_closers_are_read() {
    let text = concat!(
        "<!-- [a](#gone-one) --!>\r\n\r\n",
        "Text <!-- [b](#gone-two) --!> and [c](#gone-three).\r\n\r\n",
        "<!--\r\n[d](#gone-four)\r\n--!>\r\n[e](#gone-five)\r\n\r\n",
        "Text <!----!>[f](#gone-six)\r\n\r\n",
        "Text <!-- <!-- inner --!> [g](#gone-seven)\r\n",
    );
    let hits = found(text, None);
    let targets: Vec<&str> = hits.iter().map(|h| h.3.as_str()).collect();
    assert_eq!(targets.len(), 4);
    assert!(targets[0].contains("#gone-three"));
    assert!(targets[1].contains("#gone-five"));
    assert!(targets[2].contains("#gone-six"));
    assert!(targets[3].contains("#gone-seven"));
    // `<!--!>` and `<!---!>` do not close a comment; a later `--!>` or `-->` does.
    assert!(found("Text <!--!> [h](#gone)\n", None).is_empty());
    assert!(found("Text <!---!> [h](#gone)\n", None).is_empty());
    assert_eq!(
        found("Text <!---!> [h](#gone) --!> [i](#gone-two)\n", None).len(),
        1
    );
    assert_eq!(
        found("<!---!> [h](#gone) --!>\n[i](#gone-two)\n", None).len(),
        1
    );
    assert!(found("<!-- unclosed --!\n[j](#gone)\n", None).is_empty());
}

#[cfg(unix)]
#[test]
fn a_fifo_is_never_opened() {
    let root = tree("fifo", &[("ws/a.md", "")]);
    let ws = root.join("ws");
    let made = std::process::Command::new("mkfifo")
        .arg(ws.join("pipe.md"))
        .status()
        .unwrap();
    assert!(made.success());
    // Opening a FIFO waits for a writer, so the check runs on its own thread with a deadline.
    let (sent, received) = std::sync::mpsc::channel();
    let probe = ws.clone();
    std::thread::spawn(move || {
        let workspace = Workspace::new(&probe).unwrap();
        let folder = workspace.folder_of(&probe.join("a.md")).unwrap();
        let _ = sent.send(names("[f](pipe.md#x)\n", Some((&workspace, &folder))));
    });
    let result = received.recv_timeout(std::time::Duration::from_secs(10));
    assert_eq!(
        result.expect("reading a FIFO hung the run"),
        Vec::<String>::new()
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(windows)]
#[test]
fn a_junction_out_of_the_workspace_is_not_followed() {
    let root = tree(
        "junction",
        &[("ws/a.md", ""), ("ws/sub/c.md", ""), ("out/b.md", "# B\n")],
    );
    // Even a junction that stays inside is not followed: learning where it leads means looking.
    for (name, to) in [
        ("link", root.join("out")),
        ("inner", root.join("ws").join("sub")),
    ] {
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(root.join("ws").join(name))
            .arg(to)
            .status()
            .unwrap();
        assert!(made.success());
    }
    let workspace = Workspace::new(&root.join("ws")).unwrap();
    let folder = workspace.folder_of(&root.join("ws/a.md")).unwrap();
    assert!(
        found(
            "[b](link/b.md#nope) [c](link/none.md) [d](inner/none.md)\n",
            Some((&workspace, &folder))
        )
        .is_empty()
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn unc_and_drive_letter_targets_are_refused_without_a_read() {
    let root = tree("unc", &[("ws/a.md", "")]);
    let workspace = Workspace::new(&root.join("ws")).unwrap();
    let folder = workspace.folder_of(&root.join("ws/a.md")).unwrap();
    let text = r"[a](\\server\share\x.md) [b](%5C%5Cserver%5Cshare%5Cx.md) [c](C:/x.md) [d](C%3A/x.md) [e](//server/share/x.md)";
    assert!(found(text, Some((&workspace, &folder))).is_empty());
    assert_eq!(workspace.reads.get(), 0);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn reading_stops_at_the_budget() {
    let root = tree("budget", &[("a.md", ""), ("b.md", "# B\n")]);
    let workspace = Workspace::new(&root).unwrap();
    workspace.reads.set(MAX_READS);
    let folder = workspace.folder_of(&root.join("a.md")).unwrap();
    assert!(found("[x](missing.md)\n", Some((&workspace, &folder))).is_empty());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn named_entities_in_headings_decode_or_leave_the_file_unchecked() {
    // GitHub slugs the rendered heading, so a named entity becomes its character.
    let text =
        "## Caf&eacute; &mdash; menu\n\nSee [a](#café--menu) and [b](#cafeacute-mdash-menu).\n";
    let reported = found(text, None);
    assert_eq!(
        reported.len(),
        1,
        "only the entity spelling is reported: {reported:?}"
    );
    // An entity this rule cannot decode leaves the heading's anchor unknown: nothing is reported.
    let text = "## The &bigstar; list\n\nSee [a](#the--list) and [b](#elsewhere).\n";
    assert!(found(text, None).is_empty());
}

#[test]
fn unclosed_links_and_definitions_are_read_in_linear_time() {
    // Each `](` once scanned to the paragraph's end for its `)`, so a paragraph of unclosed links
    // took time in the square of its length. 16 times every hostile paragraph must take about
    // 16 times as long, under the 64 allowed and far under the 256 a square gives; the fastest
    // of 5 runs keeps a busy machine from deciding the ratio. Only the link rules' own reading is timed: the rest of
    // lint has costs of its own on such a paragraph. Each shape (a heading prefix and a repeated
    // unit) is timed alone, so a fast shape cannot hide a slow one.
    let shapes = [
        ("", "a](b c "),
        ("", "](a"),
        ("", "](a("),
        ("", "[a\n"),
        ("", "x][a] "),
        ("", "[a]: <b\n"),
        ("", "[a]: b \"c\n"),
        ("", "[a]: b\n'c\n"),
        ("", "](<a "),
        ("", "`a` <!-- c --> [b](#x) "),
        ("", "<!-- c -->\n[b](#x)\n"),
        ("", "\\"),
        ("# ", "_"),
        ("# ", "&"),
    ];
    // As lint reads a paragraph: its lines joined by a space, which belongs to the line before.
    let read = |text: &str| {
        let mut line = 1;
        let lines: Vec<usize> = text
            .chars()
            .map(|c| {
                let at = line;
                line += usize::from(c == '\n');
                at
            })
            .collect();
        let chars: Vec<char> = text
            .chars()
            .map(|c| if c == '\n' { ' ' } else { c })
            .collect();
        let mut links = Links::default();
        links.collect(&chars, true, |k| {
            (lines.get(k).copied().unwrap_or(line), k + 1)
        });
        links.findings(text, None, &comment_spans(text, &[]))
    };
    let fastest = |text: &str| {
        (0..5)
            .map(|_| {
                let start = std::time::Instant::now();
                read(text);
                start.elapsed()
            })
            .min()
            .unwrap()
    };
    let slow: Vec<String> = shapes
        .iter()
        .filter_map(|&(head, unit)| {
            let text = |chars: usize| format!("{head}{}", unit.repeat(chars / unit.len()));
            let (small, large) = (fastest(&text(16_000)), fastest(&text(256_000)));
            (large >= small * 64).then(|| {
                format!(
                    "{unit:?}: 16 times the input took {:.1} times as long ({small:?} to {large:?})",
                    large.as_secs_f64() / small.as_secs_f64()
                )
            })
        })
        .collect();
    assert!(slow.is_empty(), "{slow:#?}");
}

#[test]
fn a_ladder_of_backtick_runs_is_read_in_linear_time() {
    // Runs of 1, 2, 3 ... backticks, none closed: each once searched the rest of the text for
    // a run of its length, so 64 times the input took about 512 times as long. Linear time
    // gives about 64, under the 256 allowed.
    let ladder = |chars: usize| {
        let mut text = String::new();
        let mut run = 1;
        while text.len() < chars {
            text.push_str(&"`".repeat(run));
            text.push('a');
            run += 1;
        }
        text.chars().collect::<Vec<_>>()
    };
    let fastest = |chars: &[char]| {
        (0..3)
            .map(|_| {
                let start = std::time::Instant::now();
                code_spans(chars);
                start.elapsed()
            })
            .min()
            .unwrap()
    };
    let (small, large) = (fastest(&ladder(16_000)), fastest(&ladder(1_024_000)));
    assert!(
        large < small * 256,
        "64 times the input took {:.1} times as long ({small:?} to {large:?})",
        large.as_secs_f64() / small.as_secs_f64()
    );
    // Spans still pair runs of equal length, past longer and shorter runs between them.
    let spans = |text: &str| code_spans(&text.chars().collect::<Vec<_>>());
    assert_eq!(spans("`a`` b ``` c` d"), [(0, 13)]);
    assert_eq!(spans("``a` b`` `c`"), [(0, 8), (9, 12)]);
    assert_eq!(spans("\\``a` b`"), [(2, 5)]);
    assert!(spans("\\`a`").is_empty());
    assert_eq!(spans("`a ``b`` c"), [(3, 8)]);
}

#[test]
fn an_inline_link_ends_at_its_title_and_closing_parenthesis() {
    // Each of these links names a heading the file lacks, so each that is read as a link is
    // reported once.
    for link in [
        "[a](#x)",
        "[a](#x \"t (1)\")",
        "[a](#x 't')",
        "[a](#x (t))",
        "[a](<#x> \"t\")",
        "[a](#x\n  \"t\")",
    ] {
        assert_eq!(names(&format!("{link}\n"), None).len(), 1, "{link:?}");
    }
    // Text after the destination that is no title makes no link, nor does a line break in an
    // angle-bracket destination, inline or in a definition.
    for text in [
        "[a](#x junk)",
        "[a](#x \"t\" junk)",
        "[a](<#x>\"t\")",
        "[a](<#x>(t))",
        "[a](<#x\ny>)",
        "[a]: <#b\nc>",
    ] {
        assert!(names(&format!("{text}\n"), None).is_empty(), "{text:?}");
    }
    // A destination may start on the next line: the definition's label is defined, and the
    // link rules now see the line break itself.
    assert!(names("[t][a]\n\n[a]:\nx.md\n", None).is_empty());
    let target = |text: &str| inline_target(&text.chars().collect::<Vec<_>>(), 0);
    assert_eq!(target("\n#x)").map(|t| t.0), Some("#x".to_owned()));
}

#[test]
fn a_large_folder_is_searched_once_per_target() {
    // Each target once scanned the whole listing of its folder, so missing links into a large
    // folder took time in the product of the two. Quadrupling both must take about 4 times as
    // long, not 16.
    let time = |n: usize| {
        let files: Vec<(String, &str)> = (0..n).map(|k| (format!("f{k}.md"), "")).collect();
        let mut listed: Vec<(&str, &str)> = files.iter().map(|(f, b)| (f.as_str(), *b)).collect();
        listed.push(("README.md", ""));
        let root = tree(&format!("large-{n}"), &listed);
        let workspace = Workspace::new(&root).unwrap();
        let folder = workspace.folder_of(&root.join("README.md")).unwrap();
        let text = "[a](Gone) ".repeat(n);
        let chars: Vec<char> = text.chars().collect();
        let mut links = Links::default();
        links.collect(&chars, true, |k| (1, k + 1));
        // The first run lists the folder; the fastest of 5 more times the lookups alone.
        let comments = comment_spans(&text, &[]);
        links.findings(&text, Some((&workspace, &folder)), &comments);
        let fastest = (0..5)
            .map(|_| {
                let start = std::time::Instant::now();
                links.findings(&text, Some((&workspace, &folder)), &comments);
                start.elapsed()
            })
            .min()
            .unwrap();
        let _ = std::fs::remove_dir_all(&root);
        fastest
    };
    let (small, large) = (time(1_000), time(4_000));
    assert!(
        large < small * 12,
        "4 times the links took {:.1} times as long ({small:?} to {large:?})",
        large.as_secs_f64() / small.as_secs_f64()
    );
}

#[test]
fn a_bracket_in_a_bare_destination_is_part_of_it() {
    // As in CommonMark, so a missing target there is still reported.
    for text in ["[a](#x]y)", "[a](#x[1])", "[a](#notes[1]x)"] {
        assert_eq!(names(&format!("{text}\n"), None).len(), 1, "{text:?}");
    }
}

#[test]
fn html_blocks_end_and_open_where_commonmark_says() {
    for (text, expected) in [
        // 4.6: a type 6 or 7 block runs to a blank line, so a list item in it defines nothing.
        ("<div>\n- [a]: x.md\n\n[x][a]\n", &["broken-anchor"][..]),
        ("<b>\n- [a]: x.md\n\n[x][a]\n", &["broken-anchor"]),
        // Guards: such a block ends with the list item or alert it opened in.
        ("- <div>\n- [a]: x.md\n\n[x][a]\n", &[]),
        ("> [!NOTE]\n> <div>\n- [a]: x.md\n\n[x][a]\n", &[]),
        // 5.2: a block may open on a list item's marker line, and ends inside that item.
        ("- <pre>\n  [x](#nowhere)\n  </pre>\n", &[]),
        ("- <pre>\n  x\n  </pre>\n  [a]: x.md\n\n[x][a]\n", &[]),
        // A block that interrupts a paragraph left of an item ends the item, so the line after
        // it is indented code.
        ("- a\n  text\n<pre></pre>\n     [x](#nowhere)\n", &[]),
        // 5.1: an alert's content starts after `> `, so 4 columns of code count from there, and
        // a line outside the alert that ends a block in it may be indented code.
        ("> [!NOTE]\n>    <pre>\n> [x](#nowhere)\n> </pre>\n", &[]),
        ("> [!NOTE]\n>    Text [x](#nowhere).\n", &["broken-anchor"]),
        ("> [!NOTE]\n> <!-- open\n> more\n    [x](#nowhere)\n", &[]),
        // 4.6: only the tag that opens a `<script>` block renders; its body is text.
        ("<script>var a = ' href=\"#nowhere\"';\n</script>\n", &[]),
        ("<script>var a = ' href=\"#nowhere\"';</script>\n", &[]),
        // Guards: the opening tag's own attributes still count.
        ("<script src=\"#nowhere\">\n</script>\n", &["broken-anchor"]),
        ("<script src=\"#nowhere\"></script>\n", &["broken-anchor"]),
    ] {
        assert_eq!(names(text, None), expected, "{text:?}");
    }
}

/// Every input whose findings differ from those expected, so a red run shows each one.
fn wrong_rows<'a>(cases: &[(&'a str, &[&str])]) -> Vec<(&'a str, Vec<String>)> {
    cases
        .iter()
        .map(|&(text, expected)| (text, names(text, None), expected))
        .filter(|(_, found, expected)| found != expected)
        .map(|(text, found, _)| (text, found))
        .collect()
}

#[test]
fn a_type_7_block_opens_only_on_one_tag_at_a_block_start() {
    // 4.6: an autolink is no tag, and a block of type 7 cannot interrupt a paragraph, a hard
    // break, a table row or a quotation's lazy line. A list item's marker line starts a block.
    let wrong = wrong_rows(&[
        ("<https://example.com>\n- [a]: x.md\n\n[x][a]\n", &[]),
        ("<me@example.com>\n- [a]: x.md\n\n[x][a]\n", &[]),
        (
            "- item\n\n  <https://example.com>\n[a]: x.md\n\n[x][a]\n",
            &["broken-anchor"],
        ),
        ("text  \n<b>\n- [a]: x.md\n\n[x][a]\n", &[]),
        ("<span>text</span>\n<b>\n- [a]: x.md\n\n[x][a]\n", &[]),
        ("| a |\n<b>\n- [a]: x.md\n\n[x][a]\n", &[]),
        ("> quote\n<b>\n- [a]: x.md\n\n[x][a]\n", &[]),
        ("> [!NOTE]\n> <b>\n> - [a]: x.md\n\n[x][a]\n", &[]),
        ("text\n- <b>\n  - [a]: x.md\n\n[x][a]\n", &["broken-anchor"]),
    ]);
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn a_marker_line_opens_a_block_only_up_to_4_spaces_after_its_marker() {
    // 5.2: 5 spaces after a marker leave the item's content 1 column after it, so the tag is
    // indented code; a tab after the marker's space puts the content at column 4.
    let wrong = wrong_rows(&[
        ("-     <div>\n  - [a]: x.md\n\n[x][a]\n", &[]),
        ("-     <pre>\n  [x](#nowhere)\n", &["broken-anchor"]),
        ("- \t<pre>\n  [x](#nowhere)\n", &["broken-anchor"]),
        ("-    <pre>\n  [x](#nowhere)\n", &["broken-anchor"]),
    ]);
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn a_marker_that_cannot_interrupt_a_paragraph_opens_no_block() {
    // 5.2: after paragraph text, only a bullet or an item numbered 1 opens a list.
    let wrong = wrong_rows(&[
        ("text\n2. <pre>\n   [x](#nowhere)\n", &["broken-anchor"]),
        ("text\n1. <pre>\n   [x](#nowhere)\n", &[]),
    ]);
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn an_alert_counts_code_from_after_its_quote_marker() {
    // 5.1: an alert line 3 spaces after its `>` is prose in a list item too. A guard: a link
    // wrapped across 2 such lines. 4.6: an HTML block in an alert in a list item runs on
    // whatever follows the `>` of its later lines, and ends with the alert or the item; it
    // opens only up to 3 columns after the `>` and its space. A `<div>` block's lines hold no
    // Markdown links, so its row tests that a list item in it defines nothing.
    let wrong = wrong_rows(&[
        (
            "- a\n\n  > [!NOTE]\n  > <pre>\n  >[x](#nowhere)\n  > </pre>\n",
            &[],
        ),
        (
            "- a\n\n   > [!NOTE]\n   > <pre>\n  > [x](#nowhere)\n  > </pre>\n",
            &[],
        ),
        (
            "- a\n\n  > [!NOTE]\n  > <div>\n  >- [a]: x.md\n\n[x][a]\n",
            &["broken-anchor"],
        ),
        (
            "- a\n\n  > [!NOTE]\n  > <pre>\n\n  [x](#nowhere)\n",
            &["broken-anchor"],
        ),
        (
            "- a\n\n  > [!NOTE]\n  > <pre>\n[x](#nowhere)\n",
            &["broken-anchor"],
        ),
        (
            "- a\n\n  > [!NOTE]\n  >     <pre>\n  > [x](#nowhere)\n",
            &["broken-anchor"],
        ),
        (
            "- a\n\n  > [!NOTE]\n  >    Text [x](#nowhere).\n",
            &["broken-anchor"],
        ),
        (
            "> [!NOTE]\n>    see [the\n>    guide](#nowhere).\n",
            &["broken-anchor"],
        ),
    ]);
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn a_block_inside_a_type_6_block_ends_with_the_outer_one() {
    // 4.6: a start condition inside an open block changes nothing, so the `<div>` block runs to
    // the blank line and `[a]: x.md` defines nothing.
    let wrong = wrong_rows(&[("<div>\n- <pre>\n[a]: x.md\n\n[x][a]\n", &["broken-anchor"])]);
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn targets_from_a_subfolder_resolve_up_and_down_and_odd_ones_go_unchecked() {
    let root = tree(
        "subfolder",
        &[
            ("README.md", "# Top\n"),
            ("docs/a.md", ""),
            ("docs/logo.png", "x"),
        ],
    );
    let workspace = Workspace::new(&root).unwrap();
    let folder = workspace.folder_of(&root.join("docs/a.md")).unwrap();
    let text = "[a](../README.md#top) [b](../README.md#nope) [c](logo.png#frag) [d](../gone.md)\n";
    let messages: Vec<String> = found(text, Some((&workspace, &folder)))
        .into_iter()
        .map(|f| f.3)
        .collect();
    assert_eq!(
        messages,
        [
            "'../README.md#nope': '#nope' matches no heading or id in that file",
            "'../gone.md': no file or folder named 'gone.md'",
        ]
    );
    // A folder outside the workspace is not resolved at all.
    let outside = std::env::temp_dir();
    assert_eq!(workspace.resolve(&outside, "a.md"), Resolved::Unchecked);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_href_in_prose_is_a_target_and_one_inside_a_longer_name_is_not() {
    let root = tree("prose-href", &[("a.md", "")]);
    let workspace = Workspace::new(&root).unwrap();
    let folder = workspace.folder_of(&root.join("a.md")).unwrap();
    let messages = |text: &str| -> Vec<String> {
        found(text, Some((&workspace, &folder)))
            .into_iter()
            .map(|f| f.3)
            .collect()
    };
    assert_eq!(
        messages("Set href=\"gone.md\" in the tag.\n"),
        ["'gone.md': no such file or folder"]
    );
    assert!(messages("<a data-href=\"gone.md\">x</a>\n").is_empty());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_footnote_reference_needs_no_definition_and_an_unquoted_id_is_no_anchor() {
    assert!(found("A note[x][^1] here.\n", None).is_empty());
    let text = "<a id=pinned></a>\n\nSee [pin](#pinned).\n";
    assert_eq!(names(text, None), ["broken-anchor"]);
}

#[test]
fn headings_with_markup_entities_are_decoded_and_checked() {
    let text = "## a &lt;b&gt; &quot;c&quot; &apos;d&apos;\n\nSee [a](#nope).\n";
    assert_eq!(names(text, None), ["broken-anchor"]);
}
