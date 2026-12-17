//! Where a reference definition may start, checked against CommonMark.

use super::*;

#[test]
fn a_definition_cannot_interrupt_a_paragraph() {
    let root = tree("interrupt", &[("README.md", ""), ("x.md", "")]);
    let workspace = Workspace::new(&root).unwrap();
    let folder = workspace.folder_of(&root.join("README.md")).unwrap();
    let place = Some((&workspace, folder.as_path()));
    // A line shaped like a definition inside a paragraph is prose, and defines nothing.
    assert!(names("Intro line.\n[Note]: read.md\n", place).is_empty());
    assert_eq!(
        names("Intro line.\n[Note]: x.md\n\nSee [a][note].\n", place),
        ["broken-anchor"]
    );
    // Definitions may follow one another, with a title or target on the next line.
    let text = "[a]: x.md\n  \"Title\"\n[b]:\nx.md\n[c]: gone.md\n\n[1][a] [2][b]\n";
    assert_eq!(names(text, place), ["broken-link"]);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_definition_opens_only_after_a_block_that_has_ended() {
    let root = tree("block-end", &[("README.md", "")]);
    let workspace = Workspace::new(&root).unwrap();
    let folder = workspace.folder_of(&root.join("README.md")).unwrap();
    let place = Some((&workspace, folder.as_path()));
    // The line continues a paragraph, a table, a quotation, an HTML block of type 6 or 7, or
    // one of types 1 to 5 that a blank line does not end.
    for before in [
        "<b>Note</b> text",
        "| a | b |",
        "| a |\n| - |",
        "> Quoted",
        "Hard break\\",
        "Hard break  ",
        "<div>",
        "<b>",
        "<!-- open",
        "<!-- open\n",
        "<script>\n\n",
        "#hashtag",
    ] {
        let text = format!("{before}\n[Note]: read.md\n");
        assert!(names(&text, place).is_empty(), "{before:?}");
    }
    // A heading, thematic break, setext underline, fence, indented code or closed HTML block
    // of types 1 to 5 has ended, so the next line may define.
    for before in [
        "# Heading",
        "***",
        "Title\n===",
        "```\ncode\n```",
        "    code",
        "<!-- note -->",
        "<script>x</script>",
        "<?php x ?>",
        "<!DOCTYPE html>",
        "<![CDATA[x]]>",
        "<script>\nx = 1;\n</script>",
        "<pre>\n</PRE>",
        "<!--\nLinks\n-->",
    ] {
        let text = format!("{before}\n[a]: gone.md\n");
        assert_eq!(names(&text, place), ["broken-link"], "{before:?}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn definitions_after_blocks_read_as_commonmark_does() {
    let root = tree("probes", &[("README.md", ""), ("x.md", "# X\n")]);
    let workspace = Workspace::new(&root).unwrap();
    let folder = workspace.folder_of(&root.join("README.md")).unwrap();
    let place = Some((&workspace, folder.as_path()));
    // Each input's result as a CommonMark renderer reads its definitions.
    for (text, expected) in [
        ("<b>Note</b> text\n[Note]: read.md\n", &[][..]),
        ("| a | b |\n[Note]: read.md\n", &[]),
        (
            "<div>\nx\n</div>\n\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
        ("<!-- note -->\n[a]: gone.md\n\n[x][a]\n", &["broken-link"]),
        (
            "---\ntitle: x\n---\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
        ("- item\n[Note]: read.md\n", &[]),
        ("```\ncode\n```\n[a]: gone.md\n\n[x][a]\n", &["broken-link"]),
        (
            "Para\n<!-- c -->\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
        ("Para\n<div>\n[Note]: read.md\n", &[]),
        (
            "<PRE>x</script>\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
        ("    <!-- x -->\n[a]: gone.md\n\n[x][a]\n", &["broken-link"]),
        ("# Heading\n[a]: gone.md\n\n[x][a]\n", &["broken-link"]),
        ("Title\n===\n[a]: gone.md\n\n[x][a]\n", &["broken-link"]),
        ("> Quoted\n[Note]: read.md\n", &[]),
        ("<div>\n</div>\n[Note]: read.md\n", &[]),
        (
            "[a]: x.md\n[b]: gone.md\n\n[1][a] [2][b]\n",
            &["broken-link"],
        ),
        (
            "[a]: x.md\n(Title)\n[b]: gone.md\n\n[2][b]\n",
            &["broken-link"],
        ),
        (
            "[a]: x.md\nProse here.\n[b]: gone.md\n\n[2][b]\n",
            &["broken-anchor"],
        ),
        ("Intro line.\n[Note]: read.md\n", &[]),
        ("[t][a]\n\n[a]:\nmissing.md\n", &["broken-link"]),
        ("[a](<#x\ny>)\n", &[]),
        ("## The `&nbsp;` entity\n\n[e](#the-nbsp-entity)\n", &[]),
        ("[x](notes[1].md)\n", &["broken-link"]),
        ("   [a]: gone.md\n\n[1][a]\n", &["broken-link"]),
        // An HTML block left open in an alert or a list item ends with it.
        (
            "> [!NOTE]\n> <pre>\n\nPara.\n\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
        (
            "- item\n\n  <pre>\n  x\n\nPara.\n\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
        (
            "- item\n\n<script>\nx\n</script>\n[a]: gone.md\n",
            &["broken-link"],
        ),
        // A block that opens and closes on one line ends there, in a container too.
        (
            "> [!NOTE]\n> <!-- c -->\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
        (
            "- item\n\n  <!-- c -->\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
    ] {
        assert_eq!(names(text, place), expected, "{text:?}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn titles_targets_and_list_items_read_as_commonmark_does() {
    let root = tree("titles", &[("README.md", ""), ("x.md", "# X\n")]);
    let workspace = Workspace::new(&root).unwrap();
    let folder = workspace.folder_of(&root.join("README.md")).unwrap();
    let place = Some((&workspace, folder.as_path()));
    for (text, expected) in [
        // A title closes on its own line with nothing after it, or it is paragraph text, which
        // the next line continues.
        (
            "[a]: x.md\n\"Title\" junk\n[b]: gone.md\n\n[2][b]\n",
            &["broken-anchor"][..],
        ),
        (
            "[a]: x.md\n\"Open title\n[b]: gone.md\n\n[2][b]\n",
            &["broken-anchor"],
        ),
        // A guard: this case passes before the fix too.
        (
            "[a]: x.md\n'Title' \n[b]: gone.md\n\n[2][b]\n",
            &["broken-link"],
        ),
        // A bare label takes an angle-bracket target from the next line.
        ("[a]:\n<gone.md>\n\n[x][a]\n", &["broken-link"]),
        ("[a]:\n<x.md>\n\n[x][a]\n", &[]),
        // A line of `=` with no paragraph above is text, and an indented line after a hard
        // break or a table row continues it: neither ends a block.
        ("===\n[a]: gone.md\n\n[x][a]\n", &["broken-anchor"]),
        (
            "Hard break\\\n    more\n[a]: gone.md\n\n[x][a]\n",
            &["broken-anchor"],
        ),
        (
            "| a |\n    more\n[a]: gone.md\n\n[x][a]\n",
            &["broken-anchor"],
        ),
        // A guard: this case passes before the fix too.
        (
            "# Heading\n    code\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
        // A list item opens a block, and may hold a definition.
        ("- [a]: gone.md\n\n[x][a]\n", &["broken-link"]),
        ("Para\n1. [a]: x.md\n\n[x][a]\n", &[]),
    ] {
        assert_eq!(names(text, place), expected, "{text:?}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn html_blocks_of_types_1_to_5_read_as_commonmark_does() {
    let root = tree("html-blocks", &[("README.md", "")]);
    let workspace = Workspace::new(&root).unwrap();
    let folder = workspace.folder_of(&root.join("README.md")).unwrap();
    let place = Some((&workspace, folder.as_path()));
    for (text, expected) in [
        // `<!-->` and `<!--->` are whole comments, so the definition after one is read.
        ("<!-->\n[a]: gone.md\n\n[x][a]\n", &["broken-link"][..]),
        ("<!--->\n[a]: gone.md\n\n[x][a]\n", &["broken-link"]),
        // WHATWG `--!>` closes block comments too, whereas `<!--!>` and `<!---!>` stay open.
        ("<!-- note --!>\n[a]: gone.md\n\n[x][a]\n", &["broken-link"]),
        (
            "<!-- note --!>\r\n[a]: gone.md\r\n\r\n[x][a]\r\n",
            &["broken-link"],
        ),
        ("<!----!>\n[a]: gone.md\n\n[x][a]\n", &["broken-link"]),
        (
            "<!--\nnote\n--!>\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
        ("<!--!>\n[a]: gone.md\n\n[x][a]\n", &[]),
        ("<!---!>\n[a]: gone.md\n\n[x][a]\n", &[]),
        (
            "> [!NOTE]\n> <!-- c --!>\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
        (
            "- item\n\n  <!-- c --!>\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
        // `<?>` holds `?>`, so the block is that line alone.
        ("<?>\n\n[x](#nowhere)\n", &["broken-anchor"]),
        // A fence line inside the block opens no fence, so the links after the block are read.
        ("<pre>\n```\n</pre>\n\n[x](#nowhere)\n", &["broken-anchor"]),
        // A block never closed is raw HTML to the end: it holds no links or definitions.
        ("<pre>\n[a]: x.md\n[x][b] [y](#nowhere)\n", &[]),
        ("<script>\n<a href=\"gone.md\">\n", &[]),
        // Indented 4 columns, the tag continues the paragraph and opens no block.
        ("text\n    <pre>\n\n[x](#nowhere)\n", &["broken-anchor"]),
        // A block that opens and closes in a list item or an alert ends there, so a
        // definition may follow it.
        (
            "- item\n\n  <pre>\n  x\n  </pre>\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
        (
            "> [!NOTE]\n> <pre>\n> x\n> </pre>\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
        // One left open there ends with its container, fence lines and all.
        (
            "- item\n\n  <pre>\n  ```\n\nPara.\n\n[x](#nowhere)\n",
            &["broken-anchor"],
        ),
        // The line that ends it opens a new block, which is not lazy continuation, so its
        // links are read and a definition may open it.
        (
            "- item\n\n  <pre>\n  x\nPara [x](#nowhere).\n",
            &["broken-anchor"],
        ),
        (
            "- item\n\n  <pre>\n  x\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
        (
            "> [!NOTE]\n> <pre>\n> x\n[a]: gone.md\n\n[x][a]\n",
            &["broken-link"],
        ),
    ] {
        assert_eq!(names(text, place), expected, "{text:?}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_list_marker_indented_4_spaces_is_code_and_defines_nothing() {
    assert_eq!(
        names("    - [a]: x.md\n\n[x][a]\n", None),
        ["broken-anchor"]
    );
}

#[test]
fn after_a_paragraph_only_a_bullet_or_an_item_numbered_1_may_define() {
    // CommonMark 5.2, exception b: an ordered item numbered other than 1 cannot interrupt a
    // paragraph. A sibling item of a list already open is no interruption (a guard: it passes
    // before the fix too).
    assert_eq!(
        names("Para\n2. [a]: gone.md\n\n[x][a]\n", None),
        ["broken-anchor"]
    );
    assert!(names("1. a\n2. [b]: x.md\n\n[x][b]\n", None).is_empty());
}

#[test]
fn a_bare_label_takes_a_target_that_looks_like_a_tag() {
    assert!(names("[a]:\n<https://example.com>\n\n[x][a]\n", None).is_empty());
    assert!(names("[a]:\n<x>\n\n[x][a]\n", None).is_empty());
}

#[test]
fn a_nested_list_marker_is_measured_from_its_parent_item() {
    // The parent's content starts 2 in, so a marker 4 spaces in is 2 past it and opens a nested
    // item (CommonMark 5.2); 6 spaces in is 4 past it, which is indented code.
    let root = tree("nested-marker", &[("README.md", "")]);
    let workspace = Workspace::new(&root).unwrap();
    let folder = workspace.folder_of(&root.join("README.md")).unwrap();
    let place = Some((&workspace, folder.as_path()));
    assert_eq!(
        names("- a\n\n    - [b]: gone.md\n\n[x][b]\n", place),
        ["broken-link"]
    );
    // A guard: this case passes before the fix too.
    assert_eq!(
        names("- a\n\n      - [b]: gone.md\n\n[x][b]\n", place),
        ["broken-anchor"]
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_pre_block_keeps_its_html_links() {
    // Inside `<pre>` an HTML tag still renders, so its `href` and `src` are links; Markdown is
    // not read there. The tag that opens `<script>` loads its `src`, but its body renders
    // nothing (the last case is a guard).
    let root = tree("pre-links", &[("README.md", "")]);
    let workspace = Workspace::new(&root).unwrap();
    let folder = workspace.folder_of(&root.join("README.md")).unwrap();
    let place = Some((&workspace, folder.as_path()));
    for (text, expected) in [
        (
            "<pre>\n<a href=\"gone.md\">x</a>\n</pre>\n",
            &["broken-link"][..],
        ),
        ("<pre>\n<img src=\"gone.png\">\n</pre>\n", &["broken-link"]),
        ("<script src=\"gone.js\"></script>\n", &["broken-link"]),
        ("<script>\n<a href=\"gone.md\">x</a>\n", &[]),
    ] {
        assert_eq!(names(text, place), expected, "{text:?}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn only_a_sibling_of_an_open_item_skips_the_numbered_1_rule() {
    // A marker at the parent's content column is nested, so `2.` cannot interrupt the item's
    // paragraph (5.2, exception b); a line indented less than the item's content after a blank line ends
    // the list, so the next `2.` interrupts a paragraph too.
    assert_eq!(
        names("- a\n  2. [b]: gone.md\n\n[x][b]\n", None),
        ["broken-anchor"]
    );
    assert_eq!(
        names("- a\n\n Para\n2. [b]: gone.md\n\n[x][b]\n", None),
        ["broken-anchor"]
    );
}

#[test]
fn a_line_that_opens_an_html_block_is_no_target() {
    // HTML blocks of types 1 to 6 interrupt a paragraph (CommonMark 4.6), so a bare label
    // before one has no target and defines nothing.
    assert_eq!(names("[a]:\n<div>\n\n[x][a]\n", None), ["broken-anchor"]);
    assert_eq!(names("[a]:\n</TD>\n\n[x][a]\n", None), ["broken-anchor"]);
    assert_eq!(
        names("[a]:\n<pre>\n</pre>\n\n[x][a]\n", None),
        ["broken-anchor"]
    );
    // A guard: the definition before the bare label stays defined, here and once raw HTML
    // blocks are read.
    assert!(names("[b]: ok.md\n[a]:\n<pre>\n</pre>\n\n[x][b]\n", None).is_empty());
}

#[test]
fn a_line_after_a_blank_sits_in_the_deepest_item_its_indent_reaches() {
    // CommonMark 5.2: `See` is 4 in, left of `c`'s content but at `b`'s, so the 2 lines are one
    // paragraph of `b` and both links are read.
    assert_eq!(
        names(
            "- a\n  - b\n    - c\n\n    See [x](#nowhere) and\n    [y](#gone).\n",
            None
        ),
        ["broken-anchor", "broken-anchor"]
    );
    // `para` is in `a`, so the definition 2 past `a`'s content is a paragraph of `a`, not code.
    assert!(names("- a\n  - b\n\n  para\n\n    [c]: gone.md\n\n[x][c]\n", None).is_empty());
}

#[test]
fn a_marker_4_past_the_content_after_paragraph_text_continues_it() {
    // CommonMark 4.4 and 5.2: indented code cannot interrupt a paragraph, so these lines are
    // paragraph text, not items, and define nothing.
    assert_eq!(
        names("Para\n    - [a]: gone.md\n\n[x][a]\n", None),
        ["broken-anchor"]
    );
    assert_eq!(
        names("- a\n      - [b]: gone.md\n\n[x][b]\n", None),
        ["broken-anchor"]
    );
}

#[test]
fn a_bare_label_takes_only_a_line_that_is_one_angle_bracket_target() {
    // CommonMark 4.7: no further character may follow the title or, without one, the target.
    assert_eq!(
        names("[note]:\n<b>bold</b> text\n\n[x][note]\n", None),
        ["broken-anchor"]
    );
    // CommonMark 4.6: an HTML block starts at most 3 spaces in, so this line is the target.
    assert!(names("[a]:\n    <div>\n\n[x][a]\n", None).is_empty());
}

#[test]
fn a_tab_before_a_nested_marker_is_its_indent() {
    // CommonMark 2.2: a tab advances to the next multiple of 4 columns.
    assert!(names("- a\n\n\t- [b]: gone.md\n\n[x][b]\n", None).is_empty());
}

#[test]
fn only_spaces_or_a_title_may_follow_a_definition_target() {
    let root = tree("target-tail", &[("README.md", "")]);
    let workspace = Workspace::new(&root).unwrap();
    let folder = workspace.folder_of(&root.join("README.md")).unwrap();
    let place = Some((&workspace, folder.as_path()));
    for (text, expected) in [
        // CommonMark 4.7: no further character may follow the title or, without one, the
        // target, so each line is item or paragraph text and defines nothing.
        ("- [BREAKING]: removed the old flag\n", &[] as &[&str]),
        ("- [1]: Smith, J. (2020)\n", &[]),
        ("[BREAKING]: removed the old flag\n", &[]),
        ("[1]: Smith, J. (2020)\n", &[]),
        // A title after a space, or trailing spaces, still ends a definition.
        ("- [a]: gone.md \"Title\"\n\n[x][a]\n", &["broken-link"]),
        ("- [a]: gone.md   \n\n[x][a]\n", &["broken-link"]),
        ("[a]: <gone.md> 'Title'\n\n[x][a]\n", &["broken-link"]),
        ("[a]: gone.md (Title)  \n\n[x][a]\n", &["broken-link"]),
        // CommonMark ends a target at a space, a tab or the line, not at other whitespace, so
        // a no-break space and the text after it belong to the one target.
        ("[a]: gone.md\u{a0}junk\n\n[x][a]\n", &["broken-link"]),
    ] {
        assert_eq!(names(text, place), expected, "{text:?}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn text_after_an_angle_target_or_a_title_defines_nothing() {
    // CommonMark 4.7: an angle-bracket target ends the destination, so text touching it, or
    // text after a title, makes the line paragraph text.
    for text in [
        "[a]: <gone.md>\"Title\"\n\n[x][a]\n",
        "[a]: <gone.md>text\n\n[x][a]\n",
        "[a]: gone.md \"Title\" more\n\n[x][a]\n",
    ] {
        assert_eq!(names(text, None), ["broken-anchor"], "{text:?}");
    }
}

#[test]
fn a_list_item_label_takes_its_target_from_the_next_line() {
    // CommonMark 4.7 and 5.2: the marker is not part of the label line, so the item's next
    // line, one `<target>`, is the target.
    let root = tree("item-label", &[("README.md", "")]);
    let workspace = Workspace::new(&root).unwrap();
    let folder = workspace.folder_of(&root.join("README.md")).unwrap();
    let place = Some((&workspace, folder.as_path()));
    assert_eq!(
        names("- [a]:\n  <gone.md>\n\n[x][a]\n", place),
        ["broken-link"]
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_html_block_in_an_outer_item_ends_left_of_that_item() {
    // CommonMark 4.6 and 5.2: `<pre>` is 2 in, so it opens in `a`, not in the nested `b`, and
    // the first line left of `a`'s content ends both, since only a paragraph continues lazily.
    assert_eq!(
        names("- a\n  - b\n\n  <pre>\n  x\nPara [x](#nowhere).\n", None),
        ["broken-anchor"]
    );
    // That line leaves the list, so the `2.` after it cannot interrupt its paragraph.
    assert_eq!(
        names(
            "- a\n\n  <pre>\n  x\nPara\n2. [b]: gone.md\n\n[x][b]\n",
            None
        ),
        ["broken-anchor"]
    );
}

#[test]
fn a_fence_line_inside_an_html_block_hides_no_comment() {
    let text = "<pre>\n```\n</pre>\n\nText <!-- [x](#nowhere) --> more.\n";
    assert!(names(text, None).is_empty());
}

#[test]
fn a_fence_line_that_closes_an_html_block_opens_no_fence() {
    let text = "<pre>\n``` </pre>\n\n[x](#nowhere)\n";
    assert_eq!(names(text, None), ["broken-anchor"]);
}

#[test]
fn only_spaces_or_tabs_may_follow_a_title_or_a_target() {
    // CommonMark 6.3: a destination holds no ASCII control character (2.1: U+0000 to U+001F
    // and U+007F), so one ends it and is a further character. The reference implementation,
    // commonmark.js 0.31.2, ends it only at whitespace, so it reads U+007F as part of the target.
    for text in [
        "[a]: x.md\u{c}more\n\n[x][a]\n",
        "[a]: x.md\u{b}more\n\n[x][a]\n",
        "[a]: x.md\u{7f}more\n\n[x][a]\n",
    ] {
        assert_eq!(names(text, None), ["broken-anchor"], "{text:?}");
    }
    // 4.7: no character but spaces or tabs may follow the title; 2.1 counts a no-break space
    // as Unicode whitespace, not a space. Lint trims Unicode whitespace from each line's end,
    // so only the title reader itself meets one.
    let chars = |text: &str| text.chars().collect::<Vec<_>>();
    assert_eq!(title_end(&chars("\"T\"\u{a0}"), 0), None);
    assert_eq!(title_end(&chars("\"T\"\t"), 0), Some(4));
}

#[test]
fn a_definition_takes_at_most_one_title() {
    // CommonMark 4.7: a quoted line after a definition's title is paragraph text, which the
    // next definition cannot interrupt.
    for text in [
        "[a]: x.md \"T\"\n\"U\"\n[b]: y.md\n\n[x][b]\n",
        "[a]: x.md\n\"T\"\n\"U\"\n[b]: y.md\n\n[x][b]\n",
    ] {
        assert_eq!(names(text, None), ["broken-anchor"], "{text:?}");
    }
    // A guard: a title on the next line, then a definition (Example 217).
    assert!(names("[a]: x.md\n\"T\"\n[b]: y.md\n\n[x][b]\n", None).is_empty());
}

#[test]
fn a_title_may_run_on_to_later_lines() {
    // CommonMark 4.7, Example 196: a title may span lines, none of them blank.
    for text in [
        "[a]: x.md \"Open\ntitle\"\n\n[x][a]\n",
        "[a]: x.md\n'Open\ntitle'\n[b]: y.md\n\n[x][a] [y][b]\n",
    ] {
        assert!(names(text, None).is_empty(), "{text:?}");
    }
    // Guards: a definition inside a title is title text, and a title never closed is no title.
    for text in [
        "[a]: x.md \"T\n[b]: y.md\nU\"\n\n[x][b]\n",
        "[a]: x.md \"Open\nnever closed\n\n[x][a]\n",
    ] {
        assert_eq!(names(text, None), ["broken-anchor"], "{text:?}");
    }
}

#[test]
fn inline_links_separate_targets_and_titles_with_ascii_whitespace_only() {
    for text in [
        "[a](#x\u{a0}\"t\")\n",
        "[a](#x\u{a0}y)\n",
        "[a](#x\r\n  \"t\")\n",
    ] {
        assert_eq!(names(text, None), ["broken-anchor"], "{text:?}");
    }
    for text in [
        "[a](<#x>\u{a0}\"t\")\n",
        "[a](<#x>\u{a0})\n",
        "[a](#x\x0b\"t\")\n",
        "[a](#x\x0c\"t\")\n",
        "[a](#x\n\n\"t\")\n",
    ] {
        assert!(names(text, None).is_empty(), "{text:?}");
    }
    let target = |text: &str| inline_target(&text.chars().collect::<Vec<_>>(), 0).map(|t| t.0);
    assert_eq!(target("\u{a0}#x)").as_deref(), Some("\u{a0}#x"));
    assert_eq!(target("#x\r\n  \"t\")").as_deref(), Some("#x"));
    assert_eq!(target("#x\n\n\"t\")"), None);
}

#[test]
fn a_quote_line_with_only_markers_ends_its_paragraph() {
    for text in [
        "> See [the\n>\n> guide](#nowhere)\n",
        "> See [the\n>   \t\n> guide](#nowhere)\n",
        "> > See [the\n>\n> > guide](#nowhere)\n",
        "> See [the\nlazy\n>\n> guide](#nowhere)\n",
    ] {
        assert!(names(text, None).is_empty(), "{text:?}");
    }
    assert_eq!(
        names("> > See [the\n> guide](#nowhere)\n", None),
        ["broken-anchor"]
    );
}

#[test]
fn a_definition_line_ending_in_non_space_whitespace_is_prose() {
    for text in [
        "[a]: x.md \"T\"\u{a0}\n\n[x][a]\n",
        "[a]: x.md \"T\"\x0c\n\n[x][a]\n",
    ] {
        assert_eq!(names(text, None), ["broken-anchor"], "{text:?}");
    }
    assert!(names("[a]: x.md \"T\" \t\n\n[x][a]\n", None).is_empty());
}

#[test]
fn a_fence_inside_an_html_block_of_type_6_or_7_opens_no_fence() {
    for marker in ["```", "~~~"] {
        let text = format!("<div>\n{marker}\ncode\n{marker}\n[a]: x.md\n\n[x][a]\n");
        assert_eq!(names(&text, None), ["broken-anchor"], "{marker}");
    }
}

#[test]
fn type_6_and_7_html_blocks_keep_raw_html_and_still_check_attributes() {
    for text in [
        "<div>\n~~~\n[missing](#missing)\n~~~\n</div>\n",
        "<span>\n~~~\n[missing](#missing)\n~~~\n</span>\n",
        "<div>\n[missing](#missing)\n[ref][missing]\n</div>\n",
        "<span>\n[missing](#missing)\n[ref][missing]\n</span>\n",
        "<div>[missing](#missing)</div>\n",
        "<div>\n- [missing](#missing)\n> [missing](#missing)\n\n",
        "<div>\n~~~\n<!--\n~~~\n\n[inside-comment](#missing)\n-->\n",
    ] {
        assert!(names(text, None).is_empty(), "{text:?}");
    }
    for (text, line) in [
        (
            "<div>\n<a href=\"#missing\">bad</a>\n[ignored](#missing)\n</div>\n",
            2,
        ),
        (
            "<span>\n<img src=\"#missing\">\n~~~\n[ignored](#missing)\n~~~\n</span>\n",
            2,
        ),
        ("<a href=\"#missing\">\n[ignored](#missing)\n</a>\n", 1),
        ("<div href=\"#missing\">[ignored](#missing)</div>\n", 1),
        (
            "Before [before](#missing)\n<div>\n[inside](#missing)\n</div>\n",
            1,
        ),
        ("<span>inline</span>\n[missing](#missing)\n", 2),
    ] {
        assert_eq!(
            found(text, None)
                .into_iter()
                .map(|(l, _, r, _)| (l, r))
                .collect::<Vec<_>>(),
            [(line, "broken-anchor".to_owned())],
            "{text:?}"
        );
    }
}
