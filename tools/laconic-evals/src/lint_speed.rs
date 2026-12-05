// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Times `laconic-check lint` on the Markdown files git tracks in a repository: the
//! measurement the README's Checker section quotes. It times this checker alone and compares nothing.

use crate::fact_audit::Exec;
use crate::proc::{Input, text};
use std::io::Write;
use std::path::Path;
use std::time::Instant;

/// Runs `command`, which must exit 0, and returns its standard output.
fn checked(exec: Exec, command: &[String]) -> Result<String, String> {
    let done = exec(command, &Input::Null).map_err(|e| e.message(&command[0]))?;
    if done.code != 0 {
        let stderr = String::from_utf8_lossy(&done.stderr);
        return Err(format!(
            "{} exited {}: {}",
            command[0],
            done.code,
            stderr.trim()
        ));
    }
    text(&done.stdout)
}

/// The median of sorted, non-empty `seconds`: the mean of the 2 middle values for an even count.
pub fn median(seconds: &[f64]) -> f64 {
    (seconds[(seconds.len() - 1) / 2] + seconds[seconds.len() / 2]) / 2.0
}

/// Lints every tracked `.md` file under `root` in one `laconic-check lint --warn` call, `runs`
/// times, and prints the file count, their bytes, the `laconic-check` version timed and the median (the mean of the
/// 2 middle times for an even `runs`) and range of the wall times.
pub fn time(root: &Path, runs: u32, exec: Exec, out: &mut dyn Write) -> Result<u8, String> {
    let root_arg = root.display().to_string();
    let list = ["git", "-C", &root_arg, "ls-files", "-z", "--", "*.md"].map(String::from);
    let files: Vec<String> = checked(exec, &list)?
        .split('\0')
        .filter(|f| !f.is_empty())
        .map(|f| root.join(f).display().to_string())
        .collect();
    if files.is_empty() {
        return Err(format!("git tracks no Markdown files in {root_arg}"));
    }
    let mut bytes = 0;
    for file in &files {
        bytes += std::fs::metadata(file)
            .map_err(|e| format!("{file}: {e}"))?
            .len();
    }
    let version = checked(exec, &["laconic-check", "--version"].map(String::from))?;
    let lint: Vec<String> = ["laconic-check", "lint", "--warn"]
        .map(String::from)
        .into_iter()
        .chain(files.iter().cloned())
        .collect();
    let mut seconds = Vec::new();
    for _ in 0..runs {
        let start = Instant::now();
        checked(exec, &lint)?;
        seconds.push(start.elapsed().as_secs_f64());
    }
    seconds.sort_by(f64::total_cmp);
    writeln!(
        out,
        "{} Markdown files, {bytes} bytes; lint wall time of {} over {runs} runs: median {:.3} s, range {:.3} to {:.3} s.",
        files.len(),
        version.trim(),
        median(&seconds),
        seconds[0],
        seconds[seconds.len() - 1]
    )
    .map_err(|e| e.to_string())?;
    Ok(0)
}
