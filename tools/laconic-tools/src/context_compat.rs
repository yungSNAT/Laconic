// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `check-context-compat`: verifies the Pi and OMP session-context compatibility
//! helper in `extensions/context-compat.ts` through Node's native TypeScript
//! loader. Replaces `scripts/check_context_compat.ts`.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

const MODULE: &str = "extensions/context-compat.ts";
const SUCCESS_MESSAGE: &str = "Pi/OMP context compatibility checks passed";

const MESSAGES: [(&str, &str); 7] = [
    ("omp_same", "OMP session-context messages were not returned"),
    ("pi_same", "Pi context entries were not returned"),
    ("unsupported", "Unsupported session managers must fail open"),
    ("failed", "Context failures must fail open"),
    ("omp_order", "OMP marker ordering was not preserved"),
    ("pi_order", "Pi marker ordering was not preserved"),
    ("ordinary", "Ordinary messages must not activate the rules"),
];

const PROBE: &str = r#"import { pathToFileURL } from "node:url";

const { contextMessages, latestMarkerIsActive } = await import(
  pathToFileURL(process.argv[1]).href
);
const ACTIVE = "laconic-rules";
const DISABLED = "laconic-disabled";

function runChecks() {
  const ompMessages = [{ role: "custom", customType: ACTIVE }];
  const ompManager = {
    buildSessionContext: () => ({ messages: ompMessages }),
    buildContextEntries: () => {
      throw new Error("Pi fallback must not run when OMP API is available");
    },
  };
  if (contextMessages(ompManager) !== ompMessages) return "omp_same";

  const piEntries = [{ type: "custom_message", customType: ACTIVE }];
  if (contextMessages({ buildContextEntries: () => piEntries }) !== piEntries) {
    return "pi_same";
  }

  if (contextMessages({}).length !== 0) return "unsupported";

  if (
    contextMessages({
      buildSessionContext: () => {
        throw new Error("temporary context failure");
      },
    }).length !== 0
  ) {
    return "failed";
  }

  if (
    !latestMarkerIsActive(
      [
        { role: "custom", customType: ACTIVE },
        { role: "custom", customType: DISABLED },
        { role: "custom", customType: ACTIVE },
      ],
      ACTIVE,
      DISABLED,
    )
  ) {
    return "omp_order";
  }

  if (
    latestMarkerIsActive(
      [
        { type: "custom_message", customType: ACTIVE },
        { type: "custom_message", customType: DISABLED },
      ],
      ACTIVE,
      DISABLED,
    )
  ) {
    return "pi_order";
  }

  if (
    latestMarkerIsActive(
      [
        { role: "user", customType: ACTIVE },
        { type: "message", customType: ACTIVE },
      ],
      ACTIVE,
      DISABLED,
    )
  ) {
    return "ordinary";
  }

  return null;
}

const failed = runChecks();
process.stdout.write(JSON.stringify({ ok: failed === null, failed }));
"#;

/// Checks `extensions/context-compat.ts` under `root` using `node` from `PATH`.
pub fn run(root: &Path) -> Result<String, String> {
    run_with_lookup(root, crate::pi_check::which("node"))
}

fn run_with_lookup(root: &Path, node: Option<PathBuf>) -> Result<String, String> {
    let node = node.ok_or_else(|| "node executable is not available".to_owned())?;
    run_with_node(&node, &root.join(MODULE))
}

fn run_with_node(node: &Path, module: &Path) -> Result<String, String> {
    if !module.is_file() {
        return Err(format!("cannot read {}", module.display()));
    }
    let output = Command::new(node)
        .args([
            "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
            "--input-type=module",
            "-e",
            PROBE,
        ])
        .arg(module)
        .output()
        .map_err(|e| format!("cannot start {}: {e}", node.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "context compatibility probe failed with {}: {}",
            output.status,
            stderr.trim()
        ));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let report: Value = serde_json::from_str(&stdout)
        .map_err(|e| format!("context compatibility probe wrote invalid JSON ({e}): {stdout}"))?;
    verify_report(&report)
}

fn verify_report(report: &Value) -> Result<String, String> {
    if report.get("ok") == Some(&Value::Bool(true)) && report.get("failed") == Some(&Value::Null) {
        return Ok(SUCCESS_MESSAGE.to_owned());
    }
    if let Some(id) = report.get("failed").and_then(Value::as_str)
        && let Some((_, message)) = MESSAGES.iter().find(|(key, _)| *key == id)
    {
        return Err((*message).to_owned());
    }
    Err(format!(
        "context compatibility probe returned unexpected report: {report}"
    ))
}

#[cfg(test)]
mod tests;
