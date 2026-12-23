#!/usr/bin/env bash
# Auto-CHANGELOG: generate a Keep-a-Changelog section from conventional
# commits since the last tag (feat/fix/perf/docs/refactor/chore).
#
# Usage: auto-changelog.sh [since-ref]   (default: latest tag)
# Prints the section to stdout - review, then paste/append to CHANGELOG.md.
set -uo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null)" || exit 2
SINCE="${1:-$(git describe --tags --abbrev=0 2>/dev/null || echo "")}"
RANGE=${SINCE:+$SINCE..}HEAD

echo "## Unreleased"
for group in "Added:^feat" "Fixed:^fix" "Performance:^perf" "Changed:^(refactor|docs|chore|style|test|ops|ci|security)"; do
  title=${group%%:*}; pat=${group#*:}
  lines=$(git log --oneline "$RANGE" 2>/dev/null | grep -iE " $pat(\(|:|!)" | sed 's/^[a-f0-9]* /- /' | head -20)
  [ -n "$lines" ] && printf '\n### %s\n%s\n' "$title" "$lines"
done
