#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
edit=':100644 100644 1234567 89abcde M'

check() {
  local expected=$1 result
  shift
  result=$(printf '%s\0' "$@" | bash docs-only.sh) || result=false
  if [[ $result != "$expected" ]]; then
    printf 'Expected %s for %q\n' "$expected" "$*" >&2
    exit 1
  fi
}

check true "$edit" README.md "$edit" README.zh-CN.md "$edit" docs/rules.md
check true "$edit" LICENSE "$edit" NOTICE "$edit" AGENTS.md "$edit" GEMINI.md "$edit" llms.txt \
  "$edit" .codacy.yaml "$edit" .coderabbit.yaml "$edit" .pr_agent.toml \
  "$edit" .github/assets/banner.svg "$edit" .github/assets/banner-light.svg \
  "$edit" .github/assets/banner-phone.svg "$edit" .github/assets/banner-phone-light.svg \
  "$edit" .github/assets/badges/licence.svg "$edit" .github/assets/badges/slsa.svg \
  "$edit" .github/assets/badges/virustotal.svg
for path in tools/laconic-check/src/main.rs skills/laconic/SKILL.md rules/laconic.md \
  .github/workflows/tests.yml .github/scripts/docs-only.sh docs/other.md $'README.md\nINSTALL.md'; do
  check false "$edit" README.md "$edit" "$path"
done
for change in ':100644 100755 1234567 89abcde M' ':120000 120000 1234567 89abcde M' \
  ':000000 100644 0000000 89abcde A' ':100644 000000 1234567 0000000 D' \
  ':100644 100644 1234567 89abcde R100'; do
  check false "$change" README.md
done
check false "$edit" README.md "$edit"
if bash docs-only.sh </dev/null || printf '%s\0README.md\0broken' "$edit" | bash docs-only.sh; then
  echo 'Empty or truncated diff accepted' >&2
  exit 1
fi
