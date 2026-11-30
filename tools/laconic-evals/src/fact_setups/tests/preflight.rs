// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! `preflight`: each skill setup calls its skill, and its errors stop it.

use super::*;
use crate::testing::{Recorder, done};

fn write_config(here: &Path, config: &Value) {
    fs::create_dir_all(here).unwrap();
    fs::write(here.join("runners.json"), config.to_string()).unwrap();
}

#[test]
fn preflight_calls_each_skill_setup_and_reports_what_it_called() {
    let dir = tempfile::tempdir().unwrap();
    let here = dir.path();
    write_config(
        here,
        &json!({
            "laconic-prose": {"command": ["claude", "--output-format", "json", "--plugin-dir", "p"]},
            "humanizer": {"command": ["claude", "--plugin-dir", "h"]},
            "no-skill": {"command": ["claude", "--tools", ""]},
        }),
    );
    fs::write(
        here.join("overhead.jsonl"),
        "{\"stage\": \"calibrate\", \"cost_usd\": 1.0}\n",
    )
    .unwrap();
    let recorder = Recorder::new();
    let long = "x".repeat(450);
    let stream = format!(
        "{}\n{{\"type\":\"result\",\"result\":\"{long}\",\"total_cost_usd\":0.25}}\n{{\"type\":\"result\",\"total_cost_usd\":\"0.5\"}}\n",
        r#"{"message": {"content": [{"type": "tool_use", "name": "Skill", "input": {"skill": "laconic-prose"}}]}}"#
    );
    let fake = |command: &[String], input: &Input, timeout: Duration| {
        recorder.record(command, input);
        assert_eq!(timeout, Duration::from_secs(600));
        if command[1] == "--plugin-dir" {
            done(0, "{\"type\":\"result\",\"result\":[1]}\n", "")
        } else {
            done(0, &stream, "")
        }
    };
    let mut printed = Vec::new();
    assert_eq!(preflight(here, &fake, &mut printed), Ok(1));
    let calls = recorder.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(
        calls[0].command,
        strings(&[
            "claude",
            "--output-format",
            "stream-json",
            "--verbose",
            "--plugin-dir",
            "p"
        ])
    );
    let prompt = calls[0].input.as_deref().unwrap_or_default();
    assert!(prompt.starts_with("Rewrite this text for a busy Australian reader."));
    let printed = String::from_utf8(printed).unwrap();
    let first = format!(
        "laconic-prose: wanted laconic-prose, called ['laconic-prose']\n{}\n\n",
        "x".repeat(400)
    );
    assert_eq!(
        printed,
        format!("{first}humanizer: wanted humanizer, called []\n[1]\n\n")
    );
    let overhead = fs::read_to_string(here.join("overhead.jsonl")).unwrap();
    assert!(
        overhead.ends_with("{\"stage\": \"preflight\", \"cost_usd\": 0.75}\n"),
        "{overhead}"
    );
}

#[test]
fn preflight_passes_when_every_setup_calls_its_skill() {
    let dir = tempfile::tempdir().unwrap();
    write_config(
        dir.path(),
        &json!({"caveman": {"command": ["claude", "--plugin-dir", "c"]}}),
    );
    let fake = |_: &[String], _: &Input, _: Duration| {
        done(
            0,
            r#"{"message": {"content": [{"type": "tool_use", "name": "Skill", "input": {"skill": "caveman"}}]}}"#,
            "",
        )
    };
    let mut printed = Vec::new();
    assert_eq!(preflight(dir.path(), &fake, &mut printed), Ok(0));
    assert_eq!(
        String::from_utf8(printed).unwrap(),
        "caveman: wanted caveman, called ['caveman']\n\n\n"
    );
    let mut closed: &mut [u8] = &mut [];
    assert_eq!(
        preflight(dir.path(), &fake, &mut closed),
        Err("failed to write whole buffer".into())
    );
}

#[test]
fn preflight_reads_result_events_whatever_their_spacing_or_key_order() {
    let dir = tempfile::tempdir().unwrap();
    write_config(
        dir.path(),
        &json!({"avoid": {"command": ["claude", "--plugin-dir", "a"]}}),
    );
    let stream = [
        r#"{"message": {"content": [{"type": "tool_use", "name": "Skill", "input": {"skill": "avoid-ai-writing"}}]}}"#,
        "progress text",
        r#"{"subtype": "success", "type": "result", "result": "Done.", "total_cost_usd": 0.5}"#,
        r#"  {"type" : "result", "total_cost_usd": 0.25}"#,
        r#"{"type": "assistant", "result": "not a result"}"#,
    ]
    .join("\n");
    let fake = |_: &[String], _: &Input, _: Duration| done(0, &stream, "");
    let mut printed = Vec::new();
    assert_eq!(preflight(dir.path(), &fake, &mut printed), Ok(0));
    assert_eq!(
        String::from_utf8(printed).unwrap(),
        "avoid: wanted avoid-ai-writing, called ['avoid-ai-writing']\nDone.\n\n"
    );
    let overhead = fs::read_to_string(dir.path().join("overhead.jsonl")).unwrap();
    assert!(
        overhead.ends_with("{\"stage\": \"preflight\", \"cost_usd\": 0.75}\n"),
        "{overhead}"
    );
}

#[test]
fn preflight_rejects_an_unsuccessful_runner_and_records_complete_costs() {
    let dir = tempfile::tempdir().unwrap();
    write_config(
        dir.path(),
        &json!({"avoid": {"command": ["claude", "--plugin-dir", "a"]}}),
    );
    let stream = concat!(
        r#"{"message":{"content":[{"type":"tool_use","name":"Skill","input":{"skill":"avoid-ai-writing"}}]}}"#,
        "\n",
        r#"{"type":"result","total_cost_usd":0.75}"#
    );
    for tail in [b"".as_slice(), b"\n{\"type\":", b"\n{\"result\":\"\xc3"] {
        let partial = |_: &[String], _: &Input, _: Duration| {
            let mut output = done(3, stream, "")?;
            output.stdout.extend_from_slice(tail);
            Ok(output)
        };
        let mut printed = Vec::new();
        assert_eq!(preflight(dir.path(), &partial, &mut printed), Ok(1));
        assert!(
            String::from_utf8(printed)
                .unwrap()
                .contains("avoid: runner exited with status 3")
        );
    }
    let overhead = fs::read_to_string(dir.path().join("overhead.jsonl")).unwrap();
    assert_eq!(overhead.lines().count(), 3);
    assert!(
        overhead
            .lines()
            .all(|line| line.ends_with("\"cost_usd\": 0.75}"))
    );
    let mut closed: &mut [u8] = &mut [];
    let failed = |_: &[String], _: &Input, _: Duration| done(3, stream, "");
    assert_eq!(
        preflight(dir.path(), &failed, &mut closed),
        Err("failed to write whole buffer".into())
    );
    let invalid_success = |_: &[String], _: &Input, _: Duration| {
        let mut output = done(0, stream, "")?;
        output.stdout.extend_from_slice(b"\n{\"result\":\"\xc3");
        Ok(output)
    };
    assert!(preflight(dir.path(), &invalid_success, &mut Vec::new()).is_err());
}

#[test]
fn preflight_fails_a_setup_with_no_known_skill_and_checks_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    write_config(
        dir.path(),
        &json!({
            "mine": {"command": ["claude", "--plugin-dir", "m"]},
            "caveman": {"command": ["claude", "--plugin-dir", "c"]},
        }),
    );
    let recorder = Recorder::new();
    let fake = |command: &[String], input: &Input, _: Duration| {
        recorder.record(command, input);
        done(
            0,
            r#"{"message": {"content": [{"type": "tool_use", "name": "Skill", "input": {"skill": "caveman"}}]}}"#,
            "",
        )
    };
    let mut printed = Vec::new();
    assert_eq!(preflight(dir.path(), &fake, &mut printed), Ok(1));
    // The unknown setup is not run, so it costs nothing.
    assert_eq!(recorder.calls().len(), 1);
    assert_eq!(
        String::from_utf8(printed).unwrap(),
        "mine: no skill is known for this setup\n\ncaveman: wanted caveman, called ['caveman']\n\n\n"
    );
    // A closed output stops it at the unknown setup's line, before any call.
    let mut closed: &mut [u8] = &mut [];
    assert_eq!(
        preflight(dir.path(), &fake, &mut closed),
        Err("failed to write whole buffer".into())
    );
    assert_eq!(recorder.calls().len(), 1);
}

#[test]
fn preflight_errors_stop_it() {
    let dir = tempfile::tempdir().unwrap();
    let here = dir.path();
    let quiet = |_: &[String], _: &Input, _: Duration| done(0, "", "");
    let run = |config: Value, exec: Exec| {
        write_config(here, &config);
        preflight(here, exec, &mut Vec::new())
    };
    assert!(preflight(&here.join("missing"), &quiet, &mut Vec::new()).is_err());
    assert!(run(json!([]), &quiet).is_err());
    assert!(run(json!({"a": {}}), &quiet).is_err());
    assert!(run(json!({"a": {"command": "x"}}), &quiet).is_err());
    let gone =
        |_: &[String], _: &Input, _: Duration| -> Result<Output, Failure> { Err(Failure::Timeout) };
    assert!(
        run(
            json!({"avoid": {"command": ["claude", "--plugin-dir"]}}),
            &gone
        )
        .is_err()
    );
    let garbled = |_: &[String], _: &Input, _: Duration| -> Result<Output, Failure> {
        Ok(Output {
            code: 0,
            stdout: vec![0xff],
            stderr: Vec::new(),
        })
    };
    assert!(
        run(
            json!({"avoid": {"command": ["claude", "--plugin-dir"]}}),
            &garbled
        )
        .is_err()
    );
    let bad_stream = |_: &[String], _: &Input, _: Duration| done(0, "{broken", "");
    assert!(
        run(
            json!({"avoid": {"command": ["claude", "--plugin-dir"]}}),
            &bad_stream
        )
        .is_err()
    );
    let bad_result =
        |_: &[String], _: &Input, _: Duration| done(0, "{\"type\":\"result\", broken", "");
    assert!(
        run(
            json!({"avoid": {"command": ["claude", "--plugin-dir"]}}),
            &bad_result
        )
        .is_err()
    );
    let bad_cost = |_: &[String], _: &Input, _: Duration| {
        done(0, "{\"type\":\"result\",\"total_cost_usd\":\"x\"}", "")
    };
    assert!(
        run(
            json!({"avoid": {"command": ["claude", "--plugin-dir"]}}),
            &bad_cost
        )
        .is_err()
    );
    fs::create_dir_all(here.join("overhead.jsonl")).unwrap();
    assert!(run(json!({}), &quiet).is_err());
}
