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

const CHECKS: [(&str, bool, &str); 8] = [
    (
        "pi_fallback_called",
        false,
        "Pi fallback must not run when OMP API is available",
    ),
    (
        "omp_same",
        true,
        "OMP session-context messages were not returned",
    ),
    ("pi_same", true, "Pi context entries were not returned"),
    (
        "unsupported_empty",
        true,
        "Unsupported session managers must fail open",
    ),
    ("failed_empty", true, "Context failures must fail open"),
    ("omp_order", true, "OMP marker ordering was not preserved"),
    ("pi_order", false, "Pi marker ordering was not preserved"),
    (
        "ordinary",
        false,
        "Ordinary messages must not activate the rules",
    ),
];

const PROBE: &str = r#"import { pathToFileURL } from "node:url";

const { contextMessages, latestMarkerIsActive } = await import(
  pathToFileURL(process.argv[1]).href
);
const ACTIVE = "laconic-rules";
const DISABLED = "laconic-disabled";

const ompMessages = [{ role: "custom", customType: ACTIVE }];
let piFallbackCalled = false;
const ompResult = contextMessages({
  buildSessionContext: () => ({ messages: ompMessages }),
  buildContextEntries: () => {
    piFallbackCalled = true;
    throw new Error("Pi fallback must not run when OMP API is available");
  },
});

const piEntries = [{ type: "custom_message", customType: ACTIVE }];
const piResult = contextMessages({
  buildContextEntries: () => piEntries,
});

function isEmptyArrayResult(fn) {
  try {
    const value = fn();
    return Array.isArray(value) && value.length === 0;
  } catch {
    return false;
  }
}

const unsupportedEmpty = isEmptyArrayResult(() => contextMessages({}));
const failedEmpty = isEmptyArrayResult(() =>
  contextMessages({
    buildSessionContext: () => {
      throw new Error("temporary context failure");
    },
  }),
);

const ompOrder = latestMarkerIsActive(
  [
    { role: "custom", customType: ACTIVE },
    { role: "custom", customType: DISABLED },
    { role: "custom", customType: ACTIVE },
  ],
  ACTIVE,
  DISABLED,
);
const piOrder = latestMarkerIsActive(
  [
    { type: "custom_message", customType: ACTIVE },
    { type: "custom_message", customType: DISABLED },
  ],
  ACTIVE,
  DISABLED,
);
const ordinary = latestMarkerIsActive(
  [
    { role: "user", customType: ACTIVE },
    { type: "message", customType: ACTIVE },
  ],
  ACTIVE,
  DISABLED,
);

process.stdout.write(
  JSON.stringify({
    pi_fallback_called: piFallbackCalled,
    omp_same: ompResult === ompMessages,
    pi_same: piResult === piEntries,
    unsupported_empty: unsupportedEmpty,
    failed_empty: failedEmpty,
    omp_order: ompOrder,
    pi_order: piOrder,
    ordinary: ordinary,
  }),
);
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
    for (field, expected, message) in CHECKS {
        if report.get(field) != Some(&Value::Bool(expected)) {
            return Err(message.to_owned());
        }
    }
    Ok(SUCCESS_MESSAGE.to_owned())
}

#[cfg(test)]
mod tests;
