// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Build the plugin as the Claude plugin directory reads it. From an
//! organisation it has not verified, the directory accepts skills only under
//! `skills/` and only Markdown, text, JSON, YAML and image files: no hooks,
//! scripts or MCP server. So this build takes from the commit at HEAD only the
//! manifest, the listing icon, the skills, the licence files and a README for
//! the listing, leaves out the test cases for the skill's authors, stamps the
//! directory's plugin name, drops the pre-approved tools the directory refuses,
//! rewords the sentences its policy refuses (`wording.json`), and refuses
//! anything else known to fail there. The full plugin stays on `main`;
//! `.github/workflows/plugin-dist.yml` publishes this build to the
//! `claude-plugin` branch when the version in `package.json` rises.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

mod icon;
mod links;
mod wording;

use wording::{WORDING, refused_word, reword};

const MANIFEST: &str = ".claude-plugin/plugin.json";
/// The plugin's name in the directory, where a listed plugin already uses the
/// name `main`'s manifest declares. `main` keeps its own, which existing
/// installs use.
const PLUGIN_NAME: &str = "laconic-prose";
/// The directory takes this file as the listing icon, but only when the plugin
/// is first saved or submitted, so the build requires it.
const ICON: &str = ".claude-plugin/icon.png";
/// The file that credits third parties, at the root and in each skill. It ships
/// as `NOTICE_TEXT`, since the directory names no file without an extension
/// that it accepts besides a licence.
const NOTICE: &str = "NOTICE";
const NOTICE_TEXT: &str = "NOTICE.txt";
/// Each committed path or folder the build ships, and where it ships it.
const SOURCES: [(&str, &str); 6] = [
    (MANIFEST, MANIFEST),
    (ICON, ICON),
    ("skills", "skills"),
    ("LICENSE", "LICENSE"),
    (NOTICE, NOTICE_TEXT),
    ("docs/plugin-directory-readme.md", "README.md"),
];
/// The manifest keys the build ships: each describes the plugin and loads
/// nothing. Any other key fails the build, so a component added on `main` is
/// never shipped or dropped unnoticed. `version` is not among them: the
/// manifest on `main` declares none, and the build stamps `package.json`'s.
const MANIFEST_KEYS: [&str; 8] = [
    "$schema",
    "name",
    "description",
    "author",
    "homepage",
    "repository",
    "license",
    "keywords",
];
/// The folder in a skill for other hosts' metadata (Codex's `openai.yaml`,
/// Gemini's `gemini.toml`), which Claude Code does not read.
const OTHER_HOSTS: &str = "agents";
/// The test cases for the skill's authors. Using the skill does not need them,
/// and their sample commands fail the directory's policy check.
const AUTHOR_CASES: &str = "skills/laconic-prose/references/regression-cases.md";
/// The directory holds a plugin with more than 512 files. Its validator
/// counted folders too on 13 November 2026, so this limit counts both.
const MAX_ENTRIES: usize = 512;
/// The directory holds a file larger than this.
const MAX_BYTES: usize = 256 * 1024;
/// The directory accepts files other than images up to this size together.
const MAX_TEXT_BYTES: usize = 500 * 1024;
/// The tools an unverified organisation's skill may pre-approve.
const DIRECTORY_TOOLS: [&str; 4] = ["Read", "Grep", "Glob", "LS"];
/// The front matter keys that pre-approve tools.
const TOOL_KEYS: [&str; 2] = ["allowed-tools", "allowedtools"];
const TEXT: [&str; 5] = ["md", "txt", "json", "yaml", "yml"];
/// The only file that ships without an extension.
const LICENCE: &str = "LICENSE";
/// The file whose `version` every versioned manifest shares. The build stamps
/// it into the manifest, and the workflow publishes only when it rises.
const VERSION_SOURCE: &str = "package.json";

/// Files keyed by their path in the plugin folder.
type Files = BTreeMap<String, Vec<u8>>;

fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(output.stdout)
}

/// Where a committed file ships, or `None` for `AUTHOR_CASES` and for a skill
/// file Claude Code does not read: other hosts' metadata, or a file beside the
/// skill folders.
fn shipped_path(path: &str) -> Option<String> {
    if path == AUTHOR_CASES {
        return None;
    }
    if let Some(rest) = path.strip_prefix("skills/") {
        let mut parts = rest.split('/').skip(1);
        return match (parts.next(), parts.next()) {
            (None, _) | (Some(OTHER_HOSTS), Some(_)) => None,
            (Some(NOTICE), None) => Some(path.replace(NOTICE, NOTICE_TEXT)),
            _ => Some(path.to_owned()),
        };
    }
    SOURCES
        .iter()
        .find(|(source, _)| *source == path)
        .map(|(_, destination)| (*destination).to_owned())
}

/// The shipped path and blob of each file in a `git ls-tree -r -z` listing.
/// Anything other than a regular, non-executable file is refused, as is a
/// missing source.
fn listed(listing: &str) -> Result<BTreeMap<String, String>, String> {
    let mut files = BTreeMap::new();
    for record in listing.split('\0').filter(|record| !record.is_empty()) {
        let (meta, path) = record
            .split_once('\t')
            .ok_or("unexpected git ls-tree output")?;
        let [mode, _, oid] = meta.split(' ').collect::<Vec<_>>()[..] else {
            return Err("unexpected git ls-tree output".into());
        };
        let Some(shipped) = shipped_path(path) else {
            continue;
        };
        if mode != "100644" {
            return Err(format!(
                "{path} must be a regular, non-executable file, not mode {mode}"
            ));
        }
        files.insert(shipped, oid.to_owned());
    }
    let licence = files.get(LICENCE).ok_or("missing root licence")?.clone();
    for (source, destination) in SOURCES {
        let folder = format!("{destination}/");
        if !files
            .keys()
            .any(|path| path == destination || path.starts_with(&folder))
        {
            return Err(format!("{source} is not committed at HEAD"));
        }
    }
    // The root licence covers both skills. Skip only byte-identical copies,
    // before reading their contents, and keep any distinct terms.
    files.retain(|path, oid| {
        *oid != licence
            || !path.strip_prefix("skills/").is_some_and(|rest| {
                rest.split_once('/')
                    .is_some_and(|(_, name)| name == LICENCE)
            })
    });
    Ok(files)
}

/// The shipped files at HEAD, as stored in Git, at the paths they ship to.
fn committed(root: &Path) -> Result<Files, String> {
    let mut args = vec!["ls-tree", "-r", "-z", "--full-tree", "HEAD", "--"];
    args.extend(SOURCES.map(|(source, _)| source));
    let listing = String::from_utf8(git(root, &args)?)
        .map_err(|_| "git ls-tree listed a path that is not UTF-8")?;
    listed(&listing)?
        .into_iter()
        .map(|(path, oid)| Ok((path, git(root, &["cat-file", "blob", &oid])?)))
        .collect()
}

/// The plugin version in `package.json`, which must be `X.Y.Z` without
/// leading zeros: the workflow compares versions with `sort -V`, which orders
/// a pre-release above its release and 0.5.00 above 0.5.0.
fn package_version(bytes: &[u8]) -> Result<String, String> {
    let package: Value =
        serde_json::from_slice(bytes).map_err(|e| format!("{VERSION_SOURCE}: {e}"))?;
    let version = package["version"].as_str().unwrap_or_default();
    let plain = |part: &str| {
        !part.is_empty()
            && part.bytes().all(|byte| byte.is_ascii_digit())
            && (part == "0" || !part.starts_with('0'))
    };
    if version.split('.').count() != 3 || !version.split('.').all(plain) {
        return Err(format!(
            "{VERSION_SOURCE} version {version:?} must be X.Y.Z without leading zeros"
        ));
    }
    Ok(version.to_owned())
}

/// The manifest the directory reads: `main`'s under `PLUGIN_NAME`, refused if
/// it declares anything beyond `MANIFEST_KEYS`.
/// `version` is the one the build stamps, which `main`'s manifest leaves out.
fn manifest(bytes: &[u8], version: &str) -> Result<Vec<u8>, String> {
    let (Value::Object(mut manifest), _) = links::parse_json(MANIFEST, bytes)? else {
        return Err(format!("{MANIFEST} must be an object"));
    };
    if let Some(key) = manifest
        .keys()
        .find(|key| !MANIFEST_KEYS.contains(&key.as_str()))
    {
        return Err(format!(
            "{MANIFEST} key {key} is not one the directory build ships"
        ));
    }
    manifest.insert("name".to_owned(), Value::from(PLUGIN_NAME));
    manifest.insert("version".to_owned(), Value::from(version));
    let mut out = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    out.push(b'\n');
    Ok(out)
}

/// The front matter of a skill file: the lines between its opening and
/// closing `---`, or nothing when it has none.
fn front_matter(text: &str) -> &str {
    text.strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---"))
        .map_or("", |(matter, _)| matter)
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

// YAML requires separation before an inline comment.
fn before_comment(line: &str) -> &str {
    line.match_indices('#')
        .find(|&(i, _)| line[..i].ends_with([' ', '\t']))
        .map_or(line, |(i, _)| &line[..i])
        .trim_end()
}

fn unquote(word: &str) -> &str {
    for quote in ['\'', '"'] {
        if let Some(inner) = word.strip_prefix(quote).and_then(|s| s.strip_suffix(quote)) {
            return inner;
        }
    }
    word
}

fn tool_item(item: &str) -> Option<&str> {
    item.strip_prefix('-')?.strip_prefix([' ', '\t'])
}

// A more deeply indented dash may be part of the preceding scalar. Never
// promote it to a permission when the preceding item is filtered out.
fn block_tool<'a>(line: &'a str, level: &mut Option<usize>) -> Option<&'a str> {
    let value = tool_item(line.trim_start())?.trim();
    let depth = indent(line);
    if *level.get_or_insert(depth) != depth || value.starts_with('#') {
        return None;
    }

    // A hash is data until the closing quote. After it allow only a comment.
    let quote = value.chars().next()?;
    if !matches!(quote, '\'' | '"') {
        return Some(before_comment(value));
    }
    let mut chars = value.char_indices().skip(1).peekable();
    while let Some((i, ch)) = chars.next() {
        if quote == '"' && ch == '\\' {
            chars.next();
        } else if ch == quote {
            if ch == '\'' && chars.next_if(|&(_, c)| c == ch).is_some() {
                continue;
            }
            let tail = &value[i + 1..];
            let comment = tail.starts_with([' ', '\t']) && tail.trim_start().starts_with('#');
            return (tail.is_empty() || comment).then_some(&value[..=i]);
        }
    }
    None
}

// In a block mapping the colon ends a word, unlike a tool argument.
fn mapping_entry(value: &str) -> bool {
    value
        .split_ascii_whitespace()
        .any(|word| word.ends_with(':'))
}

// A list can start at the key's own indentation. Stop at the next field.
fn tool_line(line: &str, level: usize) -> bool {
    let depth = indent(line);
    let item = &line[depth..];
    if item.is_empty() || item.starts_with('#') || depth > level {
        return true;
    }
    // Some malformed entries have colons too, as in "-Bash(git:*)".
    let item = before_comment(item);
    depth == level
        && item.starts_with('-')
        && item != "---"
        && (tool_item(item).is_some() || !mapping_entry(item))
}

// Only a block mapping has a field indentation. Check other forms in full.
fn skill_mapping(text: &str) -> Option<(&str, &str, usize)> {
    if !text.starts_with("---\n") && !text.starts_with("---\r\n") {
        return None;
    }
    let end = text
        .match_indices("\n---")
        .find(|(i, _)| text[i + 1..].lines().next().map(before_comment) == Some("---"))?;
    let (matter, body) = text.split_at(end.0 + 1);
    let first = matter
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        // The filter can remove the last field. The closing fence still counts.
        .unwrap_or_default();
    (!first.trim_start().starts_with('{')).then_some((matter, body, indent(first)))
}

/// A skill's text with only `DIRECTORY_TOOLS` left in a front matter list of
/// pre-approved tools, and without the key when none is left. It reads the
/// form the skills use, one `- tool` a line; `refused_tool` catches any other.
fn directory_skill(text: &str) -> String {
    let Some((matter, body, level)) = skill_mapping(text) else {
        return text.to_owned();
    };
    let mut out = String::with_capacity(text.len());
    let mut lines = matter.split_inclusive('\n').peekable();
    while let Some(line) = lines.next() {
        if indent(line) != level
            || !before_comment(line).strip_suffix(':').is_some_and(|key| {
                let key = unquote(key.trim());
                TOOL_KEYS.iter().any(|name| name.eq_ignore_ascii_case(key))
            })
        {
            out.push_str(line);
            continue;
        }
        let mut kept = String::new();
        let mut item_level = None;
        while let Some(item) = lines.next_if(|item| tool_line(item, level)) {
            let trimmed = item.trim_start();
            if trimmed.starts_with('#') {
                // Keep comments outside the list and any preceding block scalar.
                out.push_str(&line[..level]);
                out.push_str(trimmed);
            } else if !trimmed.is_empty() {
                // An empty item can introduce a nested list. Leave the original
                // declaration for the policy check instead of flattening it.
                let Some(raw) = block_tool(item, &mut item_level) else {
                    return text.to_owned();
                };
                let value = unquote(raw);
                if DIRECTORY_TOOLS.contains(&value) {
                    kept.push_str(item);
                } else if !value.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
                    || (value == raw && mapping_entry(value))
                {
                    return text.to_owned();
                }
            }
        }
        if !kept.is_empty() {
            out.push_str(line);
            out.push_str(&kept);
        }
    }
    out + body
}

/// The first word under a pre-approved tools key that is not one of
/// `DIRECTORY_TOOLS`. Check a skill's front matter, or the whole file if there
/// is no recognised mapping. Only block lists and one-line lists are supported.
fn refused_tool(text: &str) -> Option<&str> {
    let mapping = skill_mapping(text);
    let text = mapping.map_or(text, |(matter, _, _)| matter);
    // ASCII case folding preserves byte offsets and the original tool names.
    let lower = text.to_ascii_lowercase();
    TOOL_KEYS
        .iter()
        .flat_map(|key| lower.match_indices(*key))
        .filter_map(|(i, key)| {
            let value = text[i + key.len()..]
                .trim_start_matches(['"', '\''])
                .trim_start()
                .strip_prefix(':')?;
            let prefix = text[..i].rsplit('\n').next().unwrap_or_default();
            // Ignore examples in comments. A hash inside a flow collection can
            // belong to a quoted value, so keep checking the rest of that line.
            let code = before_comment(prefix);
            if prefix.trim_start().starts_with('#')
                || (code != prefix.trim_end() && !code.contains(['{', '[']))
            {
                return None;
            }
            let depth = indent(prefix);
            if let Some((_, _, level)) = mapping {
                // In a block mapping only the complete field name counts. Keep
                // checking inline collections, which the directory refuses.
                let field = prefix.trim_start();
                let flow = field
                    .split_once(':')
                    .is_some_and(|(_, value)| value.trim_start().starts_with(['{', '[']));
                if depth > level || (!matches!(field, "" | "'" | "\"") && !flow) {
                    return None;
                }
            }
            Some((value, depth))
        })
        .flat_map(|(value, level)| {
            let mut lines = value.lines();
            let mut item_level = None;
            lines
                .next()
                .into_iter()
                .chain(lines.take_while(move |line| tool_line(line, level)))
                .map(move |line| {
                    // Leave an unsupported marker in place so the check refuses it.
                    block_tool(line, &mut item_level)
                        .unwrap_or_else(|| before_comment(line).trim_start())
                })
        })
        .flat_map(|line| line.split(|c: char| c.is_whitespace() || c == ','))
        .map(unquote)
        .find(|word| !word.is_empty() && !DIRECTORY_TOOLS.contains(word))
}

fn extension(name: &str) -> String {
    Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// Refuse a file the directory would refuse from an unverified organisation,
/// and say whether it is Markdown, whose links `check` then resolves.
fn accept(path: &str, bytes: &[u8]) -> Result<bool, String> {
    let parts: Vec<&str> = path.split('/').collect();
    let name = parts[parts.len() - 1];
    let in_skill = parts.len() >= 3 && parts[0] == "skills";
    if !in_skill && ![MANIFEST, ICON, "README.md", LICENCE, NOTICE_TEXT].contains(&path) {
        return Err(format!(
            "{path} is outside skills/ and is not the manifest, icon, README or a licence file"
        ));
    }
    if path == ICON {
        return icon::check(bytes).map(|()| false);
    }
    if path != MANIFEST && parts.iter().any(|part| part.starts_with('.')) {
        return Err(format!("{path} is a hidden file or in a hidden folder"));
    }
    if name == "SKILL.md" && parts.len() != 3 {
        return Err(format!("{path} is a skill outside skills/<name>/SKILL.md"));
    }
    let kind = extension(name);
    if !TEXT.contains(&kind.as_str()) && name != LICENCE {
        return Err(format!(
            "{path} is not Markdown, text, JSON or YAML, and the only image the build ships is {ICON}"
        ));
    }
    if bytes.len() > MAX_BYTES {
        return Err(format!(
            "{path} has {} bytes; the directory accepts up to {MAX_BYTES}",
            bytes.len()
        ));
    }
    let Some(text) = std::str::from_utf8(bytes)
        .ok()
        .filter(|text| !text.contains('\0'))
    else {
        return Err(format!("{path} must be UTF-8 text without NUL bytes"));
    };
    // Claude Code runs a skill's front matter hooks and its !`command` lines.
    if kind == "md" && text.contains("!`") {
        return Err(format!(
            "{path} has a !` command, which the plugin would run"
        ));
    }
    if kind == "md"
        && let Some(tool) = refused_tool(text)
    {
        return Err(format!(
            "{path} pre-approves {tool}; the directory accepts only {}, one a line",
            DIRECTORY_TOOLS.join(", ")
        ));
    }
    if name == "SKILL.md"
        && front_matter(&text.replace("\r\n", "\n"))
            .lines()
            .any(|line| line.starts_with("hooks:"))
    {
        return Err(format!("{path} declares hooks in its front matter"));
    }
    if bytes.starts_with(b"#!") {
        return Err(format!("{path} starts with #!, so it reads as a script"));
    }
    if let Some(word) = refused_word(text) {
        return Err(format!(
            "{path} has {word:?}, which the directory's policy check refuses; give the sentence directory wording in wording.json"
        ));
    }
    links::check(path, text)?;
    Ok(kind == "md")
}

/// The Markdown link targets in `text`, outside fenced code blocks.
fn targets(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
        } else if !fenced {
            for (at, _) in line.match_indices("](") {
                let rest = &line[at + 2..];
                let end = rest.find([')', ' ', '\t']).unwrap_or(rest.len());
                found.push(&rest[..end]);
            }
        }
    }
    found
}

/// The path part of a target that names a file in the plugin, or `None` for
/// a URL, an anchor or an empty target.
fn local(target: &str) -> Option<&str> {
    let path = target.split('#').next().unwrap_or_default();
    (!path.is_empty() && !target.contains(':')).then_some(path)
}

/// `path` relative to the folder `base`, with `.` and `..` resolved, or
/// `None` when it climbs out of the plugin.
fn resolve(base: &str, path: &str) -> Option<String> {
    let mut parts: Vec<&str> = base.split('/').filter(|part| !part.is_empty()).collect();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// Every folder that holds a file, without the plugin folder itself.
fn folders(files: &Files) -> BTreeSet<String> {
    files
        .keys()
        .flat_map(|path| path.match_indices('/').map(|(at, _)| path[..at].to_owned()))
        .collect()
}

/// Refuse a plugin the directory would refuse, or one whose Markdown links a
/// file it does not ship, and return its count of files and folders.
fn check(files: &Files) -> Result<usize, String> {
    let folders = folders(files);
    let entries = files.len() + folders.len();
    if entries >= MAX_ENTRIES {
        return Err(format!(
            "the plugin has {entries} files and folders; the directory needs fewer than {MAX_ENTRIES}"
        ));
    }
    let text_bytes: usize = files
        .iter()
        .filter(|(path, _)| *path != ICON)
        .map(|(_, bytes)| bytes.len())
        .sum();
    if text_bytes > MAX_TEXT_BYTES {
        return Err(format!(
            "the plugin has {text_bytes} bytes besides its icon; the directory accepts up to {MAX_TEXT_BYTES}"
        ));
    }
    for (path, bytes) in files {
        if !accept(path, bytes)? {
            continue;
        }
        let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        let base = path.rsplit_once('/').map_or("", |(folder, _)| folder);
        for target in targets(text) {
            let Some(target_path) = local(target) else {
                continue;
            };
            let found = resolve(base, target_path)
                .is_some_and(|found| files.contains_key(&found) || folders.contains(&found));
            if !found {
                return Err(format!(
                    "{path} links to {target}, which the plugin does not ship"
                ));
            }
        }
    }
    Ok(entries)
}

/// Write the plugin at HEAD of `root` into the new folder `destination`.
pub fn build(root: &Path, destination: &Path) -> Result<String, String> {
    let mut files = committed(root)?;
    let package = git(
        root,
        &["cat-file", "blob", &format!("HEAD:{VERSION_SOURCE}")],
    )?;
    let generated = manifest(&files[MANIFEST], &package_version(&package)?)?;
    files.insert(MANIFEST.to_owned(), generated);
    for (path, bytes) in &mut files {
        if path.ends_with("/SKILL.md")
            && let Ok(text) = std::str::from_utf8(bytes)
        {
            *bytes = directory_skill(text).into_bytes();
        }
    }
    reword(&mut files, WORDING)?;
    let entries = check(&files)?;
    fs::create_dir(destination)
        .map_err(|e| format!("cannot create {}: {e}", destination.display()))?;
    for (path, bytes) in &files {
        let target = destination.join(path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("cannot create {path}: {e}"))?;
        }
        fs::write(&target, bytes).map_err(|e| format!("cannot write {path}: {e}"))?;
    }
    Ok(format!(
        "built {} files ({entries} files and folders) in {}",
        files.len(),
        destination.display()
    ))
}

#[cfg(test)]
mod tests;
