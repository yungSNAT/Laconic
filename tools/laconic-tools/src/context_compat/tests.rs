// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use super::*;
use crate::pi_check::TempDir;
use crate::root;
use serde_json::json;
use std::fs;

const VIOLATION_CASES: [(&str, bool, &str); 8] = [
    (
        "pi_fallback_called",
        true,
        "Pi fallback must not run when OMP API is available",
    ),
    (
        "omp_same",
        false,
        "OMP session-context messages were not returned",
    ),
    ("pi_same", false, "Pi context entries were not returned"),
    (
        "unsupported_empty",
        false,
        "Unsupported session managers must fail open",
    ),
    ("failed_empty", false, "Context failures must fail open"),
    ("omp_order", false, "OMP marker ordering was not preserved"),
    ("pi_order", true, "Pi marker ordering was not preserved"),
    (
        "ordinary",
        true,
        "Ordinary messages must not activate the rules",
    ),
];

fn node() -> PathBuf {
    crate::pi_check::which("node").expect("node is required on PATH")
}

fn passing_report() -> Value {
    json!({
        "pi_fallback_called": false,
        "omp_same": true,
        "pi_same": true,
        "unsupported_empty": true,
        "failed_empty": true,
        "omp_order": true,
        "pi_order": false,
        "ordinary": false,
    })
}

fn assert_mutation_fails(
    dir: &TempDir,
    source: &str,
    name: &str,
    from: &str,
    to: &str,
    expected: &str,
) {
    let mutated = source.replace(from, to);
    assert_ne!(mutated, source, "mutation {name} did not change source");
    let path = dir.0.join(format!("{name}.ts"));
    fs::write(&path, mutated).unwrap();
    assert_eq!(
        run_with_node(&node(), &path),
        Err(expected.to_owned()),
        "{name}"
    );
}

#[test]
fn repository_context_compat_checks_pass() {
    assert_eq!(run(&root()), Ok(SUCCESS_MESSAGE.to_owned()));
}

#[test]
fn missing_node_executable_is_reported() {
    assert_eq!(
        run_with_lookup(&root(), None),
        Err("node executable is not available".to_owned())
    );
}

#[test]
fn missing_module_and_unstartable_runtime_are_reported() {
    let dir = TempDir::new("laconic-compat-").unwrap();
    let missing_module = dir.0.join("missing.ts");
    assert!(
        run_with_node(&node(), &missing_module)
            .unwrap_err()
            .starts_with("cannot read")
    );

    let missing_runtime = dir.0.join("no-such-node");
    let err = run_with_node(&missing_runtime, &root().join(MODULE)).unwrap_err();
    assert!(err.starts_with("cannot start"), "{err}");
}

#[test]
fn probe_runtime_and_json_failures_are_reported() {
    let dir = TempDir::new("laconic-compat-").unwrap();
    let broken = dir.0.join("broken.ts");
    fs::write(&broken, "export function contextMessages( { syntax error").unwrap();
    let err = run_with_node(&node(), &broken).unwrap_err();
    assert!(
        err.starts_with("context compatibility probe failed with"),
        "{err}"
    );

    let noisy = dir.0.join("noisy.ts");
    fs::write(
        &noisy,
        "export function contextMessages() { console.log('not-json'); return []; }\n\
         export function latestMarkerIsActive() { return false; }\n",
    )
    .unwrap();
    let err = run_with_node(&node(), &noisy).unwrap_err();
    assert!(
        err.starts_with("context compatibility probe wrote invalid JSON"),
        "{err}"
    );
}

#[test]
fn verify_report_rejects_each_contract_violation_with_its_message() {
    assert_eq!(
        verify_report(&passing_report()),
        Ok(SUCCESS_MESSAGE.to_owned())
    );
    for (field, bad_value, expected_message) in VIOLATION_CASES {
        let mut report = passing_report();
        report[field] = Value::Bool(bad_value);
        assert_eq!(
            verify_report(&report),
            Err(expected_message.to_owned()),
            "{field}"
        );

        let mut missing = passing_report();
        missing.as_object_mut().unwrap().remove(field);
        assert_eq!(
            verify_report(&missing),
            Err(expected_message.to_owned()),
            "missing {field}"
        );
    }
}

#[test]
fn broken_context_messages_modules_fail_end_to_end() {
    let dir = TempDir::new("laconic-compat-").unwrap();
    let source = crate::lf(&fs::read_to_string(root().join(MODULE)).unwrap());
    let omp_branch = "if (typeof compatible.buildSessionContext === \"function\") {\n      const messages = compatible.buildSessionContext().messages;\n      return Array.isArray(messages) ? messages : [];\n    }";
    let pi_first = format!(
        "if (typeof compatible.buildContextEntries === \"function\") {{\n      const entries = compatible.buildContextEntries();\n      return Array.isArray(entries) ? entries : [];\n    }}\n    {omp_branch}"
    );
    for (name, from, to, expected) in [
        (
            "calls-pi-fallback",
            omp_branch,
            pi_first.as_str(),
            "Pi fallback must not run when OMP API is available",
        ),
        (
            "copies-omp-messages",
            "return Array.isArray(messages) ? messages : [];",
            "return Array.isArray(messages) ? [...messages] : [];",
            "OMP session-context messages were not returned",
        ),
        (
            "copies-pi-entries",
            "return Array.isArray(entries) ? entries : [];",
            "return Array.isArray(entries) ? [...entries] : [];",
            "Pi context entries were not returned",
        ),
        (
            "unsupported-non-empty",
            "  return [];\n}",
            "  return [{ role: \"custom\" }];\n}",
            "Unsupported session managers must fail open",
        ),
        (
            "failure-throws",
            "} catch {\n    return [];\n  }",
            "} catch (e) {\n    throw e;\n  }",
            "Context failures must fail open",
        ),
    ] {
        assert_mutation_fails(&dir, &source, name, from, to, expected);
    }
}

#[test]
fn broken_marker_ordering_modules_fail_end_to_end() {
    let dir = TempDir::new("laconic-compat-").unwrap();
    let source = crate::lf(&fs::read_to_string(root().join(MODULE)).unwrap());
    for (name, from, to, expected) in [
        (
            "omp-order-broken",
            "active = true;",
            "active = false;",
            "OMP marker ordering was not preserved",
        ),
        (
            "pi-order-broken",
            "active = false;\n    }",
            "active = true;\n    }",
            "Pi marker ordering was not preserved",
        ),
        (
            "ordinary-activates",
            "if (message.role !== \"custom\" && message.type !== \"custom_message\") {\n      continue;\n    }",
            "",
            "Ordinary messages must not activate the rules",
        ),
    ] {
        assert_mutation_fails(&dir, &source, name, from, to, expected);
    }
}
