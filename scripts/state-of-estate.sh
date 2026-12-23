#!/usr/bin/env bash
# State-of-the-estate: one generated document from git history + the
# registries (run quarterly; output reviewed and pasted into docs/).
set -uo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null)" || exit 2
SINCE="${1:-90 days ago}"

echo "# State of the estate ($(date +%F) - last ${SINCE})"
echo
echo "## Throughput"
echo "- commits: $(git rev-list --count --since="$SINCE" HEAD 2>/dev/null || echo 0)"
echo "- merges:  $(git log --merges --oneline --since="$SINCE" 2>/dev/null | wc -l)"
echo
echo "## Merged PRs (from merge commits)"
git log --merges --since="$SINCE" --pretty='- %s' 2>/dev/null | head -40
echo
echo "## Area touch counts"
git log --since="$SINCE" --name-only --pretty=format: 2>/dev/null \
  | grep -E '^crates/' | cut -d/ -f2 | sort | uniq -c | sort -rn | head -12 \
  | awk '{printf "- %-24s %s files\n", $2, $1}'
echo
echo "## Advisories accepted (audit ignores added in window)"
git log --since="$SINCE" -p -- .audit.toml 2>/dev/null | grep -E '^\+id = ' | sort -u | head -20
