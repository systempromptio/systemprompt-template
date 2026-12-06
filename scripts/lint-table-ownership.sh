#!/usr/bin/env bash
# A crate queries only the tables its own member's schema declares (core
# CLAUDE.md § Rust Standards: schema DDL and migrations; core's
# lint-table-ownership.sh judges core's crates the same way). A table core owns
# (users, ai_requests, governance_decisions, ...) is read and written through
# core's services, never by SQL here.
#
# For every `sqlx::query*!(` / `sqlx::query*(` / `sqlx::query*::<..>(` whose
# SQL is a string literal in a production source under extensions/ or src/,
# every `.sql` file a `sqlx::query_file*!` reads, and every CREATE VIEW in a
# member's declarative schema/*.sql (migrations are history and not read),
# every table named after FROM / JOIN / INTO / UPDATE / DELETE FROM must be
# declared by a CREATE TABLE or CREATE VIEW in the schema/**/*.sql of the
# member that holds the file: the nearest directory at or above the file's
# crate that has a schema/ directory (extensions/web owns the schema its
# admin, content, jobs and site crates query). CTE names, set-returning
# functions and the Postgres catalogs are not tables. A view core publishes
# for extensions in its scripts/extension-readable-views.txt (read from the
# sibling checkout, CORE_DIR or ../systemprompt-core) may be read and never
# written; without that file no core view is readable. There is no allowlist:
# the list must end empty.
#
#   scripts/lint-table-ownership.sh [--self-test]
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib/gate.sh"

if [ "${1:-}" = --self-test ]; then
    gate_tmp
    t="$GATE_TMP/tree"
    gate_plant "$t" extensions/a/Cargo.toml '[package]'
    gate_plant "$t" extensions/a/schema/owned.sql 'CREATE TABLE IF NOT EXISTS owned_rows (id TEXT);'
    gate_plant "$t" extensions/a/sub/Cargo.toml '[package]'
    gate_plant "$t" extensions/a/sub/src/lib.rs 'fn f() { sqlx::query!("SELECT id FROM owned_rows WHERE id = $1", x); }'
    gate_expect pass "a member's crate reads the member's table" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/sub/src/core.rs 'fn g() { sqlx::query_scalar::<_, i64>("SELECT count(*) FROM users"); }'
    gate_expect fail "a turbofish runtime query of a core table" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/sub/src/core.rs 'fn g() { sqlx::query!(r#"UPDATE ai_requests SET x = 1"#); }'
    gate_expect fail "a write to a core table" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/sub/src/core.rs 'fn g() { sqlx::query!("SELECT 1 FROM owned_rows WHERE note = '"'"'from a previous'"'"'"); }'
    gate_expect pass "a table name inside a string literal" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/sub/src/file.rs 'fn h() { sqlx::query_file!("src/read.sql", x); }'
    gate_plant "$t" extensions/a/sub/src/read.sql 'SELECT id FROM owned_rows'
    gate_expect pass "a query_file! .sql over the member's table" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/sub/src/read.sql 'SELECT u.id FROM owned_rows o JOIN users u ON u.id = o.id'
    gate_expect fail "a query_file! .sql joining a core table" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/sub/src/read.sql 'SELECT id FROM owned_rows'
    gate_plant "$t" extensions/a/schema/view.sql 'CREATE OR REPLACE VIEW owned_view AS SELECT id FROM owned_rows;'
    gate_expect pass "a schema view over the member's table" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/a/schema/view.sql 'CREATE VIEW owned_view AS SELECT r.id FROM owned_rows r JOIN ai_requests a ON a.id = r.id;'
    gate_expect fail "a schema view over a core table" env GATE_ROOT="$t" bash "$0"
    core="$GATE_TMP/core"
    gate_plant "$core" scripts/extension-readable-views.txt '# view|owning crate|columns
core_facts|systemprompt-ai|id'
    gate_plant "$t" extensions/a/schema/view.sql 'CREATE OR REPLACE VIEW owned_view AS SELECT f.id FROM core_facts f;'
    gate_expect pass "a schema view over a listed core view" env GATE_ROOT="$t" CORE_DIR="$core" bash "$0"
    gate_expect fail "a listed core view with no sibling core" env GATE_ROOT="$t" CORE_DIR="$GATE_TMP/absent" bash "$0"
    gate_plant "$t" extensions/a/sub/src/core.rs 'fn g() { sqlx::query!("DELETE FROM core_facts WHERE id = $1", x); }'
    gate_expect fail "a write to a listed core view" env GATE_ROOT="$t" CORE_DIR="$core" bash "$0"
    gate_plant "$t" extensions/a/sub/src/core.rs 'fn g() { sqlx::query!("SELECT id FROM ai_requests"); }'
    gate_expect fail "a core table that is not listed" env GATE_ROOT="$t" CORE_DIR="$core" bash "$0"
    gate_self_test_done lint-table-ownership
fi

READABLE_VIEWS="${CORE_DIR:-$GATE_ROOT/../systemprompt-core}/scripts/extension-readable-views.txt"
export READABLE_VIEWS
[ -f "$READABLE_VIEWS" ] || echo "lint-table-ownership: note: no $READABLE_VIEWS, so no core view is readable" >&2
cd "$GATE_ROOT" || exit 2
set +o pipefail
gate_files_under extensions src | grep -Ev '(^|/)(tests|target)/' | grep -E '\.(rs|sql)$|(^|/)Cargo\.toml$' \
  | python3 -B -c '
import os, re, sys
from collections import defaultdict

files = [l.strip() for l in sys.stdin if l.strip()]
crates = {os.path.dirname(f) or "." for f in files if f.endswith("Cargo.toml")}
schema_dirs = {f.split("/schema/")[0] for f in files if "/schema/" in f and f.endswith(".sql")}

def crate_of(path):
    d = os.path.dirname(path)
    while d and d not in crates:
        d = os.path.dirname(d)
    return d or "."

def member_of(path):
    d = crate_of(path)
    probe = d
    while probe:
        if probe in schema_dirs:
            return probe
        probe = os.path.dirname(probe)
    return d

DECL = re.compile(r"\bCREATE\s+(?:OR\s+REPLACE\s+)?(?:UNLOGGED\s+|TEMP(?:ORARY)?\s+|MATERIALIZED\s+)?(?:TABLE|VIEW)\s+(?:IF\s+NOT\s+EXISTS\s+)?(?:[a-z_][a-z0-9_]*\.)?([a-z_][a-z0-9_]*)", re.I)
declared = defaultdict(set)
for path in files:
    if path.endswith(".sql") and "/schema/" in path and "/schema/seeds/" not in path:
        for name in DECL.findall(open(path, encoding="utf-8", errors="replace").read()):
            declared[path.split("/schema/")[0]].add(name.lower())

FILE_MACRO = re.compile(r"\bsqlx::query_file(?:_as|_scalar|_as_unchecked|_scalar_unchecked|_unchecked)?!\s*\(\s*(?:[A-Za-z_][A-Za-z0-9_:<>]*\s*,\s*)?\"([^\"]+)\"")
VIEW = re.compile(r"\bCREATE\s+(?:OR\s+REPLACE\s+)?(?:MATERIALIZED\s+)?VIEW\s+(?:IF\s+NOT\s+EXISTS\s+)?(?:[a-z_][a-z0-9_]*\.)?([a-z_][a-z0-9_]*)(.*?);", re.I | re.S)
MACRO = re.compile(r"\bsqlx::query(?:_as|_scalar|_as_unchecked|_scalar_unchecked|_unchecked|_with|_as_with|_scalar_with)?(?:!|::<[^()]*>)?\s*\(")
IDENT_ARG = re.compile(r"\s*(?:[A-Za-z_][A-Za-z0-9_:<>]*)\s*,\s*")

def literal_at(src, i):
    m = re.match(r"r(#*)\"", src[i:])
    if m:
        end = src.find("\"" + m.group(1), i + len(m.group(0)))
        return None if end < 0 else src[i + len(m.group(0)):end]
    if i >= len(src) or src[i] != "\"":
        return None
    j, out = i + 1, []
    while j < len(src):
        c = src[j]
        if c == "\\":
            nxt = src[j + 1] if j + 1 < len(src) else ""
            if nxt == "\n":
                j += 2
                while j < len(src) and src[j] in " \t\r\n":
                    j += 1
                continue
            out.append(" " if nxt in "nrt" else nxt)
            j += 2
            continue
        if c == "\"":
            return "".join(out)
        out.append(c)
        j += 1
    return None

CTE = re.compile(r"(?:\bWITH\s+(?:RECURSIVE\s+)?|,\s*)([a-z_][a-z0-9_]*)\s+AS\s*(?:(?:NOT\s+)?MATERIALIZED\s*)?\(", re.I)
REF = re.compile(r"(?<!DISTINCT\s)\b(FROM|JOIN|INTO|UPDATE)\s+(?:ONLY\s+)?(?:([a-z_][a-z0-9_]*)\.)?([a-z_][a-z0-9_]*)(?![a-z0-9_.])(\s*\()?", re.I)
SCALAR_FROM = re.compile(r"\b(?:EXTRACT|SUBSTRING|TRIM|OVERLAY)\s*\([^()]*\)", re.I)
NOT_TABLES = {"set", "only", "lateral", "skip", "nowait", "select", "values", "of", "where", "returning"}
DELETE_FROM = re.compile(r"\bDELETE\s+FROM\s+(?:ONLY\s+)?(?:[a-z_][a-z0-9_]*\.)?([a-z_][a-z0-9_]*)", re.I)

Q = chr(39)
STRING = re.compile(Q + "(?:[^" + Q + "]|" + Q + Q + ")*" + Q)

def tables_in(sql):
    sql = SCALAR_FROM.sub(" ", STRING.sub(Q + Q, sql))
    ctes = {n.lower() for n in CTE.findall(sql)}
    deleted = {n.lower() for n in DELETE_FROM.findall(sql)}
    found = {}
    for keyword, schema, name, call in REF.findall(sql):
        if call and keyword.upper() != "INTO":
            continue
        name = name.lower()
        if name in NOT_TABLES or name in ctes or name.startswith("pg_"):
            continue
        if schema.lower() in {"information_schema", "pg_catalog"}:
            continue
        written = keyword.upper() in {"INTO", "UPDATE"} or name in deleted
        found[name] = found.get(name, False) or written
    return found

READABLE = set()
if os.path.isfile(os.environ.get("READABLE_VIEWS", "")):
    for row in open(os.environ["READABLE_VIEWS"], encoding="utf-8"):
        row = row.strip()
        if row and not row.startswith("#"):
            READABLE.add(row.split("|")[0].strip().lower())

offenders = defaultdict(list)
scanned = 0

def readable(table, written):
    return table in READABLE and not written

def where_of(table):
    if table in READABLE:
        return "a core view extensions may read, never write"
    owners = sorted(o for o, names in declared.items() if table in names)
    return "declared by " + ", ".join(owners) if owners else "declared by no schema here (a core table)"

def judge(member, where_at, sql):
    allowed = declared.get(member, set())
    for table, written in sorted(tables_in(sql).items()):
        if table in allowed or readable(table, written):
            continue
        verb = "writes" if written else "reads"
        offenders[member].append(f"  {where_at}: {verb} {table} ({where_of(table)})")

for path in files:
    if path.endswith(".sql") and "/schema/" in path and not re.search(r"/schema/(migrations|seeds|retire)/", path):
        src = open(path, encoding="utf-8", errors="replace").read()
        src = re.sub(r"--[^\n]*", " ", src)
        for m in VIEW.finditer(src):
            scanned += 1
            judge(path.split("/schema/")[0], f"{path}:{src.count(chr(10), 0, m.start()) + 1}: view {m.group(1)}", m.group(2))

for path in files:
    if not path.endswith(".rs"):
        continue
    src = open(path, encoding="utf-8", errors="replace").read()
    for m in FILE_MACRO.finditer(src):
        sql_path = os.path.normpath(os.path.join(crate_of(path), m.group(1)))
        if not os.path.isfile(sql_path):
            continue
        scanned += 1
        line = src.count("\n", 0, m.start()) + 1
        judge(member_of(path), f"{path}:{line} ({sql_path})", re.sub(r"--[^\n]*", " ", open(sql_path, encoding="utf-8", errors="replace").read()))

for path in files:
    if not path.endswith(".rs"):
        continue
    member = member_of(path)
    allowed = declared.get(member, set())
    src = open(path, encoding="utf-8", errors="replace").read()
    for m in MACRO.finditer(src):
        i = m.end()
        while True:
            while i < len(src) and src[i] in " \t\r\n":
                i += 1
            if not src.startswith("//", i):
                break
            i = src.find("\n", i) if src.find("\n", i) >= 0 else len(src)
        arg = IDENT_ARG.match(src, i)
        if arg and literal_at(src, arg.end()) is not None:
            i = arg.end()
        sql = literal_at(src, i)
        if sql is None:
            continue
        scanned += 1
        line = src.count("\n", 0, m.start()) + 1
        for table, written in sorted(tables_in(sql).items()):
            if table in allowed or readable(table, written):
                continue
            verb = "writes" if written else "reads"
            offenders[member].append(f"  {path}:{line}: {verb} {table} ({where_of(table)})")

total = sum(len(v) for v in offenders.values())
if total:
    print("lint-table-ownership: a crate may only query the tables its member declares in schema/**/*.sql; core tables go through core services:")
    for member in sorted(offenders):
        print(f"{member} ({len(offenders[member])}):")
        print("\n".join(offenders[member]))
    sys.exit(1)
print(f"lint-table-ownership: OK ({scanned} query literals, {len(declared)} schema members)")
'
