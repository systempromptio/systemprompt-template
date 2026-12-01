#!/usr/bin/env bash
# One type per concept. Two rules over the production sources under
# extensions/ and src/ (tests/ directories are not scanned):
#
#   name   a pub / pub(crate) struct or enum name defined twice in one crate.
#          Within a crate the module path is all that tells them apart, and a
#          `use` puts both in one namespace; across crates the crate name does.
#   shape  two structs, in any crates, with the same set of named fields and
#          types (three fields or more): the same value written twice, which a
#          From between them would only copy across. Make it one type.
#
# A deliberate collision carries `// lint-ok: duplicate-type` and a reason on
# the line above its definition; a listed file is
# <package>/gates/check-duplicate-types.allow.
#
#   scripts/check-duplicate-types.sh [--self-test]
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib/gate.sh"

if [ "${1:-}" = --self-test ]; then
    gate_tmp
    t="$GATE_TMP/tree"
    gate_plant "$t" extensions/a/Cargo.toml '[package]'
    gate_plant "$t" extensions/b/Cargo.toml '[package]'
    gate_plant "$t" extensions/a/src/x.rs 'pub struct Event { pub id: String, pub at: i64, pub kind: Kind }'
    gate_plant "$t" extensions/b/src/y.rs 'pub struct Event {' '    pub id: Uuid,' '}'
    gate_expect pass "one name per crate, distinct shapes" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/src/z.rs 'pub(crate) enum Event { A }'
    gate_expect fail "a name twice in one crate" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/src/z.rs '// lint-ok: duplicate-type the wire spelling' 'pub(crate) enum Event { A }'
    gate_expect pass "an annotated collision" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/b/src/row.rs 'pub struct EventRow {' '    pub kind: Kind,' '    #[serde(default)]' '    pub id: String,' '    pub at: i64,' '}'
    gate_expect fail "the same field shape under another name" env GATE_ROOT="$t" bash "$0"
    gate_self_test_done check-duplicate-types
fi

cd "$GATE_ROOT" || exit 2
gate_tmp
gate_files_under extensions src | grep -E '\.rs$|(^|/)Cargo\.toml$' | grep -Ev '(^|/)(tests|target)/' > "$GATE_TMP/files"
python3 -B - "$GATE_TMP/files" > "$GATE_TMP/hits" <<'PY'
import os, re, sys
from collections import defaultdict

files = [l.strip() for l in open(sys.argv[1]) if l.strip()]
crates = {os.path.dirname(f) or "." for f in files if f.endswith("Cargo.toml")}

def crate_of(path):
    d = os.path.dirname(path)
    while d and d not in crates:
        d = os.path.dirname(d)
    return d or "."

DEF = re.compile(r"^\s*pub(?:\([a-z]+(?:\s+[a-z:]+)?\))?\s+(struct|enum)\s+([A-Za-z0-9_]+)")
FIELD = re.compile(r"(?:pub(?:\([^)]*\))?\s+)?([a-z_][a-z0-9_]*)\s*:\s*(.+)")
names = defaultdict(list)
shapes = defaultdict(list)
for path in files:
    if not path.endswith(".rs"):
        continue
    text = open(path, encoding="utf-8", errors="replace").read()
    lines = text.split("\n")
    for i, line in enumerate(lines):
        m = DEF.match(line)
        if not m or (i and "lint-ok: duplicate-type" in lines[i - 1]):
            continue
        kind, name = m.groups()
        names[(crate_of(path), name)].append(f"{path}:{i + 1}")
        if kind != "struct":
            continue
        start = text.find("\n".join(lines[: i + 1]))
        body_at = text.find("{", sum(len(l) + 1 for l in lines[:i]))
        semi = text.find(";", sum(len(l) + 1 for l in lines[:i]))
        if body_at < 0 or (0 <= semi < body_at):
            continue
        depth, j = 0, body_at
        while j < len(text):
            depth += {"{": 1, "}": -1}.get(text[j], 0)
            if depth == 0:
                break
            j += 1
        body = re.sub(r"//[^\n]*|#\[[^\]]*\]", "", text[body_at + 1 : j])
        fields, depth, cur = [], 0, ""
        for ch in body:
            if ch in "<([{":
                depth += 1
            elif ch in ">)]}":
                depth -= 1
            if ch == "," and depth == 0:
                fields.append(cur)
                cur = ""
            else:
                cur += ch
        fields.append(cur)
        shape = []
        for f in fields:
            fm = FIELD.match(" ".join(f.split()))
            if fm:
                shape.append((fm.group(1), fm.group(2).replace(" ", "")))
        if len(shape) >= 3:
            shapes[tuple(sorted(shape))].append((path, i + 1, name))
for (crate, name), sites in sorted(names.items()):
    if len(sites) > 1:
        for site in sites:
            print(f"{site}: name {name} is defined {len(sites)} times in {crate}")
for shape, sites in shapes.items():
    if len(sites) > 1:
        others = ", ".join(n for _, _, n in sites)
        for path, line, name in sites:
            print(f"{path}:{line}: shape {name} has the same {len(shape)} fields as: {others}")
PY
gate_finish check-duplicate-types "$GATE_TMP/hits"
