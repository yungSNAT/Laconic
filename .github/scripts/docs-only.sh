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
    INSTALL.md|CONTRIBUTING.md|CHANGELOG.md|SECURITY.md|\
    docs/brief-factcheck.md|docs/checker.md|docs/lint-speed-benchmark.md|docs/pattern-coverage.md|docs/rules.md)
      seen=true ;;
    *) exit 1 ;;
  esac
done
# Reject empty input and an unterminated trailing record.
[[ $seen == true && -z $change ]] && echo true
