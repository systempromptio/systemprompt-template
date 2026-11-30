#!/usr/bin/env bash
# run.sh: the desktop harness, headless, against a real template server whose
# model upstream is the scripted instance. Spends no inference.
#
# Builds (unless --no-build) the scripted instance from a core checkout at the
# rev extensions/ui/Cargo.toml pins, the desktop host's harness binary (the
# Rune host, built in extensions/ui as scripts/ui/cargo.sh does) and the agents
# flavour server; starts the scripted instance behind a loopback recording
# proxy (upstream-proxy.py); stages the agents flavour with
# scripts/flavour-setup.sh and points the STAGED copy of services/ai at the
# proxy (tracked services/ is never edited); starts the server; issues a
# personal access token; signs the harness in with "login --stdin"; runs
# turns.json through "harness run"; then asserts:
#   A1 the run exits 0 and its stream ends in a completed "finished" event
#   A2 one ai_requests row per model call, every one the signed-in user's
#   A3 an mcp_tool_executions row for the allowed tool with source hook_harness
#   A4 the denied call is denied in the event stream and a deny decision is
#      recorded in governance_decisions
#   A5 the proxy saw the gateway's /v1/messages calls, and every enabled
#      provider endpoint in the staged config is loopback
# Prints the table and writes e2e-summary.tsv under the root. Exits 1 on any
# failed assertion. Tears down what it started; logs stay under the root.
#
# Usage:
#   scripts/harness/e2e/run.sh [--core DIR] [--http-port N] [--pg-port N] [--mcp-port N] [--agent-offset N] [--root DIR] [--no-build] [--hold FILE]
#
# --mcp-port is the first port the staged MCP servers listen on (default 5910; core allows 5000 to 5999 only),
# so the run never contends with a development server on the shipped 5010.
# --core defaults to $CORE, else ../systemprompt-core beside the repository.
# The harness builds into $HARNESS_TARGET_DIR, else $CARGO_TARGET_DIR, else
# extensions/ui/target.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../../.." && pwd)"
core="${CORE:-$repo/../systemprompt-core}"
http_port=18080
pg_port=15432
mcp_port=5910
agent_offset=50
root=""
build=1
hold=""
flavour=agents
admin_email="admin@localhost.localdomain"

usage() {
    sed -n '/^# Usage:/,/^# --core/p' "$0" | sed 's/^# \{0,1\}//' >&2
    exit 2
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --core) [ "$#" -ge 2 ] || usage; core="$2"; shift 2 ;;
        --http-port) [ "$#" -ge 2 ] || usage; http_port="$2"; shift 2 ;;
        --pg-port) [ "$#" -ge 2 ] || usage; pg_port="$2"; shift 2 ;;
        --mcp-port) [ "$#" -ge 2 ] || usage; mcp_port="$2"; shift 2 ;;
        --agent-offset) [ "$#" -ge 2 ] || usage; agent_offset="$2"; shift 2 ;;
        --root) [ "$#" -ge 2 ] || usage; root="$2"; shift 2 ;;
        --no-build) build=0; shift ;;
        --hold) [ "$#" -ge 2 ] || usage; hold="$2"; shift 2 ;;
        -h | --help) usage ;;
        *) echo "run.sh: unknown argument '$1'" >&2; usage ;;
    esac
done

for var in ANTHROPIC_API_KEY OPENAI_API_KEY GEMINI_API_KEY GOOGLE_API_KEY CLAUDE_API_KEY; do
    if [ -n "${!var:-}" ]; then
        echo "run.sh: $var is set; refusing to run beside a real provider key" >&2
        exit 2
    fi
done

[ -n "$root" ] || root="$(mktemp -d "${TMPDIR:-/tmp}/harness-e2e.XXXXXX")"
mkdir -p "$root"
root="$(cd "$root" && pwd)"
logs="$root/logs"
mkdir -p "$logs"
echo "harness e2e: root $root"

pinned_rev="$(sed -nE 's/^systemprompt-harness = .*rev = "([0-9a-f]+)".*/\1/p' "$repo/extensions/ui/Cargo.toml" | head -n 1)"
core_rev="$(git -C "$core" rev-parse HEAD 2>/dev/null || true)"
if [ -z "$pinned_rev" ] || [ "$core_rev" != "$pinned_rev" ]; then
    echo "run.sh: core checkout $core is at '${core_rev:-nothing}', the harness pins '$pinned_rev' (--core)" >&2
    exit 2
fi

core_target="${CORE_TARGET_DIR:-$repo/target-core}"
harness_target="${HARNESS_TARGET_DIR:-${CARGO_TARGET_DIR:-$repo/extensions/ui/target}}"
server_target="$repo/target/flavour-$flavour"
profile_dir="$repo/.systemprompt/profiles/$flavour"
profile_file="$profile_dir/profile.yaml"
services_dir="$repo/.systemprompt/flavours/$flavour/services"
compose_file="$repo/.systemprompt/docker/$flavour.yaml"

# ---- builds ----------------------------------------------------------------------------------------------------
if [ "$build" -eq 1 ]; then
    echo "==> building the scripted instance (core $pinned_rev)"
    (cd "$core/crates/tests" && CARGO_TARGET_DIR="$core_target" nice cargo build -j "${CARGO_BUILD_JOBS:-8}" \
        --manifest-path "$core/crates/tests/Cargo.toml" -p systemprompt-scripted-instance) >"$logs/build-instance.log" 2>&1
    echo "==> building the harness (the Rune desktop host)"
    # Why: from inside extensions/ui, as scripts/ui/cargo.sh runs cargo, so
    # rustup picks that workspace's toolchain.
    (cd "$repo/extensions/ui" && CARGO_TARGET_DIR="$harness_target" nice cargo build -j "${CARGO_BUILD_JOBS:-8}" --locked \
        -p systemprompt-ui-desktop --bin harness) >"$logs/build-harness.log" 2>&1
    echo "==> building the $flavour server"
    (cd "$repo" && FLAVOUR="$flavour" CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-8}" nice just build) >"$logs/build-server.log" 2>&1
fi

pick() {
    local candidate
    for candidate in "$@"; do
        if [ -x "$candidate" ]; then printf '%s' "$candidate"; return 0; fi
    done
    return 1
}
instance_bin="$(pick "$core_target/debug/systemprompt-scripted-instance" "$core_target/release/systemprompt-scripted-instance")" \
    || { echo "run.sh: no scripted instance under $core_target" >&2; exit 2; }
harness_bin="$(pick "$harness_target/debug/harness" "$harness_target/release/harness")" \
    || { echo "run.sh: no harness binary under $harness_target" >&2; exit 2; }
server_bin="$(pick "$server_target/debug/systemprompt" "$server_target/release/systemprompt")" \
    || { echo "run.sh: no server binary under $server_target" >&2; exit 2; }

# ---- teardown --------------------------------------------------------------------------------------------------
instance_pid=""
proxy_pid=""
server_pid=""
db_started=0
project=""
cleanup() {
    set +e
    if [ -n "$server_pid" ]; then
        SYSTEMPROMPT_PROFILE="$profile_file" "$server_bin" infra services stop --all >>"$logs/server-stop.log" 2>&1
        kill "$server_pid" 2>/dev/null
        wait "$server_pid" 2>/dev/null
    fi
    [ -n "$proxy_pid" ] && kill "$proxy_pid" 2>/dev/null
    [ -n "$instance_pid" ] && kill "$instance_pid" 2>/dev/null
    if [ "$db_started" -eq 1 ] && [ -n "$project" ] && [ -f "$compose_file" ]; then
        docker compose -p "$project" -f "$compose_file" down >>"$logs/db-down.log" 2>&1
    fi
    echo "harness e2e: logs under $root"
}
trap cleanup EXIT

# ---- the scripted upstream behind the recording proxy ---------------------------------------------------------
model="claude-e2e-scripted"
fifo="$root/.instance-out"
rm -f "$fifo"
mkfifo "$fifo"
# The server records a hook-reported tool result once per tool call id, so the
# ids are made this run's own: a second run on the same database then records
# its calls instead of meeting the first run's.
run_tag="$(date +%s)-$$"
sed "s/\"e2e-read\"/\"e2e-read-$run_tag\"/; s/\"e2e-secret\"/\"e2e-secret-$run_tag\"/" "$here/turns.json" > "$root/turns.json"
"$instance_bin" --port 0 --script "$root/turns.json" --messages-model "$model" \
    --title-reply "harness e2e" >"$fifo" 2>"$logs/instance.log" &
instance_pid=$!
exec 3<"$fifo"
read -r line <&3
instance_url="$(printf '%s' "$line" | sed -nE 's/.*"base_url":"([^"]+)".*/\1/p')"
instance_pat="$(printf '%s' "$line" | sed -nE 's/.*"pat":"([^"]+)".*/\1/p')"
[ -n "$instance_url" ] && [ -n "$instance_pat" ] || { echo "run.sh: the scripted instance printed no origin" >&2; exit 1; }
echo "==> scripted upstream at $instance_url"

proxy_log="$root/upstream-requests.jsonl"
: >"$proxy_log"
pfifo="$root/.proxy-out"
rm -f "$pfifo"
mkfifo "$pfifo"
python3 "$here/upstream-proxy.py" --target "$instance_url" --log "$proxy_log" >"$pfifo" 2>"$logs/proxy.log" &
proxy_pid=$!
exec 4<"$pfifo"
read -r line <&4
proxy_port="$(printf '%s' "$line" | sed -nE 's/.*"port": *([0-9]+).*/\1/p')"
[ -n "$proxy_port" ] || { echo "run.sh: the recording proxy printed no port" >&2; exit 1; }
upstream_url="http://127.0.0.1:$proxy_port/v1"
echo "==> recording proxy at $upstream_url"

# ---- stage and start the server --------------------------------------------------------------------------------
echo "==> staging the $flavour flavour (scripts/flavour-setup.sh)"
project="$(just --justfile "$repo/justfile" _project_name "$flavour")"
db_started=1
bash "$repo/scripts/flavour-setup.sh" "$flavour" --anthropic-key "$instance_pat" \
    --http-port "$http_port" --pg-port "$pg_port" --admin-email "$admin_email" --no-build >"$logs/setup.log" 2>&1 \
    || { echo "run.sh: flavour setup failed ($logs/setup.log)" >&2; exit 1; }

# Why: the provider URL and the policy mode live in services/ YAML; only the
# staged copy the profile points at is edited.
python3 - "$services_dir" "$upstream_url" "$profile_dir/secrets.json" "$instance_pat" "$mcp_port" "$agent_offset" >"$logs/stage-edit.log" 2>&1 <<'PY'
import glob, json, os, sys, yaml
services, url, secrets_path, pat = sys.argv[1:5]
mcp_port = int(sys.argv[5])
agent_offset = int(sys.argv[6])
providers_path = os.path.join(services, "ai", "providers.yaml")
doc = yaml.safe_load(open(providers_path))
for name, provider in doc["providers"].items():
    if name == "anthropic":
        provider["enabled"] = True
        for endpoint in provider.get("endpoints", {}).values():
            endpoint["url"] = url
    else:
        provider["enabled"] = False
yaml.safe_dump(doc, open(providers_path, "w"), sort_keys=False)
gov_path = os.path.join(services, "governance", "config.yaml")
gov = yaml.safe_load(open(gov_path))
for policy in gov["governance"]["policies"]:
    if policy["id"] == "secret_scan":
        policy["mode"] = "enforce"
yaml.safe_dump(gov, open(gov_path, "w"), sort_keys=False)
# Why: an agent's port is fixed in its YAML too (9101 and up), and a
# development server holds those as it holds 5010; the staged agents sit
# --agent-offset (50) above their shipped ports.
agent_ports = {}
for path in sorted(glob.glob(os.path.join(services, "agents", "*.yaml"))):
    agents = yaml.safe_load(open(path)) or {}
    for name, agent in sorted((agents.get("agents") or {}).items()):
        if isinstance(agent, dict) and isinstance(agent.get("port"), int):
            old, new = agent["port"], agent["port"] + agent_offset
            agent["port"] = new
            if isinstance(agent.get("endpoint"), str):
                agent["endpoint"] = agent["endpoint"].replace(f":{old}/", f":{new}/")
            agent_ports[name] = new
    yaml.safe_dump(agents, open(path, "w"), sort_keys=False)
mcp_ports = {}
for path in sorted(glob.glob(os.path.join(services, "mcp", "*.yaml"))):
    mcp = yaml.safe_load(open(path)) or {}
    for name, server in sorted((mcp.get("mcp_servers") or {}).items()):
        if isinstance(server, dict) and "port" in server:
            server["port"] = mcp_port + len(mcp_ports)
            mcp_ports[name] = server["port"]
    yaml.safe_dump(mcp, open(path, "w"), sort_keys=False)
secrets = json.load(open(secrets_path))
changed = [k for k in secrets if k.startswith("anthropic")]
for key in changed:
    secrets[key] = pat
json.dump(secrets, open(secrets_path, "w"), indent=2)
os.chmod(secrets_path, 0o600)
print("providers ->", url, "; secret_scan -> enforce; secret keys set:", changed, "; mcp ports:", mcp_ports, "; agent ports:", agent_ports)
PY
export SYSTEMPROMPT_PROFILE="$profile_file"
"$server_bin" admin config apply --reason "harness e2e" >"$logs/config-apply.log" 2>&1 \
    || { echo "run.sh: config apply failed ($logs/config-apply.log)" >&2; exit 1; }

container="$(docker compose -p "$project" -f "$compose_file" ps -q postgres)"
sql() { docker exec "$container" psql -U systemprompt -d systemprompt -tAc "$1"; }
started_at="$(sql "select now()")"

echo "==> starting the server on $http_port"
"$server_bin" infra services start >"$logs/server.log" 2>&1 &
server_pid=$!
base="http://127.0.0.1:$http_port"
tries=0
# Why: health answers while the API still returns 503 service_starting, so wait
# for the bridge discovery route to answer anything else.
ready() {
    local code
    code="$(curl -s -o /dev/null -w '%{http_code}' "$base/.well-known/systemprompt-bridge" 2>/dev/null || true)"
    [ -n "$code" ] && [ "$code" != 000 ] && [ "$code" != 503 ]
}
until ready; do
    tries=$((tries + 1))
    if [ "$tries" -gt 180 ] || ! kill -0 "$server_pid" 2>/dev/null; then
        echo "run.sh: the server did not become ready ($logs/server.log)" >&2
        exit 1
    fi
    sleep 1
done
echo "==> server ready"

user_id="$(sql "select id from users where email = '$admin_email' limit 1")"
[ -n "$user_id" ] || { echo "run.sh: no user $admin_email" >&2; exit 1; }
# Why: a host that configures itself reaches a user only through that user's
# own enabled row, which this command writes; without it the manifest refuses
# the harness by name (harness_not_enabled_for_user).
"$server_bin" --json admin bridge enable-harness --user-id "$user_id" >"$logs/enable-harness.json" 2>&1 \
    || { echo "run.sh: enabling the harness host failed ($logs/enable-harness.json)" >&2; exit 1; }
pat_file="$root/pat.txt"
rm -f "$pat_file"
"$server_bin" --json admin users api-key issue --user "$user_id" --name "harness-e2e-$(date +%s)" \
    --secret-file "$pat_file" >"$logs/pat.json" 2>&1 \
    || { echo "run.sh: PAT issue failed ($logs/pat.json)" >&2; exit 1; }

# ---- the harness -----------------------------------------------------------------------------------------------
data_root="$root/harness-data"
workspace="$root/workspace"
rm -rf "$workspace"
cp -R "$here/workspace" "$workspace"
login_rc=0
"$harness_bin" login --stdin --instance "$base" --data-root "$data_root" <"$pat_file" >"$root/login.jsonl" 2>"$logs/harness-login.log" || login_rc=$?
echo "==> harness login exit $login_rc"
run_rc=0
if [ "$login_rc" -eq 0 ]; then
    "$harness_bin" run --prompt "Read README.md, then echo a credential." --workspace "$workspace" \
        --permission-mode allow --data-root "$data_root" --timeout 240 \
        >"$root/run.jsonl" 2>"$logs/harness-run.log" || run_rc=$?
else
    run_rc=$login_rc
    : >"$root/run.jsonl"
fi
echo "==> harness run exit $run_rc"
sleep 3

# ---- assertions ------------------------------------------------------------------------------------------------
summary="$root/e2e-summary.tsv"
printf 'assertion\tresult\tobserved\n' >"$summary"
failures=0
record() {
    printf '%s\t%s\t%s\n' "$1" "$2" "$3" >>"$summary"
    [ "$2" = pass ] || failures=$((failures + 1))
}
since="created_at >= '$started_at'"

finished="$(python3 - "$root/run.jsonl" <<'PY'
import json, sys
last = None
for line in open(sys.argv[1]):
    try:
        event = json.loads(line)
    except ValueError:
        continue
    if event.get("type") == "finished":
        last = event
print("none" if last is None else f"{last.get('outcome')}/{last.get('exit_code')}")
PY
)"
if [ "$run_rc" -eq 0 ] && [ "$finished" = "completed/0" ]; then r=pass; else r=fail; fi
record A1 "$r" "exit $run_rc, finished $finished"

turns="$(python3 -c 'import json,sys; print(len(json.load(open(sys.argv[1]))["turns"]))' "$here/turns.json")"
upstream_calls="$(python3 - "$proxy_log" <<'PY'
import json, sys
rows = [json.loads(l) for l in open(sys.argv[1]) if l.strip()]
print(sum(1 for r in rows if r["method"] == "POST" and r["path"].endswith("/messages")))
PY
)"
mine="$(sql "select count(*) from ai_requests where $since and user_id = '$user_id'")"
others="$(sql "select count(*) from ai_requests where $since and user_id <> '$user_id'")"
statuses="$(sql "select coalesce(string_agg(status || ':' || coalesce(model,'-'), ',' order by created_at), '') from ai_requests where $since")"
if [ "$mine" -ge "$turns" ] && [ "$mine" -eq "$upstream_calls" ] && [ "$others" -eq 0 ]; then r=pass; else r=fail; fi
record A2 "$r" "turns $turns, upstream calls $upstream_calls, rows user $mine, rows others $others, [$statuses]"

tool_rows="$(sql "select coalesce(string_agg(tool_name || ':' || source || ':' || status, ',' order by started_at), '') from mcp_tool_executions where $since")"
# The gateway and the harness hook both report one tool call, and core keeps
# whichever arrives first as the row's source and the later one as the last
# sighting, so the harness is looked for in either place.
harness_rows="$(sql "select (select count(*) from mcp_tool_executions where $since and source = 'hook_harness' and tool_name ilike '%read%') + (select count(*) from mcp_artifacts where $since and (source = 'hook_harness' or last_seen_source = 'hook_harness'))")"
if [ "$harness_rows" -ge 1 ]; then r=pass; else r=fail; fi
artifact_rows="$(sql "select coalesce(string_agg(coalesce(tool_name,'-') || ':' || source || ':' || coalesce(last_seen_source,'-'), ',' order by created_at), '') from mcp_artifacts where $since")"
record A3 "$r" "harness sightings $harness_rows, executions [$tool_rows], artifacts tool:source:last seen [$artifact_rows]"

stream_denied="$(python3 - "$root/run.jsonl" <<'PY'
import sys
found = "no"
for line in open(sys.argv[1]):
    if "e2e-secret" not in line:
        continue
    text = line.lower()
    if "governance" in text or "denied" in text or "refused" in text:
        found = "yes"
print(found)
PY
)"
decisions="$(sql "select coalesce(string_agg(tool_name || ':' || decision || ':' || policy, ',' order by created_at), '') from governance_decisions where $since")"
denies="$(sql "select count(*) from governance_decisions where $since and decision = 'deny' and user_id = '$user_id'")"
if [ "$stream_denied" = yes ] && [ "$denies" -ge 1 ]; then r=pass; else r=fail; fi
record A4 "$r" "stream denied $stream_denied, deny rows $denies, decisions [$decisions]"

loopback="$(python3 - "$services_dir/ai/providers.yaml" <<'PY'
import sys, urllib.parse, yaml
doc = yaml.safe_load(open(sys.argv[1]))
bad = []
for name, provider in doc["providers"].items():
    if not provider.get("enabled"):
        continue
    for endpoint in provider.get("endpoints", {}).values():
        host = urllib.parse.urlsplit(endpoint["url"]).hostname
        if host not in ("127.0.0.1", "localhost", "::1"):
            bad.append(name + "=" + endpoint["url"])
print("yes" if not bad else "no: " + " ".join(bad))
PY
)"
keyed="$(python3 - "$proxy_log" <<'PY'
import json, sys
rows = [json.loads(l) for l in open(sys.argv[1]) if l.strip()]
print(sum(1 for r in rows if r["path"].endswith("/messages") and r["x_api_key"] and r["status"] == 200))
PY
)"
if [ "$upstream_calls" -ge 1 ] && [ "$keyed" -eq "$upstream_calls" ] && [ "$loopback" = yes ]; then r=pass; else r=fail; fi
record A5 "$r" "upstream /messages calls $upstream_calls (keyed 200s $keyed), enabled endpoints loopback $loopback"

echo
column -t -s "$(printf '\t')" "$summary" 2>/dev/null || cat "$summary"
echo
echo "harness e2e: $failures failed; summary $summary"
# --hold FILE keeps the server and the signed-in data root up until FILE
# exists, so the window can be opened on what the run left.
if [ -n "$hold" ]; then
    echo "harness e2e: holding at $base until $hold exists"
    while [ ! -e "$hold" ]; do sleep 1; done
fi
[ "$failures" -eq 0 ]
