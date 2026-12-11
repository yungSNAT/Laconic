# Matched-rule prose lint speed and footprint benchmark

On 12 December 2026, `laconic-check` 0.9.0 was benchmarked head to head on Linux x86-64 against
[Vale](https://github.com/errata-ai/vale) v3.30.0 running Laconic's own generated `vale/Laconic`
rule pack across all 65 Markdown files tracked in this repository (2,191,083 bytes). `laconic-check`
won every pre-registered scored row: 21.1x smaller binary, 13.8x faster cold `--version`, 8.1x
faster corpus lint and 90.0x lower peak RSS during linting.

## Results

| Metric | `laconic-check` 0.9.0 | Vale v3.30.0 (`vale/Laconic`) | Ratio (Vale / Laconic) |
| --- | ---: | ---: | ---: |
| Installed binary size (bytes) | 1,499,960 | 31,711,392 | 21.1x |
| Cold `--version`, median (range), ms | 6.612 (5.651 to 6.844) | 91.510 (79.462 to 97.366) | 13.8x |
| Cold `--version`, peak RSS median, KiB | 1,672 | 29,284 | 17.5x |
| 65-file matched-rule lint, warm median (range), ms | 1,195.915 (1,179.922 to 1,215.692) | 9,716.942 (9,662.779 to 9,918.258) | 8.1x |
| 65-file matched-rule lint, peak RSS median, KiB | 2,976 | 267,952 | 90.0x |

## Method

- **Machine:** Linux x86-64 (AMD Ryzen 7 4800H, 16 threads, 30.75 GiB RAM, CachyOS Linux 7.3.8). Load average was `2.25 3.83 5.19` before timing and `2.86 3.68 5.04` afterwards.
- **Versions and checksums:**
  - `laconic-check` 0.9.0 (`laconic-check-x86_64-unknown-linux-musl.tar.gz`, archive SHA-256 verified against the release `.sha256` file; extracted binary `1,499,960` bytes).
  - Vale v3.30.0 (`vale_3.30.0_Linux_64-bit.tar.gz`, extracted binary `31,711,392` bytes).
- **Matched rules:** `laconic-check` ran with `--warn --only closer,date,double-quotes,em-dash,hyphen,latin,number-word,residue,reveal-question,stacked-hedge,staged-contrast,stock-phrase,symbol-space,time,us-spelling,word-choice`, matching the 17 YAML rule files in `vale/Laconic` (where `us-spelling.yml` and `us-spelling-ize.yml` split `us-spelling`). Both tools were verified before timing on positive and negative control files to confirm matched-rule detection and zero findings on clean Australian English prose.
- **Corpus:** all 65 git-tracked `.md` files in this repository at the timed checkout (`2,191,083` bytes total).
- **Isolation and timing:** each trial ran inside an offline network namespace (`unshare -n`) under a fresh C `vfork` + `wait4` supervisor so `ru_maxrss` never carried peaks across runs. Cold `--version` ran 5 interleaved trials per tool with the Linux page cache dropped (`sync; echo 3 > /proc/sys/vm/drop_caches`) before each trial. Corpus lint discarded 1 warm-up run per tool, then ran 5 interleaved trials per tool.
- **Pre-registered manifest SHA-256:** `ee84431c00353073711a858d8f36d5c31182a958add77e4e2f7873f4a1f8a3ba`.

## Caveats

- Vale is a general-purpose prose linter supporting custom YAML styles across many formats; `laconic-check` is purpose-built in Rust for this rule set.
- Both tools ran in non-failing report mode (`--warn` and `--no-exit`) over the same 65 file paths.
- Comparisons are published only when `laconic-check` wins every pre-registered scored row. Existing self-timed `lint-speed` and qualitative comparison records remain unchanged.
