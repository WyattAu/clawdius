#!/usr/bin/env bash
# Toolchain canary: does the workspace still build against the SYSTEM
# libs? Run monthly (or after any system upgrade). Expected-red cases
# are recorded in the issue tracker, not re-filed.
#
# 2026-12 incident: Arch shipped OpenSSL 4.1.1 and openssl-sys 0.9.118
# stopped linking (BIO_meth_new unresolved) - discovered mid-session
# while chasing an unrelated test failure.
set -uo pipefail
cd "${1:-.}" || exit 2

echo "toolchain-canary: $(rustc --version) on $(uname -sr)"
echo "openssl: $(openssl version 2>/dev/null || echo 'not found')"

if cargo check -p clawdius-core --tests --quiet 2>/tmp/opencode/canary.err; then
  echo "RESULT: green - workspace links against system libs"
  exit 0
fi

echo "RESULT: RED - workspace no longer links against system libs"
grep -E "undefined symbol|error\[|cannot find" /tmp/opencode/canary.err | sort -u | head -6
KNOWN="OPENSSL_4"
if grep -q "BIO_meth_new\|OPENSSL" /tmp/opencode/canary.err; then
  echo "  matches the known $KNOWN openssl-sys incompatibility - no issue filed"
  exit 1
fi
gh issue create --repo WyattAu/clawdius \
  --title "toolchain canary red: workspace fails against system libs ($(date +%F))" \
  --body "$(head -40 /tmp/opencode/canary.err)" 2>/dev/null | tail -1
exit 1
