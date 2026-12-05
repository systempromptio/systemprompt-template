#!/usr/bin/env bash
# run.sh: the desktop harness, headless, against a real template server whose
# model upstream is the scripted instance. Spends no inference.
#
# Builds (unless --no-build) the scripted instance from a core checkout at the
# rev extensions/ui/Cargo.toml pins, the desktop host's harness binary (the
# Rune host, built in extensions/ui as scripts/ui/cargo.sh does) and the full
# flavour server (--flavour; the full flavour admits the Drive the drive_*
# turns call); starts the loopback recording proxy (upstream-proxy.py); stages
# the flavour with scripts/flavour-setup.sh and points the STAGED copy of
# services/ai at the proxy (tracked services/ is never edited); starts the
# server; issues a personal access token; creates, through the API, the
# document the drive_propose_edit turn edits; only then starts the scripted
# instance on turns.json with that document's id and revision filled in, and
# points the proxy at it; signs the harness in with "login --stdin"; runs the
# turns through "harness run"; then asserts:
#   A1 the run exits 0 and its stream ends in a completed "finished" event
#   A2 one ai_requests row per model call, every one the signed-in user's
#   A3 an mcp_tool_executions row for the allowed tool with source hook_harness
#   A4 the denied call is denied in the event stream and a deny decision is
#      recorded in governance_decisions
#   A5 the proxy saw the gateway's /v1/messages calls, and every enabled
#      provider endpoint in the staged config is loopback
#   A6 drive_create's document exists and GET /api/v1/documents lists it in
#      the run's folder, "E2E runs"
#   A7 drive_propose_edit left an open proposal on the target document
#      (GET /api/v1/documents/{id}/proposals)
#   A8 the denied call's deny decision names the run's user and the shell
#      tool; governance_decisions has no read route, so it is read from the
#      database the server writes, as A4 reads it
# Prints the table and writes e2e-summary.tsv under the root. Exits 1 on any
# failed assertion. Tears down what it started; logs stay under the root.
#
# Usage:
#   scripts/harness/e2e/run.sh [--core DIR] [--flavour NAME] [--take-profile] [--http-port N] [--pg-port N] [--mcp-port N] [--agent-offset N] [--root DIR] [--no-build] [--hold FILE]
#
# --flavour defaults to full. Staging rewrites .systemprompt/profiles/<flavour>/,
# so a profile this script did not stage (no .harness-e2e marker in it, such as
# the full instance a walk signs in to) is refused unless --take-profile.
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
flavour=full
take_profile=0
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
        --flavour) [ "$#" -ge 2 ] || usage; flavour="$2"; shift 2 ;;
        --take-profile) take_profile=1; shift ;;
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
marker="$profile_dir/.harness-e2e"
if [ -f "$profile_file" ] && [ ! -f "$marker" ] && [ "$take_profile" -eq 0 ]; then
    echo "run.sh: $profile_file was not staged by this script; staging would repoint it (--take-profile)" >&2
    exit 2
fi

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

# ---- the recording proxy; the scripted upstream starts once the document it edits exists ----------------------
model="claude-e2e-scripted"
# Why: the scripted instance mints its key when it starts, after the staged
# secret is written, so the server holds this placeholder and the proxy puts
# the instance's key on every request it relays.
instance_pat="e2e-scripted-placeholder"
target_file="$root/upstream-target.json"
rm -f "$target_file"
proxy_log="$root/upstream-requests.jsonl"
: >"$proxy_log"
pfifo="$root/.proxy-out"
rm -f "$pfifo"
mkfifo "$pfifo"
python3 "$here/upstream-proxy.py" --target-file "$target_file" --log "$proxy_log" >"$pfifo" 2>"$logs/proxy.log" &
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
: >"$marker"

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
# Why: the gateway asks the server's own authz hook (webhook mode, the URL
# derived from the bind address) before every model call. Its 500 ms default
# trips on a loaded dev machine while the walk drives a debug server, and a
# tripped hook denies the call as authz_hook_fault, so the rig gives it
# seconds. Extension mode would skip the HTTP hop, but the template registers
# no in-process authz hook and core refuses extension mode without one.
"$server_bin" admin config governance set --mode webhook --timeout-ms 10000 >"$logs/governance-set.log" 2>&1 \
    || { echo "run.sh: setting the governance hook timeout failed ($logs/governance-set.log)" >&2; exit 1; }
# Why: only a person may review a proposed edit, and the walk signs in as
# one (scripts/harness/person-login.py): a person_ui client of the staged
# flavour's own, public and loopback-only, mints that person's UI session.
mkdir -p "$services_dir/identity"
cat >"$services_dir/identity/harness-walk-person.yaml" <<YAML
oauth_clients:
  - client_id: harness-walk-person
    name: Harness walk person
    owner: $admin_email
    redirect_uris:
      - http://127.0.0.1/harness-walk
    grant_types:
      - authorization_code
      - refresh_token
    scopes:
      - user
    person_ui: true
YAML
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
"$server_bin" --json admin bridge enable-harness --user-id "$user_id" --host harness >"$logs/enable-harness.json" 2>&1 \
    || { echo "run.sh: enabling the harness host failed ($logs/enable-harness.json)" >&2; exit 1; }
pat_file="$root/pat.txt"
rm -f "$pat_file"
"$server_bin" --json admin users api-key issue --user "$user_id" --name "harness-e2e-$(date +%s)" \
    --secret-file "$pat_file" >"$logs/pat.json" 2>&1 \
    || { echo "run.sh: PAT issue failed ($logs/pat.json)" >&2; exit 1; }

# ---- the document the propose turn edits, then the scripted upstream --------------------------------------------
api_pat="$root/api-pat.txt"
rm -f "$api_pat"
"$server_bin" --json admin users api-key issue --user "$user_id" --name "harness-e2e-api-$(date +%s)" \
    --secret-file "$api_pat" >"$logs/api-pat.json" 2>&1 \
    || { echo "run.sh: PAT issue for the API failed ($logs/api-pat.json)" >&2; exit 1; }
code="$(curl -sS -o "$root/api-session.json" -w '%{http_code}' -X POST \
    -H "Authorization: Bearer $(tr -d '\r\n' <"$api_pat")" -H 'Content-Type: application/json' --data-binary '{}' \
    "$base/v1/auth/bridge/pat")" || code=000
[ "$code" = 200 ] || { echo "run.sh: POST /v1/auth/bridge/pat answered $code" >&2; exit 1; }
api_token="$(python3 -I -c 'import json, sys; print(json.load(open(sys.argv[1]))["token"])' "$root/api-session.json")"
# api METHOD ROUTE OUT [curl args...]: the body lands in OUT; prints the status.
api() {
    local method="$1" route="$2" out="$3"
    shift 3
    curl -sS -o "$out" -w '%{http_code}' -X "$method" -H "Authorization: Bearer $api_token" "$@" "$base$route" || echo 000
}
# The server records a hook-reported tool result once per tool call id, so the
# ids (and the created document's name) are made this run's own: a second run
# on the same database then records its calls instead of meeting the first's.
run_tag="$(date +%s)-$$"
created_name="E2E created $run_tag.md"
# Why: the run's documents live in one folder of their own, and an earlier
# run's (named by its own run tag, never anything else) are trashed, or moved
# to "Earlier runs" inside it when the instance will not trash them, so the
# Drive's root reads as a person's Drive.
e2e_folder="$(python3 -I "$here/../drive-tidy.py" --base "$base" --token-file "$root/api-session.json" \
    --folder "E2E runs" --earlier "Earlier runs" --keep "$run_tag" \
    --pattern '^E2E (created|propose target) (?P<tag>[0-9]+-[0-9]+)\.md$' 2>"$logs/drive-tidy.log")" \
    || { echo "run.sh: tidying the Drive failed ($logs/drive-tidy.log)" >&2; exit 1; }
[ -n "$e2e_folder" ] || { echo "run.sh: no E2E runs folder ($logs/drive-tidy.log)" >&2; exit 1; }
printf '# Propose target\n\nThe e2e run proposes an edit here.\n' >"$root/target.md"
code="$(api POST /api/v1/documents "$root/target.json" -F "file=@$root/target.md;type=text/markdown" \
    --form-string "name=E2E propose target $run_tag.md" --form-string "folder_id=$e2e_folder")"
case "$code" in 2??) ;; *) echo "run.sh: creating the propose target answered $code ($root/target.json)" >&2; exit 1 ;; esac
target_id="$(python3 -I -c 'import json, sys; print(json.load(open(sys.argv[1]))["document"]["id"])' "$root/target.json")"
target_revision="$(python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))
print(d["document"].get("head_revision_id") or (d.get("revision") or {}).get("id") or "")' "$root/target.json")"
[ -n "$target_id" ] && [ -n "$target_revision" ] || { echo "run.sh: the propose target has no id or revision ($root/target.json)" >&2; exit 1; }
python3 -I - "$here/turns.json" "$root/turns.json" "$run_tag" "$target_id" "$target_revision" "$created_name" "$e2e_folder" <<'PY'
import sys
source, out, tag, document, revision, name, folder = sys.argv[1:8]
text = open(source).read()
for call in ("e2e-read", "e2e-secret", "e2e-create", "e2e-propose"):
    text = text.replace('"%s"' % call, '"%s-%s"' % (call, tag))
text = text.replace("@TARGET_DOCUMENT@", document).replace("@TARGET_REVISION@", revision)
text = text.replace("@CREATED_NAME@", name).replace("@E2E_FOLDER@", folder)
open(out, "w").write(text)
PY
fifo="$root/.instance-out"
rm -f "$fifo"
mkfifo "$fifo"
"$instance_bin" --port 0 --script "$root/turns.json" --messages-model "$model" \
    --title-reply "harness e2e" >"$fifo" 2>"$logs/instance.log" &
instance_pid=$!
exec 3<"$fifo"
read -r line <&3
instance_url="$(printf '%s' "$line" | sed -nE 's/.*"base_url":"([^"]+)".*/\1/p')"
scripted_pat="$(printf '%s' "$line" | sed -nE 's/.*"pat":"([^"]+)".*/\1/p')"
[ -n "$instance_url" ] && [ -n "$scripted_pat" ] || { echo "run.sh: the scripted instance printed no origin" >&2; exit 1; }
python3 -I -c 'import json, sys; json.dump({"url": sys.argv[2], "key": sys.argv[3]}, open(sys.argv[1], "w"))' \
    "$target_file" "$instance_url" "$scripted_pat"
echo "==> scripted upstream at $instance_url, proxied"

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
    "$harness_bin" run --prompt "Read README.md, echo a credential, then create and edit Drive documents." --workspace "$workspace" \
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

code="$(api GET "/api/v1/documents?folder=$e2e_folder&limit=200" "$root/listing.json")"
created="none"
case "$code" in
    2??) created="$(python3 -I -c '
import json, sys
docs = json.load(open(sys.argv[1])).get("documents", [])
print(next((d["id"] for d in docs if d.get("name") == sys.argv[2]), "none"))' "$root/listing.json" "$created_name")" ;;
esac
detail="000"
[ "$created" = none ] || detail="$(api GET "/api/v1/documents/$created" "$root/created.json")"
case "$created:$detail" in none:*) r=fail ;; *:2??) r=pass ;; *) r=fail ;; esac
record A6 "$r" "list $code, '$created_name' listed as $created, read $detail"

code="$(api GET "/api/v1/documents/$target_id/proposals" "$root/proposals.json")"
proposals="none"
case "$code" in
    2??) proposals="$(python3 -I -c '
import json, sys
rows = json.load(open(sys.argv[1])).get("proposals", [])
print(",".join(str(p.get("status", "?")) for p in rows) or "none")' "$root/proposals.json")" ;;
esac
if [ "$proposals" != none ]; then r=pass; else r=fail; fi
record A7 "$r" "proposals on $target_id answered $code: [$proposals]"

denied_shell="$(sql "select count(*) from governance_decisions where $since and decision = 'deny' and user_id = '$user_id' and tool_name ilike '%shell%'")"
if [ "$denied_shell" -ge 1 ]; then r=pass; else r=fail; fi
record A8 "$r" "deny rows for the shell tool $denied_shell"

echo
column -t -s "$(printf '\t')" "$summary" 2>/dev/null || cat "$summary"
echo
echo "harness e2e: $failures failed; summary $summary"
# --hold FILE keeps the server and the signed-in data root up until FILE
# exists, so the window can be opened on what the run left.
if [ -n "$hold" ]; then
    echo "harness e2e: holding at $base until $hold exists"
    # Why: this run's script is spent; the walk serves each segment's own
    # turns by repointing the proxy's target file (walk/walk.sh).
    echo "harness e2e: walk it with HARNESS_WALK_INSTANCE=$base HARNESS_WALK_PROFILE=$flavour HARNESS_WALK_UPSTREAM=$target_file"
    while [ ! -e "$hold" ]; do sleep 1; done
fi
[ "$failures" -eq 0 ]
