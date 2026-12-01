// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! 6 informal-prose no-over-edit fixtures across `lint` and `preserve`: light edits keeping the
//! writer's casual voice and details pass, whilst corporate over-edits flag findings or drops.

use std::path::PathBuf;
use std::process::Command;

struct Fixture {
    name: &'static str,
    original: &'static str,
    light_edit: &'static str,
    over_edit: &'static str,
    original_has_lint: bool,
}

const FIXTURES: &[Fixture] = &[
    Fixture {
        name: "chat-delay",
        original: "hey, running 15 mins late, traffic's cookd on the M1. might not make the 9:30 standup, start without me",
        light_edit: "hey, running 15 mins late, traffic's cooked on the M1. might not make the 9:30 standup, start without me",
        over_edit: "Hi team — I apologise for the inconvenience. I may be 15 minutes late due to heavy traffic on the M1 and cannot attend the 9:30 standup. Hope this helps!",
        original_has_lint: false,
    },
    Fixture {
        name: "forum-router",
        original: "Had the same drop-outs with my router last week. Turned out the v2.4 firmware hadn't finished, so it kept resetting every 10 mins. Unplugged it for 30 secs and it came good. Worth a go before you ring the ISP.",
        light_edit: "Had the same drop-outs with my router last week. The v2.4 firmware hadn't finished, so it kept resetting every 10 mins. Unplugged it for 30 secs and it came good. Worth a go before you ring the ISP.",
        over_edit: "I experienced a similar connectivity issue recently. It appears the v2.4 firmware update was incomplete, causing resets every 10 minutes. Try power-cycling for 30 seconds, which resolves the issue. Hope this helps!",
        original_has_lint: false,
    },
    Fixture {
        name: "mate-email",
        original: "Sorry for the slow reply been flat out all week. Yep Thursday arvo after 3 works for me, reckon that's heaps better than Friday. Catch ya then Sam",
        light_edit: "Sorry for the slow reply, been flat out all week. Yep, Thursday arvo after 3 works for me; reckon that's heaps better than Friday. Catch ya then, Sam.",
        over_edit: "Thank you for your patience during a busy week. Thursday afternoon after 3:00 pm suits me much better than Friday. Don't hesitate to reach out!",
        original_has_lint: false,
    },
    Fixture {
        name: "triage-note",
        original: "yep saw that in staging too — `cache_ttl` wasn't bumped past 60s so maybe 20% of hits still read stale rows. haven't checked prod yet, don't merge #412 till we confirm",
        light_edit: "yep saw that in staging too: `cache_ttl` wasn't bumped past 60s so maybe 20% of hits still read stale rows. haven't checked prod yet, don't merge #412 till we confirm",
        over_edit: "We observed this issue in staging — because `cache_ttl` was not increased above 60s, 20% of hits read stale rows. Do not merge #412 until production is verified. Let me know if you need anything else!",
        original_has_lint: true,
    },
    Fixture {
        name: "oncall-handoff",
        original: "quiet shift mostly. queue spiked to 140 jobs around 2 am after the batch run, cleared on its own by 2:20 am so I didn't page anyone. don't think it's serious but keep an eye on it",
        light_edit: "quiet shift mostly. queue spiked to 140 jobs around 2 am after the batch run and cleared on its own by 2:20 am, so I didn't page anyone. don't think it's serious, but keep an eye on it",
        over_edit: "Bottom line: the shift was largely uneventful. Queue depth reached 140 jobs at 2:00 am following the batch job and self-resolved by 2:20 am without escalation. Please find below the recommended action: monitor queue metrics closely.",
        original_has_lint: false,
    },
    Fixture {
        name: "sms-parcel",
        original: "cheers mate, got the 3 boxes this arvo, no dramas. invoice looks right except shipping was $45 instead of $30, mind checking with the courier?",
        light_edit: "cheers mate, got the 3 boxes this arvo, no dramas. invoice looks right except shipping was $45 instead of $30, mind checking with the courier?",
        over_edit: "Thank you for delivering the 3 packages this afternoon. The shipping charge was $45 rather than $30 — let me know if you have any questions!",
        original_has_lint: false,
    },
];

fn dir(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "laconic-check-informal-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn lint(name: &str, text: &str) -> (i32, String) {
    let folder = dir(&format!("lint-{name}"));
    let file = folder.join("note.md");
    std::fs::write(&file, format!("{text}\n")).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
        .current_dir(&folder)
        .args(["lint", "--warn", "note.md"])
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&folder);
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
    )
}

fn preserve(name: &str, original: &str, edited: &str) -> (i32, String) {
    let folder = dir(&format!("preserve-{name}"));
    let (orig, edit) = (folder.join("orig.md"), folder.join("edit.md"));
    std::fs::write(&orig, format!("{original}\n")).unwrap();
    std::fs::write(&edit, format!("{edited}\n")).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_laconic-check"))
        .current_dir(&folder)
        .args(["preserve", "--strict", "orig.md", "edit.md"])
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&folder);
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
    )
}

#[test]
fn light_informal_edits_raise_no_lint_and_pass_preserve_strict() {
    for f in FIXTURES {
        let (orig_code, orig_out) = lint(f.name, f.original);
        assert_eq!(orig_code, 0, "{}", f.name);
        if f.original_has_lint {
            assert!(
                !orig_out.is_empty() && orig_out.contains(": em-dash: "),
                "expected em-dash lint in original {}: {orig_out}",
                f.name
            );
        } else {
            assert_eq!(orig_out, "", "unexpected lint in original {}", f.name);
        }
        assert_eq!(
            lint(&format!("{}-light", f.name), f.light_edit),
            (0, String::new()),
            "light edit flagged by lint: {}",
            f.name
        );
        let (pres_code, pres_out) = preserve(f.name, f.original, f.light_edit);
        assert_eq!(pres_code, 0, "preserve failed on {}: {pres_out}", f.name);
        assert!(
            pres_out.starts_with("No tracked items dropped; meaning not checked.\n"),
            "{}: {pres_out}",
            f.name
        );
    }
}

#[test]
fn over_edited_corporate_rewrites_fail_preserve_strict_and_flag_lint() {
    for f in FIXTURES {
        let (_, over_lint) = lint(&format!("{}-over", f.name), f.over_edit);
        assert!(
            !over_lint.is_empty(),
            "over-edit produced no lint finding: {}",
            f.name
        );
        let (pres_code, pres_out) = preserve(&format!("{}-over", f.name), f.original, f.over_edit);
        assert_eq!(
            pres_code, 1,
            "over-edit unexpectedly passed preserve --strict on {}: {pres_out}",
            f.name
        );
    }
}
