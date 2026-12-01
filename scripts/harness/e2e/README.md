# Harness end-to-end run

`run.sh` runs the desktop harness binary, the Rune host
(`extensions/ui/hosts/desktop`, binary `harness`), headless (`harness login
--stdin`, then `harness run`; no window opens) against a real template
server, the full flavour by default (the one that admits the Drive), whose model upstream is core's scripted instance. No call leaves loopback and
no inference is spent.

```
just harness-e2e [--core DIR] [--flavour full] [--take-profile] [--http-port 18080] [--pg-port 15432] [--mcp-port 5910] [--agent-offset 50] [--root DIR] [--no-build]
```

`--core` is a core checkout at the rev `extensions/ui/Cargo.toml` pins
(default `$CORE`, else `../systemprompt-core`). The scripted instance builds
into `$CORE_TARGET_DIR` (default `target-core/`). The harness is built with
`cargo build --locked -p systemprompt-ui-desktop --bin harness` from inside
`extensions/ui` (as `scripts/ui/cargo.sh` runs cargo) into
`$HARNESS_TARGET_DIR`, else `$CARGO_TARGET_DIR`, else `extensions/ui/target`;
`--no-build` picks `debug/harness`, then `release/harness`, from there. The
run refuses to start while a real provider key variable is set.

Staging rewrites `.systemprompt/profiles/<flavour>/`. A profile this script
did not stage (it leaves a `.harness-e2e` marker in the ones it did), such as
the full instance the walk signs in to, is refused unless `--take-profile`.

## What it does

1. Starts `upstream-proxy.py`, a loopback proxy that writes one line per
   request to `upstream-requests.jsonl` (the scripted instance keeps its own
   record in memory only). It reads its origin and key from
   `upstream-target.json`, written once the scripted instance runs (step 4),
   and answers 503 until then.
2. Stages the flavour with `scripts/flavour-setup.sh`, then edits the
   staged services copy under `.systemprompt/flavours/<flavour>/services`: the
   anthropic endpoint points at the proxy, every other provider is disabled,
   the staged agents listen `--agent-offset` above their shipped ports (give
   another offset and MCP port when a second staged server, such as the one
   the scripted walk signs in to, already holds 9151 and 5910),
   the staged MCP servers listen from `--mcp-port` up (the shipped 5010 belongs
   to whatever development server is running), and `secret_scan` is set to
   `mode: enforce`. Tracked `services/` is not
   touched. The shipped governance config runs every stage in warn mode, so
   without that one mode change nothing in the default config denies.
   The staged anthropic secret is a placeholder the proxy replaces with the
   scripted instance's key.
3. Starts the server, issues a PAT for the bootstrap admin and, through
   `POST /api/v1/documents`, creates the document the propose turn edits.
4. Starts the scripted instance on `turns.json` with that document's id and
   head revision filled in (`@TARGET_DOCUMENT@`, `@TARGET_REVISION@`) and
   the run's own name for the created document (`@CREATED_NAME@`).
5. Signs the harness in and runs the prompt. The script reads `README.md`
   (allowed), runs `echo AKIAIOSFODNN7EXAMPLE` (an AWS access key signature:
   denied), calls `drive_create`, then `drive_propose_edit` on the target.
   The first turn also requires the drive tools to be offered.
6. Asserts A1 to A8 (see the header of `run.sh`): after the run, the created
   document is read back through `GET /api/v1/documents` and
   `GET /api/v1/documents/{id}`, the proposal through
   `GET /api/v1/documents/{id}/proposals`, and the denial in
   `governance_decisions`. Prints the table and writes `e2e-summary.tsv`.

Everything it started is stopped on exit, Postgres included. The root (a
temporary directory unless `--root`) keeps `run.jsonl`, `login.jsonl`,
`upstream-requests.jsonl`, `e2e-summary.tsv` and `logs/`.
