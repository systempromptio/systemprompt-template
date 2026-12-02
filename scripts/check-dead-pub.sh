#!/usr/bin/env bash
# Reports a `pub fn` that no production code names. rustc and clippy judge one
# crate at a time, so a `pub fn` nothing calls compiles clean and dead code
# accumulates; a test that is its only caller keeps it alive for nothing.
#
# Every `pub fn` / `pub(crate) fn` (free or method) in a production source
# under extensions/ or src/ is live when its name appears as a word anywhere
# else in those sources, comments, `use` lines and its own definition
# excepted. Test code (tests/ and any tests/ directory) never counts as a
# caller. Names reached from outside Rust are skipped: a fn under an exporting
# attribute (#[uniffi::export], #[no_mangle], #[tool], #[test] ...) or inside
# an `#[uniffi::export] impl`, and `main`. A same-named fn elsewhere keeps
# both alive: names that collide hide each other's deadness. A test-support
# crate (TEST_SUPPORT) exists for tests, so its fns are not judged.
#
# A deliberate exception goes in <package>/gates/check-dead-pub.allow.
#
#   scripts/check-dead-pub.sh [--self-test]
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib/gate.sh"

if [ "${1:-}" = --self-test ]; then
    gate_tmp
    t="$GATE_TMP/tree"
    gate_plant "$t" extensions/a/Cargo.toml '[package]'
    gate_plant "$t" extensions/a/src/lib.rs 'pub fn live_one() {}' 'pub fn handler() {}' '#[uniffi::export]' 'pub fn exported() {}'
    gate_plant "$t" extensions/a/src/use.rs 'use crate::live_one;' 'fn f() { live_one(); let r = get(handler); }'
    gate_expect pass "called, routed and exported fns" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/src/dead.rs 'pub(crate) fn only_tests_call_me() {}' '// only_tests_call_me in a comment is not a caller'
    gate_plant "$t" tests/unit/src/t.rs 'fn t() { only_tests_call_me(); }'
    gate_plant "$t" extensions/a/tests/it.rs 'fn t() { only_tests_call_me(); }'
    gate_expect fail "a fn only tests call" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/src/dead.rs '#[unsafe(no_mangle)]' '#[expect(' '    unsafe_code,' '    reason = "an FFI entry"' ')]' 'pub extern "C" fn exported_after_a_long_attribute() {}'
    gate_expect pass "an exported fn under a multi-line attribute" env GATE_ROOT="$t" bash "$0"
    gate_self_test_done check-dead-pub
fi

cd "$GATE_ROOT" || exit 2
gate_tmp
gate_files_under extensions src | grep -E '\.rs$' | grep -Ev '(^|/)(tests|target)/|(^|/)build\.rs$' > "$GATE_TMP/files"
TEST_SUPPORT='extensions/ui/crates/ui-tour/' python3 -B - "$GATE_TMP/files" > "$GATE_TMP/hits" <<'PY'
import os, re, sys
from collections import Counter

support = tuple(p for p in os.environ.get("TEST_SUPPORT", "").split() if p)

files = [l.strip() for l in open(sys.argv[1]) if l.strip()]
DEF = re.compile(r"^\s*pub(?:\([a-z]+\))?\s+(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?(?:extern\s+\"[^\"]*\"\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)")
EXPORT = re.compile(r"#\[\s*(?:unsafe\s*\(\s*)?(?:uniffi::export|no_mangle|export_name|tool\b|tool_handler|test\b|tokio::test|wasm_bindgen)")
WORD = re.compile(r"\b[A-Za-z_][A-Za-z0-9_]*\b")
STRING = re.compile(r'"(?:\\.|[^"\\])*"')
uses = Counter()
defs = []
for path in files:
    lines = open(path, encoding="utf-8", errors="replace").read().split("\n")
    attrs, exported_impl, open_attr = [], False, False
    for no, line in enumerate(lines, 1):
        stripped = line.strip()
        if stripped.startswith("//"):
            continue
        if open_attr:
            open_attr = not stripped.endswith("]")
            continue
        if exported_impl and line.startswith("}"):
            exported_impl = False
        if stripped.startswith("#["):
            attrs.append(stripped)
            open_attr = not stripped.endswith("]")
        m = DEF.match(line)
        if m:
            if not path.startswith(support or ("\0",)) and not exported_impl and m.group(1) != "main" and not any(EXPORT.search(a) for a in attrs):
                defs.append((path, no, m.group(1)))
            uses.update(w for w in WORD.findall(line[m.end():].split("//")[0]))
        elif not stripped.startswith(("use ", "pub use ", "pub(crate) use ")):
            uses.update(WORD.findall(STRING.sub('""', line).split("//")[0]))
        if stripped.startswith("impl") or re.match(r"^(pub\s+)?(unsafe\s+)?impl\b", stripped):
            exported_impl = exported_impl or any(EXPORT.search(a) for a in attrs)
        if stripped and not stripped.startswith("#["):
            attrs = []
for path, no, name in defs:
    if uses[name] == 0:
        print(f"{path}:{no}: pub fn {name} has no caller outside tests")
PY
gate_finish check-dead-pub "$GATE_TMP/hits"
