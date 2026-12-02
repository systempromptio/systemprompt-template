#!/usr/bin/env bash
# Every .rs file under a package's src/ or tests/ is compiled: some target root
# (src/lib.rs, src/main.rs, src/bin/*, build.rs, tests/*.rs, tests/*/main.rs,
# benches/*, examples/*, or a [lib]/[[bin]]/[[test]]/[[bench]]/[[example]]
# path in its Cargo.toml) reaches it through a chain of mod declarations
# (#[path] honoured, inline modules descended). A file nothing reaches is dead
# code no compiler and no other gate looks at; with autotests = false, a
# tests/*.rs no [[test]] names is one. A deliberate exception (a fixture read
# as data) goes in <package>/gates/check-orphan-sources.allow.
#
#   scripts/check-orphan-sources.sh [--self-test]
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib/gate.sh"

if [ "${1:-}" = --self-test ]; then
    gate_tmp
    t="$GATE_TMP/tree"
    gate_plant "$t" a/Cargo.toml '[package]' 'name = "a"'
    gate_plant "$t" a/src/lib.rs 'mod used;' '#[path = "elsewhere/p.rs"] mod pathed;' 'mod outer {' '    mod inner;' '}' '// mod commented;'
    gate_plant "$t" a/src/used.rs 'mod child;'
    gate_plant "$t" a/src/used/child.rs ''
    gate_plant "$t" a/src/elsewhere/p.rs ''
    gate_plant "$t" a/src/outer/inner.rs ''
    gate_plant "$t" a/src/bin/tool.rs 'fn main() {}'
    gate_plant "$t" a/tests/it.rs 'mod common;'
    gate_plant "$t" a/tests/common/mod.rs ''
    gate_plant "$t" a/tests/suite/main.rs 'mod case;'
    gate_plant "$t" a/tests/suite/case.rs ''
    gate_expect pass "every file reached" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" a/src/commented.rs ''
    gate_expect fail "a src file only a comment names" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" a/gates/check-orphan-sources.allow 'src/commented.rs'
    gate_expect pass "an allowlisted orphan" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" a/tests/stray/helper.rs ''
    gate_expect fail "a tests file no target reaches" env GATE_ROOT="$t" bash "$0"
    rm -rf "$t/a/tests/stray" "$t/a/tests/suite" "$t/a/gates" "$t/a/src/commented.rs"
    gate_plant "$t" a/Cargo.toml '[package]' 'name = "a"' 'autotests = false' '' '[[test]]' 'name = "it"' 'path = "tests/it.rs"'
    gate_expect pass "autotests = false with the target named" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" a/tests/unnamed.rs ''
    gate_expect fail "autotests = false leaves an unnamed test target orphaned" env GATE_ROOT="$t" bash "$0"
    gate_self_test_done check-orphan-sources
fi

cd "$GATE_ROOT" || exit 2
gate_tmp
gate_files_under '*' | grep -Ev '(^|/)target/' | grep -E '\.rs$|(^|/)Cargo\.toml$' | python3 -B -c '
import os, re, sys

files = [l.strip() for l in sys.stdin if l.strip()]
rs = {f for f in files if f.endswith(".rs")}
packages = []
for m in (f for f in files if f.endswith("Cargo.toml")):
    text = open(m, encoding="utf-8", errors="replace").read()
    if re.search(r"(?m)^\[package\]", text):
        packages.append((os.path.dirname(m), text))
pkg_dirs = sorted((d for d, _ in packages), key=len, reverse=True)

def owner(path):
    for d in pkg_dirs:
        if d == "" or path.startswith(d + "/"):
            return d
    return None

def join(d, p):
    return os.path.normpath(os.path.join(d, p))

def roots(d, text):
    out = set()
    def flag(key):
        m = re.search(r"(?m)^\s*" + key + r"\s*=\s*(true|false)", text)
        return m is None or m.group(1) == "true"
    for section in re.split(r"(?m)^(?=\[)", text):
        head = re.match(r"\[\[?([a-z]+)\]?\]", section)
        if head and head.group(1) in ("lib", "bin", "test", "bench", "example"):
            p = re.search(r"(?m)^\s*path\s*=\s*\"([^\"]+)\"", section)
            if p:
                out.add(join(d, p.group(1)))
    for f in ("src/lib.rs", "src/main.rs", "build.rs"):
        out.add(join(d, f))
    pre = (d + "/") if d else ""
    def auto(sub, key):
        if not flag(key):
            return
        for f in rs:
            if not f.startswith(pre + sub + "/"):
                continue
            rest = f[len(pre + sub) + 1:].split("/")
            if len(rest) == 1 or (len(rest) == 2 and rest[1] == "main.rs"):
                out.add(f)
    auto("src/bin", "autobins")
    auto("tests", "autotests")
    auto("benches", "autobenches")
    auto("examples", "autoexamples")
    return {r for r in out if r in rs}

STRIP = re.compile(r"//[^\n]*|/\*.*?\*/|r(#*)\"(?:.|\n)*?\"\1|\"(?:\\.|[^\"\\])*\"|\x27(?:\\.|[^\x27\\])\x27", re.S)
TOKEN = re.compile(r"#\s*\[\s*path\s*=\s*\"([^\"]+)\"\s*\]|\bmod\s+(r#)?([A-Za-z_][A-Za-z0-9_]*)\s*([;{])|[{}]")
PATH_ATTR = re.compile(r"#\s*\[\s*path\s*=\s*(\"[^\"]+\")\s*\]")
INCLUDE = re.compile(r"\binclude(?:_str)?!\s*\(\s*\"([^\"]+)\"")

def children(path, is_root):
    raw = open(path, encoding="utf-8", errors="replace").read()
    here = os.path.dirname(path)
    found = {join(here, p) for p in INCLUDE.findall(raw)}
    keep = {}
    def protect(m):
        keep[len(keep)] = m.group(0)
        return "@PATH%d@" % (len(keep) - 1)
    src = PATH_ATTR.sub(protect, raw)
    src = STRIP.sub(" ", src)
    src = re.sub(r"@PATH(\d+)@", lambda m: keep[int(m.group(1))], src)
    stem = os.path.splitext(os.path.basename(path))[0]
    base = here if is_root or stem == "mod" else os.path.join(here, stem)
    stack, pending = [], None
    for m in TOKEN.finditer(src):
        tok = m.group(0)
        if m.group(1):
            pending = m.group(1)
            continue
        if tok == "{":
            stack.append(None)
            continue
        if tok == "}":
            if stack:
                stack.pop()
            continue
        name, kind = m.group(3), m.group(4)
        inline = [s for s in stack if s]
        d = os.path.join(base, *inline)
        if kind == "{":
            stack.append(pending if pending else name)
            pending = None
            continue
        if pending:
            found.add(join(d if inline else here, pending))
        else:
            for cand in (os.path.join(d, name + ".rs"), os.path.join(d, name, "mod.rs")):
                cand = os.path.normpath(cand)
                if cand in rs:
                    found.add(cand)
                    break
        pending = None
    return found

reached = set()
for d, text in packages:
    queue = [(r, True) for r in roots(d, text)]
    while queue:
        f, is_root = queue.pop()
        if f in reached or f not in rs:
            continue
        reached.add(f)
        queue.extend((c, False) for c in children(f, is_root))

for f in sorted(rs - reached):
    d = owner(f)
    if d is None:
        continue
    rel = f[len(d) + 1:] if d else f
    if rel.startswith(("src/", "tests/")):
        print(f"{f}: no mod declaration reaches this file (delete it, or declare it)")
' > "$GATE_TMP/hits"
gate_finish check-orphan-sources "$GATE_TMP/hits"
