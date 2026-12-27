#!/usr/bin/env bash
# Input is git diff --raw --no-renames -z. Only ordinary edits to existing guides
# may skip the extra platforms. Linux still checks the text and its examples.
set -euo pipefail

seen=false
while IFS= read -r -d '' change; do
  [[ $change == ':100644 100644 '*" M" ]] || exit 1
  IFS= read -r -d '' path || exit 1
  case "$path" in
    README.md|README.es.md|README.ja.md|README.ko.md|README.zh-CN.md|\
    INSTALL.md|CONTRIBUTING.md|CHANGELOG.md|SECURITY.md|AGENTS.md|GEMINI.md|llms.txt|\
    LICENSE|NOTICE|.codacy.yaml|.coderabbit.yaml|.pr_agent.toml|\
    .github/assets/banner.svg|.github/assets/banner-light.svg|\
    .github/assets/banner-phone.svg|.github/assets/banner-phone-light.svg|\
    .github/assets/badges/licence.svg|.github/assets/badges/slsa.svg|.github/assets/badges/virustotal.svg|\
    docs/brief-factcheck.md|docs/checker.md|docs/lint-speed-benchmark.md|docs/pattern-coverage.md|docs/rules.md)
      seen=true ;;
    *) exit 1 ;;
  esac
done
# Reject empty input and an unterminated trailing record.
[[ $seen == true && -z $change ]] && echo true
