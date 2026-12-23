#!/usr/bin/env bash
# Intel digest: a Telegram-sized summary of recent competitive-intel
# changes (new companies, grade changes, README edits) for the last N days.
#
# Usage: intel-digest.sh [days]   (default 7)
set -uo pipefail
INTEL="${INTEL_REPO:-$HOME/dev/src/github.com/WyattAu/competitive-intel}"
DAYS="${1:-7}"
cd "$INTEL" 2>/dev/null || { echo "intel repo not found at $INTEL"; exit 2; }

echo "Competitive intel - last ${DAYS}d"
echo
added=$(git log --since="$DAYS days ago" --diff-filter=A --name-only --pretty=format: -- companies/ 2>/dev/null | grep -E '^companies/[^/]+/' | cut -d/ -f2 | sort -u | head -10)
[ -n "$added" ] && { echo "New/updated company dirs:"; echo "$added" | sed 's/^/  - /'; }
grade=$(git log --since="$DAYS days ago" -p -- companies/*/code-quality-system.md 2>/dev/null | grep -E '^\+GRADE:' | sort -u | head -8)
[ -n "$grade" ] && { echo "Grade changes:"; echo "$grade" | sed 's/^/  /'; }
n_commits=$(git rev-list --count --since="$DAYS days ago" HEAD 2>/dev/null || echo 0)
echo
echo "$n_commits commits - https://github.com/WyattAu/competitive-intel"
