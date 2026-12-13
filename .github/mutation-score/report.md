# Mutation score (text diffs)

Measured locally on 2026-12-13 UTC at [24bc074d08863fbccace0cdb36fb9045b7f5f657](https://github.com/yungSNAT/Laconic/commit/24bc074d08863fbccace0cdb36fb9045b7f5f657) · [tools/laconic-check/src/diff.rs](https://github.com/yungSNAT/Laconic/blob/24bc074d08863fbccace0cdb36fb9045b7f5f657/tools/laconic-check/src/diff.rs).

**85.1%** from 115 caught, 19 missed and 1 timed out. Excluded for compilation errors in the mutated source · 1.

Selected tests passed in both the clean run and the baseline · 24.

| Mutation | Outcome |
| --- | --- |
| `src/diff.rs:32:5: replace report -> Report with Default::default()` | Unviable |
| `src/diff.rs:46:25: replace && with \|\| in report` | CaughtMutant |
| `src/diff.rs:61:33: replace && with \|\| in report` | MissedMutant |
| `src/diff.rs:61:16: delete ! in report` | CaughtMutant |
| `src/diff.rs:61:36: delete ! in report` | CaughtMutant |
| `src/diff.rs:78:20: replace += with -= in report` | CaughtMutant |
| `src/diff.rs:78:20: replace += with *= in report` | CaughtMutant |
| `src/diff.rs:84:59: delete ! in report` | CaughtMutant |
| `src/diff.rs:94:24: replace + with - in report` | CaughtMutant |
| `src/diff.rs:94:24: replace + with * in report` | CaughtMutant |
| `src/diff.rs:103:5: replace labels -> impl Iterator<Item = String> with ::std::iter::empty()` | CaughtMutant |
| `src/diff.rs:103:5: replace labels -> impl Iterator<Item = String> with ::std::iter::once(String::new())` | CaughtMutant |
| `src/diff.rs:103:5: replace labels -> impl Iterator<Item = String> with ::std::iter::once("xyzzy".into())` | CaughtMutant |
| `src/diff.rs:110:5: replace one_line -> String with String::new()` | CaughtMutant |
| `src/diff.rs:110:5: replace one_line -> String with "xyzzy".into()` | CaughtMutant |
| `src/diff.rs:115:5: replace key -> &str with ""` | CaughtMutant |
| `src/diff.rs:115:5: replace key -> &str with "xyzzy"` | CaughtMutant |
| `src/diff.rs:115:52: replace \|\| with && in key` | MissedMutant |
| `src/diff.rs:124:5: replace hunks -> Vec<Hunk> with vec![]` | CaughtMutant |
| `src/diff.rs:124:5: replace hunks -> Vec<Hunk> with vec![Default::default()]` | CaughtMutant |
| `src/diff.rs:124:54: replace == with != in hunks` | CaughtMutant |
| `src/diff.rs:129:32: replace == with != in hunks` | CaughtMutant |
| `src/diff.rs:131:27: replace - with + in hunks` | CaughtMutant |
| `src/diff.rs:131:27: replace - with / in hunks` | CaughtMutant |
| `src/diff.rs:131:43: replace - with + in hunks` | CaughtMutant |
| `src/diff.rs:131:43: replace - with / in hunks` | CaughtMutant |
| `src/diff.rs:135:25: replace + with - in hunks` | CaughtMutant |
| `src/diff.rs:135:25: replace + with * in hunks` | CaughtMutant |
| `src/diff.rs:135:35: replace + with - in hunks` | CaughtMutant |
| `src/diff.rs:135:35: replace + with * in hunks` | CaughtMutant |
| `src/diff.rs:136:19: replace != with == in hunks` | CaughtMutant |
| `src/diff.rs:139:21: replace + with - in hunks` | CaughtMutant |
| `src/diff.rs:139:21: replace + with * in hunks` | CaughtMutant |
| `src/diff.rs:139:28: replace + with - in hunks` | CaughtMutant |
| `src/diff.rs:139:28: replace + with * in hunks` | CaughtMutant |
| `src/diff.rs:141:15: replace != with == in hunks` | CaughtMutant |
| `src/diff.rs:150:5: replace matches -> Vec<(usize, usize)> with vec![]` | CaughtMutant |
| `src/diff.rs:150:5: replace matches -> Vec<(usize, usize)> with vec![(0, 0)]` | CaughtMutant |
| `src/diff.rs:150:5: replace matches -> Vec<(usize, usize)> with vec![(0, 1)]` | CaughtMutant |
| `src/diff.rs:150:5: replace matches -> Vec<(usize, usize)> with vec![(1, 0)]` | CaughtMutant |
| `src/diff.rs:150:5: replace matches -> Vec<(usize, usize)> with vec![(1, 1)]` | CaughtMutant |
| `src/diff.rs:151:19: replace + with - in matches` | CaughtMutant |
| `src/diff.rs:151:19: replace + with * in matches` | MissedMutant |
| `src/diff.rs:152:34: replace + with - in matches` | CaughtMutant |
| `src/diff.rs:152:34: replace + with * in matches` | MissedMutant |
| `src/diff.rs:152:28: replace + with - in matches` | CaughtMutant |
| `src/diff.rs:152:28: replace + with * in matches` | CaughtMutant |
| `src/diff.rs:158:19: delete - in matches` | CaughtMutant |
| `src/diff.rs:159:36: replace \|\| with && in matches` | CaughtMutant |
| `src/diff.rs:159:30: replace == with != in matches` | CaughtMutant |
| `src/diff.rs:159:33: delete - in matches` | CaughtMutant |
| `src/diff.rs:159:47: replace && with \|\| in matches` | CaughtMutant |
| `src/diff.rs:159:42: replace != with == in matches` | CaughtMutant |
| `src/diff.rs:159:63: replace < with == in matches` | CaughtMutant |
| `src/diff.rs:159:63: replace < with > in matches` | CaughtMutant |
| `src/diff.rs:159:63: replace < with <= in matches` | CaughtMutant |
| `src/diff.rs:159:57: replace - with + in matches` | CaughtMutant |
| `src/diff.rs:159:57: replace - with / in matches` | MissedMutant |
| `src/diff.rs:159:72: replace + with - in matches` | CaughtMutant |
| `src/diff.rs:159:72: replace + with * in matches` | MissedMutant |
| `src/diff.rs:160:24: replace + with - in matches` | CaughtMutant |
| `src/diff.rs:160:24: replace + with * in matches` | CaughtMutant |
| `src/diff.rs:162:30: replace + with - in matches` | CaughtMutant |
| `src/diff.rs:162:30: replace + with * in matches` | CaughtMutant |
| `src/diff.rs:162:24: replace - with + in matches` | CaughtMutant |
| `src/diff.rs:162:24: replace - with / in matches` | CaughtMutant |
| `src/diff.rs:164:38: replace && with \|\| in matches` | CaughtMutant |
| `src/diff.rs:164:25: replace && with \|\| in matches` | CaughtMutant |
| `src/diff.rs:164:21: replace < with == in matches` | CaughtMutant |
| `src/diff.rs:164:21: replace < with > in matches` | CaughtMutant |
| `src/diff.rs:164:21: replace < with <= in matches` | CaughtMutant |
| `src/diff.rs:164:34: replace < with == in matches` | CaughtMutant |
| `src/diff.rs:164:34: replace < with > in matches` | CaughtMutant |
| `src/diff.rs:164:34: replace < with <= in matches` | CaughtMutant |
| `src/diff.rs:164:30: replace - with + in matches` | CaughtMutant |
| `src/diff.rs:164:30: replace - with / in matches` | CaughtMutant |
| `src/diff.rs:164:55: replace == with != in matches` | CaughtMutant |
| `src/diff.rs:164:63: replace - with + in matches` | CaughtMutant |
| `src/diff.rs:164:63: replace - with / in matches` | CaughtMutant |
| `src/diff.rs:165:19: replace += with -= in matches` | CaughtMutant |
| `src/diff.rs:165:19: replace += with *= in matches` | Timeout |
| `src/diff.rs:168:23: replace && with \|\| in matches` | CaughtMutant |
| `src/diff.rs:168:18: replace >= with < in matches` | CaughtMutant |
| `src/diff.rs:168:32: replace >= with < in matches` | CaughtMutant |
| `src/diff.rs:168:28: replace - with + in matches` | CaughtMutant |
| `src/diff.rs:168:28: replace - with / in matches` | CaughtMutant |
| `src/diff.rs:180:19: replace - with + in matches` | CaughtMutant |
| `src/diff.rs:180:19: replace - with / in matches` | CaughtMutant |
| `src/diff.rs:181:37: replace == with != in matches` | CaughtMutant |
| `src/diff.rs:183:27: replace \|\| with && in matches` | CaughtMutant |
| `src/diff.rs:183:21: replace == with != in matches` | CaughtMutant |
| `src/diff.rs:183:24: delete - in matches` | CaughtMutant |
| `src/diff.rs:183:38: replace && with \|\| in matches` | MissedMutant |
| `src/diff.rs:183:33: replace != with == in matches` | CaughtMutant |
| `src/diff.rs:183:59: replace < with == in matches` | CaughtMutant |
| `src/diff.rs:183:59: replace < with > in matches` | CaughtMutant |
| `src/diff.rs:183:59: replace < with <= in matches` | MissedMutant |
| `src/diff.rs:183:53: replace - with + in matches` | CaughtMutant |
| `src/diff.rs:183:53: replace - with / in matches` | MissedMutant |
| `src/diff.rs:183:73: replace + with - in matches` | CaughtMutant |
| `src/diff.rs:183:73: replace + with * in matches` | CaughtMutant |
| `src/diff.rs:184:34: replace + with - in matches` | CaughtMutant |
| `src/diff.rs:184:34: replace + with * in matches` | CaughtMutant |
| `src/diff.rs:185:21: replace - with + in matches` | CaughtMutant |
| `src/diff.rs:185:21: replace - with / in matches` | CaughtMutant |
| `src/diff.rs:185:26: replace + with - in matches` | CaughtMutant |
| `src/diff.rs:185:26: replace + with * in matches` | CaughtMutant |
| `src/diff.rs:185:49: replace + with - in matches` | MissedMutant |
| `src/diff.rs:185:49: replace + with * in matches` | MissedMutant |
| `src/diff.rs:185:39: replace - with + in matches` | CaughtMutant |
| `src/diff.rs:185:39: replace - with / in matches` | CaughtMutant |
| `src/diff.rs:185:44: replace + with - in matches` | CaughtMutant |
| `src/diff.rs:185:44: replace + with * in matches` | CaughtMutant |
| `src/diff.rs:187:34: replace - with + in matches` | CaughtMutant |
| `src/diff.rs:187:34: replace - with / in matches` | CaughtMutant |
| `src/diff.rs:188:21: replace - with + in matches` | CaughtMutant |
| `src/diff.rs:188:21: replace - with / in matches` | CaughtMutant |
| `src/diff.rs:188:26: replace - with + in matches` | CaughtMutant |
| `src/diff.rs:188:26: replace - with / in matches` | CaughtMutant |
| `src/diff.rs:188:35: replace + with - in matches` | MissedMutant |
| `src/diff.rs:188:35: replace + with * in matches` | MissedMutant |
| `src/diff.rs:188:43: replace - with + in matches` | MissedMutant |
| `src/diff.rs:188:43: replace - with / in matches` | CaughtMutant |
| `src/diff.rs:188:48: replace - with + in matches` | MissedMutant |
| `src/diff.rs:188:48: replace - with / in matches` | MissedMutant |
| `src/diff.rs:190:22: replace && with \|\| in matches` | MissedMutant |
| `src/diff.rs:190:17: replace > with == in matches` | CaughtMutant |
| `src/diff.rs:190:17: replace > with < in matches` | CaughtMutant |
| `src/diff.rs:190:17: replace > with >= in matches` | MissedMutant |
| `src/diff.rs:190:27: replace > with == in matches` | CaughtMutant |
| `src/diff.rs:190:27: replace > with < in matches` | CaughtMutant |
| `src/diff.rs:190:27: replace > with >= in matches` | MissedMutant |
| `src/diff.rs:191:25: replace - with + in matches` | CaughtMutant |
| `src/diff.rs:191:25: replace - with / in matches` | CaughtMutant |
| `src/diff.rs:191:32: replace - with + in matches` | CaughtMutant |
| `src/diff.rs:191:32: replace - with / in matches` | CaughtMutant |

Rust mutation score v1 uses 100 × caught / (caught + missed + timed out), rounded down to one decimal place. No viable mutants gives N/A. Only the named production file is in scope. No extra exclusions.

## Reproduce the measurement

Use a disposable checkout of the measured commit on Linux x86-64 with Rust 1.100.0 and cargo-mutants 27.1.0. The run used default features and offline dependencies. The command temporarily changes the selected source file.

~~~sh
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_TERM_COLOR=never RUST_TEST_THREADS=1 CARGO_PROFILE_TEST_OPT_LEVEL=1
cd tools/laconic-check
cargo test --locked -p laconic-check --test=diff_cli
cargo mutants --no-config --no-shuffle --package laconic-check --file src/diff.rs --cargo-arg=--locked --cargo-arg=--test=diff_cli --in-place --timeout 90
~~~

## Updates

This is the last verified result for the scope above. To refresh it, run the manual mutation workflow on the default branch, check the evidence and submit the report and badge together for review. A failed run leaves the last verified result in place.
