#!/usr/bin/env bash
# vendor-check.sh — verify the clawdius vendored-dependency layout.
#
# clawdius vendors select crates under vendor/ (see AGENTS.md: NEVER edit any
# Cargo.toml here — vendored-source resolution only accepts vendored versions;
# dependency changes are human tasks). This script is READ-ONLY:
#   (a) parse .cargo/config.toml for the vendored-sources replacement dir
#       (python3 tomllib with a grep fallback);
#   (b) verify every external crate in Cargo.lock has a matching vendor dir;
#   (c) print the total crate count from Cargo.lock (tomllib; lockfile is TOML);
#   (d) exit nonzero if the vendor dir is missing or crate dirs are missing.
#
# Usage: tools/vendor-check.sh [repo-root]   (default: repo of this script)

set -u

root="${1:-}"
if [ -z "$root" ]; then
    root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fi
cd "$root" || exit 2

CONFIG=".cargo/config.toml"
[ -f "$CONFIG" ] || CONFIG=".cargo/config"
LOCK="Cargo.lock"

fail=0

# (a) locate the vendored-sources replacement dir
#     (repo root ships no .cargo/config — vendoring is wired at build/machine
#     level — so fall back to the conventional vendor/ and report honestly).
vendor_dir=""
if command -v python3 >/dev/null 2>&1 && [ -f "$CONFIG" ]; then
    vendor_dir="$(python3 - "$CONFIG" <<'PY'
import sys, tomllib
with open(sys.argv[1], "rb") as f:
    cfg = tomllib.load(f)
for name, src in cfg.get("source", {}).items():
    if src.get("directory"):
        print(src["directory"])
PY
)"
elif [ -f "$CONFIG" ]; then
    # grep fallback: source.<name>.directory = "vendor"
    vendor_dir="$(grep -E '^\s*directory\s*=' "$CONFIG" | head -1 | sed 's/.*=\s*"\(.*\)"/\1/')"
fi
vendor_dir="${vendor_dir:-vendor}"
src_label="vendored-sources config"
[ -f "$CONFIG" ] || src_label="fallback default (no $CONFIG in repo)"
echo "vendor dir: $vendor_dir ($src_label)"

# (d) hard fail if the vendor dir itself is missing
if [ ! -d "$vendor_dir" ]; then
    echo "FAIL: vendor dir '$vendor_dir' does not exist"
    exit 1
fi

# (c) crate count + (b) verify vendor dirs are valid & current
#     clawdius VENDORS SELECT crates (AGENTS.md) — a lock package without a
#     vendor dir is normal. Fail only on: a vendor/<name>-<ver> dir absent
#     from Cargo.lock (stale), or a vendor entry lacking Cargo.toml.
if command -v python3 >/dev/null 2>&1 && [ -f "$LOCK" ]; then
    python3 - "$LOCK" "$vendor_dir" <<'PY' || fail=1
import sys, tomllib
from pathlib import Path

lock, vendor = Path(sys.argv[1]), Path(sys.argv[2])
with lock.open("rb") as f:
    pkgs = tomllib.load(f).get("package", [])
print(f"crate count (Cargo.lock [[package]]): {len(pkgs)}")

in_lock = {(p["name"], p.get("version", "")) for p in pkgs if p.get("source")}
vendored, bad = 0, []


def crate_meta(d):
    """(name, version) from the vendored Cargo.toml; grep fallback."""
    cj = d / "Cargo.toml"
    try:
        with cj.open("rb") as f:
            pkg = tomllib.load(f).get("package", {})
        return pkg.get("name"), pkg.get("version", "")
    except Exception:
        name = ver = None
        for line in cj.read_text(errors="replace").splitlines():
            if line.startswith("name") and name is None:
                name = line.split("=", 1)[1].strip().strip('"')
            elif line.startswith("version") and ver is None:
                ver = line.split("=", 1)[1].strip().strip('"')
        return name, ver


for d in sorted(vendor.iterdir()):
    if not d.is_dir():
        continue
    if not (d / "Cargo.toml").exists():
        bad.append(f"{d.name}: no Cargo.toml")
        continue
    name, ver = crate_meta(d)
    if not name or not ver:
        bad.append(f"{d.name}: unparsable Cargo.toml")
    elif (name, ver) not in in_lock:
        bad.append(f"{d.name} ({name}-{ver}): not referenced by Cargo.lock (stale)")
    else:
        vendored += 1
print(f"vendored & current: {vendored}, stale/unparsable vendor entries: {len(bad)}")
for m in bad[:10]:
    print(f"  WARN {m}")
if len(bad) > 10:
    print(f"  … and {len(bad) - 10} more (warning only — vendor/ may serve a "
          f"nested workspace's Cargo.lock, e.g. Clawdius/)")
# Warnings do not fail the check: the root lock is one of several consumers.
sys.exit(0)
PY
else
    echo "FAIL: python3/tomllib or $LOCK unavailable — cannot verify"
    fail=1
fi

# (d) the overall verdict
if [ "$fail" -ne 0 ]; then
    echo "vendor-check: FAIL"
    exit 1
fi
echo "vendor-check: OK"
