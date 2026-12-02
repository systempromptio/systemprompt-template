#!/usr/bin/env bash
# Library code reports errors as thiserror enums and logs through tracing
# (core CLAUDE.md § Rust Standards: errors, logging). In a crate with a
# src/lib.rs, every source under src/ except main.rs and bin/ is library code,
# and fails on:
#
#   anyhow     any use of the anyhow crate (anyhow is for binaries and tests)
#   print      println!, eprintln!, print!, eprint! or dbg!
#
# Comment lines are skipped; tests/ and target/ directories are not scanned.
# A deliberate exception goes in <package>/gates/check-library-bans.allow.
#
#   scripts/check-library-bans.sh [--self-test]
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib/gate.sh"

if [ "${1:-}" = --self-test ]; then
    gate_tmp
    t="$GATE_TMP/tree"
    gate_plant "$t" extensions/a/Cargo.toml '[package]'
    gate_plant "$t" extensions/a/src/lib.rs 'pub fn f() -> Result<(), Error> { tracing::info!("ok"); Ok(()) }'
    gate_plant "$t" extensions/a/src/main.rs 'fn main() -> anyhow::Result<()> { println!("hi"); Ok(()) }'
    gate_plant "$t" extensions/b/Cargo.toml '[package]'
    gate_plant "$t" extensions/b/src/main.rs 'mod cmd;' 'fn main() {}'
    gate_plant "$t" extensions/b/src/cmd.rs 'pub fn run() -> anyhow::Result<()> { println!("x"); Ok(()) }'
    gate_expect pass "a binary's main and a binary crate's modules" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/src/svc.rs 'pub fn g() -> anyhow::Result<()> { Ok(()) }'
    gate_expect fail "anyhow in a library" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/src/svc.rs 'pub fn g() { eprintln!("oops"); }'
    gate_expect fail "eprintln! in a library" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/gates/check-library-bans.allow 'src/svc.rs'
    gate_expect pass "a listed file" env GATE_ROOT="$t" bash "$0"
    gate_self_test_done check-library-bans
fi

cd "$GATE_ROOT" || exit 2
gate_tmp
hits="$GATE_TMP/hits"
mapfile -t libs < <(gate_files_under extensions src | grep -E '(^|/)src/lib\.rs$' | grep -Ev '(^|/)(tests|target)/' | sed -E 's#(^|/)src/lib\.rs$##')
for crate in "${libs[@]}"; do
    src="${crate:+$crate/}src"
    gate_files_under "$src" | grep -E '\.rs$' | grep -Ev "^$src/(main\.rs|bin/)" | grep -Ev '(^|/)(tests|target)/' \
        | tr '\n' '\0' | xargs -0 rg -nH --no-heading --color=never \
            -e '(^|[^A-Za-z0-9_])anyhow([^A-Za-z0-9_]|$)' -e '(^|[^A-Za-z0-9_])(println|eprintln|print|eprint|dbg)!' 2>/dev/null
done | grep -Ev '^[^:]+:[0-9]+:[[:space:]]*//' > "$hits"
gate_finish check-library-bans "$hits"
