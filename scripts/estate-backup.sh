#!/usr/bin/env bash
# Estate backup: the irreplaceable state (single-copy knowledge) to the
# NAS borg repo. Weekly via estate-detectors-backup.timer; run by hand
# any time with the same effect.
#
# Sources are the things that would hurt to lose:
#   - clawdius runtime state (fleet/session/chat state)
#   - the competitive-intel repo
#   - the standards canons (registries, engineering-standards)
#   - the opencode config (agent instructions, keys listing - NOT key
#     contents; borg encrypts at rest but keep the blast radius small)
set -uo pipefail

REPO=/mnt/truebackup/borg/clawdius-state
KEY="$HOME/.config/opencode/keys/borg-clawdius-passphrase"

if [ ! -f "$KEY" ]; then
  echo "backup: passphrase key missing at $KEY" >&2
  exit 2
fi
export BORG_PASSPHRASE=$(cat "$KEY")
export BORG_REPO=$REPO

if ! mountpoint -q /mnt/truebackup; then
  echo "backup: /mnt/truebackup not mounted - skipping (NAS unreachable)" >&2
  exit 2
fi

borg create --stats --compression zstd,6 \
  "::estate-$(date +%Y-%m-%d-%H%M)" \
  "$HOME/.local/share/clawdius" \
  "$HOME/dev/src/github.com/WyattAu/competitive-intel" \
  "$HOME/dev/src/github.com/WyattAu/estate-registries" \
  "$HOME/dev/src/github.com/WyattAu/engineering-standards" \
  "$HOME/.config/opencode/AGENTS.md" \
  "$HOME/.config/opencode/instructions" \
  2>&1 | tail -4

# Keep the last 8 weekly archives (two months of history).
borg prune --keep-weekly 8 2>&1 | tail -1
borg list --last 1 2>/dev/null | head -2
