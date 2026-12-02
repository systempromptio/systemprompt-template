#!/usr/bin/env bash
# One lint table for every workspace. [workspace.lints] is read per workspace,
# so each workspace in scripts/workspaces.txt carries its own copy of the
# root's [workspace.lints.clippy] and [workspace.lints.rust]; this fails when a
# copy differs from the root's, when a member manifest does not inherit it
# (`[lints] workspace = true`), or when the workspaces that build on the UI
# toolchain (extensions/ui, extensions/harness, extensions/harness/tests)
# declare different rust-versions. A test workspace (tests, a */tests
# workspace) may differ in the panicking lints alone: unwrap_used, expect_used
# and panic.
#
#   scripts/check-lint-tables.sh [--self-test]
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib/gate.sh"

if [ "${1:-}" = --self-test ]; then
    gate_tmp
    t="$GATE_TMP/tree"
    table=('[workspace.lints.clippy]' 'all = { level = "deny", priority = -1 }' 'unwrap_used = "deny"' '[workspace.lints.rust]' 'unsafe_code = "deny"')
    gate_plant "$t" scripts/workspaces.txt '.' 'tests' 'extensions/ui'
    gate_plant "$t" Cargo.toml '[workspace]' 'members = ["a"]' "${table[@]}"
    gate_plant "$t" a/Cargo.toml '[package]' 'name = "a"' '[lints]' 'workspace = true'
    gate_plant "$t" tests/Cargo.toml '[workspace]' 'members = []' '[workspace.lints.clippy]' 'all = { level = "deny", priority = -1 }' 'unwrap_used = "allow"' '[workspace.lints.rust]' 'unsafe_code = "deny"'
    gate_plant "$t" extensions/ui/Cargo.toml '[workspace]' 'members = ["crates/b"]' '[workspace.package]' 'rust-version = "1.99"' "${table[@]}"
    gate_plant "$t" extensions/ui/crates/b/Cargo.toml '[package]' 'name = "b"' '[lints]' 'workspace = true'
    gate_expect pass "identical tables, a test relaxation" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/ui/crates/b/Cargo.toml '[package]' 'name = "b"'
    gate_expect fail "a member that does not inherit the table" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/ui/crates/b/Cargo.toml '[package]' 'name = "b"' '[lints]' 'workspace = true'
    gate_plant "$t" extensions/ui/Cargo.toml '[workspace]' 'members = ["crates/b"]' '[workspace.lints.clippy]' 'all = { level = "deny", priority = -1 }' '[workspace.lints.rust]' 'unsafe_code = "deny"'
    gate_expect fail "a copy missing a lint" env GATE_ROOT="$t" bash "$0"
    gate_self_test_done check-lint-tables
fi

cd "$GATE_ROOT" || exit 2
python3 -B - <<'PY'
import glob, os, re, sys

RELAXABLE = {"unwrap_used", "expect_used", "panic"}
UI_TOOLCHAIN = ("extensions/ui", "extensions/harness", "extensions/harness/tests")
workspaces = [l.strip() for l in open("scripts/workspaces.txt") if l.strip() and not l.lstrip().startswith("#")]

def load(path):
    """{section: {key: raw value}}: the subset of TOML a manifest's lint tables use."""
    doc, section, pending = {}, "", None
    for raw in open(path, encoding="utf-8"):
        line = re.sub(r"\s+#.*$", "", raw.strip()) if not raw.strip().startswith("#") else ""
        if pending is not None:
            pending[1].append(line)
            if "]" in line:
                doc.setdefault(section, {})[pending[0]] = " ".join(pending[1])
                pending = None
            continue
        if not line:
            continue
        header = re.match(r"^\[([^\[\]]+)\]$", line)
        if header:
            section = header.group(1).strip()
            doc.setdefault(section, {})
            continue
        key, sep, value = line.partition("=")
        if not sep:
            continue
        key, value = key.strip(), value.strip()
        if value.startswith("[") and "]" not in value:
            pending = (key, [value])
            continue
        doc.setdefault(section, {})[key] = re.sub(r"\s+", " ", value)
    return doc

def tables(doc):
    return {kind: doc.get(f"workspace.lints.{kind}", {}) for kind in ("clippy", "rust")}

problems = []
root = tables(load("Cargo.toml"))
versions = {}
for ws in workspaces:
    manifest = os.path.join(ws, "Cargo.toml")
    if not os.path.isfile(manifest):
        problems.append(f"{ws}: no Cargo.toml (scripts/workspaces.txt names it)")
        continue
    doc = load(manifest)
    test_ws = ws == "tests" or ws.endswith("/tests")
    for kind, want in root.items():
        have = tables(doc)[kind]
        for lint in sorted(set(want) | set(have)):
            if want.get(lint) == have.get(lint) or (test_ws and lint in RELAXABLE and lint in have):
                continue
            problems.append(f"{manifest}: [workspace.lints.{kind}] {lint} = {have.get(lint, '(missing)')!r}, root has {want.get(lint, '(missing)')!r}")
    members = []
    for pattern in re.findall(r'"([^"]+)"', doc.get("workspace", {}).get("members", "")):
        members += sorted(glob.glob(os.path.join(ws, pattern)))
    for member in members:
        mpath = os.path.join(member, "Cargo.toml")
        if not os.path.isfile(mpath):
            continue
        mdoc = load(mpath)
        if "package" in mdoc and mdoc.get("lints", {}).get("workspace") != "true":
            problems.append(f"{mpath}: does not inherit the workspace lint table ([lints] workspace = true)")
    if ws in UI_TOOLCHAIN:
        versions[ws] = doc.get("workspace.package", {}).get("rust-version")
if len(set(versions.values())) > 1:
    problems.append("rust-version differs across the UI-toolchain workspaces: " + ", ".join(f"{k}={v}" for k, v in versions.items()))
if problems:
    print("check-lint-tables: the workspaces' lint tables drift from the root's:")
    print("\n".join("  " + p for p in problems))
    sys.exit(1)
print(f"check-lint-tables: OK ({len(workspaces)} workspaces)")
PY
