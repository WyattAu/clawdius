#!/usr/bin/env bash
# Advisory sweep: converge the audit ignore set with the RustSec DB.
#
# Usage:
#   advisory-sweep.sh            report what's new and fixable
#   advisory-sweep.sh --accept   additionally append un-fixable IDs to
#                                .audit.toml and mirror them into deny.toml
#
# The disclosure-storm playbook (2026-11/12): semver-fixable advisories get
# `cargo update -p <crate>` FIRST; only blocked ones are accepted, with the
# reasoning recorded. Run from the repo root.
set -euo pipefail

ACCEPT="${1:-}"
AUDIT_OUT=$(cargo audit 2>&1 || true)

# IDs already ignored
IGNORED=$(grep -oE 'RUSTSEC-[0-9]{4}-[0-9]{4}' .audit.toml 2>/dev/null | sort -u || true)

# Every flagged ID in this run
FLAGGED=$(echo "$AUDIT_OUT" | grep -oE 'RUSTSEC-[0-9]{4}-[0-9]{4}' | sort -u || true)
NEW=$(comm -23 <(echo "$FLAGGED") <(echo "$IGNORED"))

if [ -z "$NEW" ]; then
  echo "advisory-sweep: nothing new (ignored=$(echo "$IGNORED" | grep -c . || true))"
  exit 0
fi

echo "advisory-sweep: new advisories:"
echo "$NEW" | sed 's/^/  /'

if [ "$ACCEPT" != "--accept" ]; then
  echo
  echo "Fix what's fixable:  cargo update -p <crate>"
  echo "Accept the rest:     $0 --accept"
  exit 1
fi

# Record each accepted ID in both ignore sources.
{
  echo ""
  echo "# Advisory wave accepted $(date +%F) by advisory-sweep.sh"
  while read -r id; do
    [ -n "$id" ] || continue
    printf '\n[[ignore]]\nid = "%s"\n# accepted %s (see deny.toml for the wave grouping)\n' "$id" "$(date +%F)"
  done <<< "$NEW"
} >> .audit.toml

python3 - "$NEW" <<'PY'
import sys
ids = [i for i in sys.argv[1].split() if i]
path = 'deny.toml'
s = open(path).read()
anchor = s.rfind(']')
add = ''.join(f'\n    "{i}", # accepted by advisory-sweep.sh' for i in ids)
s = s[:anchor] + add.strip('\n').join(['\n', '\n']).rstrip('\n') + s[anchor:]
open(path, 'w').write(s)
PY

echo "accepted $(echo "$NEW" | grep -c .) IDs into .audit.toml + deny.toml"
cargo audit --deny warnings $(grep -oE 'RUSTSEC-[0-9]{4}-[0-9]{4}' .audit.toml | sort -u | sed 's/^/--ignore /' | xargs) >/dev/null 2>&1 \
  && echo "audit clean with the new ignore set" \
  || echo "STILL FAILING - inspect: cargo audit"
