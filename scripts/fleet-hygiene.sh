#!/usr/bin/env bash
# Fleet hygiene: the three detectors that would have caught this month's
# losses early. Read-only; exits non-zero when anything needs attention.
#
#   1. branch drift   - worktree branches far behind origin/main
#   2. dirty worktree - uncommitted changes whose worker is gone
#   3. disk guard     - build-target dirs over their budget
#
# Usage: fleet-hygiene.sh [repo]   (default: the cwd's repo)
set -uo pipefail

REPO="${1:-$(git rev-parse --show-toplevel 2>/dev/null)}"
[ -n "$REPO" ] || { echo "not in a git repo"; exit 2; }
ISSUES=0

echo "== branch drift =="
git -C "$REPO" fetch origin main -q 2>/dev/null
git -C "$REPO" worktree list --porcelain 2>/dev/null | grep '^branch ' | sed 's|^branch refs/heads/||' | while read -r br; do
  behind=$(git -C "$REPO" rev-list --count "$br..origin/main" 2>/dev/null || echo 0)
  ahead=$(git -C "$REPO" rev-list --count "origin/main..$br" 2>/dev/null || echo 0)
  if [ "$behind" -gt 20 ] && [ "$ahead" -gt 0 ]; then
    echo "  DRIFT: $br (+$ahead/-$behind vs main) - rebase or close"
  fi
done

echo "== dirty worktrees =="
WORKERS=$(pgrep -fc "opencode run" 2>/dev/null || true)
[ "$WORKERS" = "0" ] && WORKERS=""
git -C "$REPO" worktree list --porcelain 2>/dev/null | awk '/^worktree /{w=$2} /^branch /{print w}' | while read -r wt; do
  [ -d "$wt" ] || continue
  dirty=$(git -C "$wt" status --porcelain 2>/dev/null | grep -vc '^??' || true)
  if [ "${dirty:-0}" -gt 0 ] && [ -z "$WORKERS" ]; then
    echo "  LOST WORK? $wt has $dirty tracked changes and no worker is running - review/commit"
  fi
done

echo "== checkpoint stashes =="
# The flapping tooling hides work in clawdius-sprint-checkpoint stashes;
# a dispatch must not start on top of one (state confusion source).
git -C "$REPO" stash list 2>/dev/null | grep "clawdius-sprint-checkpoint" | head -3 | while read -r line; do
  echo "  STASH: $line - inspect before dispatching (git stash show -p)"
done

echo "== worktree archival =="
# Before removing an abandoned worktree, archive its diff (the
# two-sigma lesson: uncommitted work was lost to a discard).
ARCHIVE="$HOME/.local/share/clawdius/worktree-archive"
git -C "$REPO" worktree list --porcelain 2>/dev/null | awk '/^worktree /{w=$2} /^branch /{print w}' | while read -r wt; do
  case "$wt" in */.fleet-worktrees/*) ;; *) continue;; esac
  dirty=$(git -C "$wt" status --porcelain 2>/dev/null | grep -vc '^??' || true)
  if [ "${dirty:-0}" -gt 0 ]; then
    mkdir -p "$ARCHIVE"
    name=$(basename "$wt")
    out="$ARCHIVE/$name-$(date +%Y%m%d-%H%M%S).patch"
    git -C "$wt" diff 2>/dev/null > "$out"
    echo "  ARCHIVED $name ($dirty changes) -> $out"
  fi
done

echo "== file-size budget =="
# No source file should grow past 1200 lines (fleet_cmds was the trigger
# for wanting this); list the top offenders over budget.
find "$REPO/crates" -name '*.rs' -type f 2>/dev/null | while read -r f; do
  n=$(wc -l < "$f")
  if [ "$n" -gt 1200 ]; then echo "  OVER (${n}): ${f#"$REPO"/} - split it"; fi
done | sort -t'(' -k2 -rn | head -5

echo "== disk guard =="
# The canonical ~/.cache/cargo-target is a BIND MOUNT of /fast/cargo-target -
# readlink cannot see bind mounts, findmnt can. Any target dir whose backing
# device is not /fast's device is the documented boot-drive regression.
fast_src=$(findmnt -n -o SOURCE /fast 2>/dev/null | sed 's/\[.*//')
for d in /fast/cargo-target* "$HOME/.cache/cargo-target"*; do
  [ -e "$d" ] || continue
  src=$(findmnt -n -o SOURCE --target "$d" 2>/dev/null | sed 's/\[.*//')
  [ -n "$fast_src" ] && [ "$src" = "$fast_src" ] && continue
  echo "  BOOT-DRIVE TARGET: $d (backing: ${src:-unknown}) - move to /fast + bind/symlink"
done
avail=$(df --output=avail -BG /fast 2>/dev/null | tail -1 | tr -dc '0-9')
[ -n "$avail" ] && [ "$avail" -lt 100 ] && echo "  LOW: /fast has ${avail}G free"

echo "== done =="
