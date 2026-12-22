#!/usr/bin/env bash
# clawdius doctor: the estate's health in one command.
#
# Every check is a failure mode this estate has actually hit:
#   - toolchain pin drift (stable vs 1.96 rustfmt disagreement)
#   - OpenSSL 4 vs openssl-sys (local linking break)
#   - target-dir regression (real dir on the boot drive)
#   - gateway adapter silently down (the multi-day outage)
#   - canon lease contention (two sessions, one repo)
#   - disk pressure (/fast and /home)
#   - stale backups (the irreplaceable state)
#
# Read-only. Exit 0 = all green, 1 = warnings, 2 = failures.
set -uo pipefail
FAIL=0; WARN=0

ok()   { printf '  ok    %s\n' "$1"; }
warn() { printf '  WARN  %s\n' "$1"; WARN=1; }
bad()  { printf '  FAIL  %s\n' "$1"; FAIL=1; }

echo "== toolchain =="
if rustup run 1.96 rustc --version >/dev/null 2>&1; then ok "1.96 toolchain present"; else warn "1.96 toolchain missing (rustup toolchain install 1.96)"; fi

echo "== openssl =="
if openssl version 2>/dev/null | grep -q '^OpenSSL 4'; then
  warn "system OpenSSL is 4.x - openssl-sys may fail to link locally (verify on hosting01)"
else
  ok "system OpenSSL $(openssl version 2>/dev/null | awk '{print $2}')"
fi

echo "== cargo target dirs =="
fast_src=$(findmnt -n -o SOURCE /fast 2>/dev/null | sed 's/\[.*//')
for d in "$HOME/.cache/cargo-target"* /fast/cargo-target*; do
  [ -e "$d" ] || continue
  src=$(findmnt -n -o SOURCE --target "$d" 2>/dev/null | sed 's/\[.*//')
  if [ -n "$fast_src" ] && [ "$src" = "$fast_src" ]; then ok "$(basename "$d") on /fast"
  else warn "$(basename "$d") backs onto the boot drive (${src:-?})"; fi
done

echo "== gateway =="
if systemctl --user is-active --quiet clawdius-gateway; then
  if ss -tn state established 2>/dev/null | grep -q '149.154.166'; then ok "gateway active + telegram connected"
  else bad "gateway active but NO telegram connection (adapter down)"; fi
else
  warn "gateway inactive"
fi
if systemctl --user is-active --quiet clawdius-gateway-watchdog.timer; then ok "watchdog timer armed"; else warn "watchdog timer not armed"; fi

echo "== canon leases =="
for repo in engineering-standards chezmoi; do
  st=$(repo-lease status "$repo" 2>&1 | tail -1)
  case "$st" in LIVE*) warn "$repo leased by another session";; *) ok "$repo free";; esac
done

echo "== disk =="
for mp in /fast /home; do
  use=$(df --output=pcent "$mp" 2>/dev/null | tail -1 | tr -dc '0-9')
  [ -n "$use" ] || continue
  if [ "$use" -ge 90 ]; then bad "$mp at ${use}%"
  elif [ "$use" -ge 80 ]; then warn "$mp at ${use}%"
  else ok "$mp at ${use}%"; fi
done

echo "== backup =="
repo=/mnt/truebackup/borg/clawdius-state
if [ -d "$repo/data" ]; then
  last=$(BORG_REPO=$repo BORG_PASSPHRASE=$(cat "$HOME/.config/opencode/keys/borg-clawdius-passphrase" 2>/dev/null) borg list --last 1 --format '{time}' 2>/dev/null | head -1)
  if [ -n "$last" ]; then
    age=$(( ( $(date +%s) - $(date -d "$last" +%s 2>/dev/null || echo 0) ) / 86400 ))
    [ "$age" -le 14 ] && ok "last backup ${age}d old" || warn "last backup ${age}d old (weekly timer should keep <=14)"
  else warn "borg repo exists but no archives list (passphrase? borg health?)"; fi
else
  warn "backup repo missing at $repo"
fi

echo
if [ "$FAIL" = 1 ]; then echo "doctor: FAILURES present"; exit 2; fi
if [ "$WARN" = 1 ]; then echo "doctor: warnings only"; exit 1; fi
echo "doctor: all green"
