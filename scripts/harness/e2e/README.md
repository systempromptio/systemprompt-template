# Harness end-to-end run

`run.sh` runs the desktop harness binary headless (`harness login --stdin`,
then `harness run`) against a real template server, the agents flavour,
whose model upstream is core's scripted instance. No call leaves loopback and
no inference is spent.

```
just harness-e2e [--core DIR] [--http-port 18080] [--pg-port 15432] [--root DIR] [--no-build]
```

`--core` is a core checkout at the rev `extensions/harness/Cargo.toml` pins
(default `$CORE`, else `../systemprompt-core`). The scripted instance builds
into `$CORE_TARGET_DIR` (default `target-core/`). The run refuses to start
while a real provider key variable is set.

## What it does

1. Starts the scripted instance with `turns.json`, behind
   `upstream-proxy.py`, a loopback proxy that writes one line per request to
   `upstream-requests.jsonl` (the scripted instance keeps its own record in
   memory only).
2. Stages the agents flavour with `scripts/flavour-setup.sh`, then edits the
   staged services copy under `.systemprompt/flavours/agents/services`: the
   anthropic endpoint points at the proxy, every other provider is disabled,
   and `secret_scan` is set to `mode: enforce`. Tracked `services/` is not
   touched. The shipped governance config runs every stage in warn mode, so
   without that one mode change nothing in the default config denies.
   The staged anthropic secret is the scripted instance's PAT.
3. Starts the server, issues a PAT for the bootstrap admin, signs the harness
   in and runs the prompt. The script reads `README.md` (allowed), then runs
   `echo AKIAIOSFODNN7EXAMPLE` (an AWS access key signature: denied).
4. Asserts A1 to A5 (see the header of `run.sh`), prints the table and writes
   `e2e-summary.tsv`.

Everything it started is stopped on exit, Postgres included. The root (a
temporary directory unless `--root`) keeps `run.jsonl`, `login.jsonl`,
`upstream-requests.jsonl`, `e2e-summary.tsv` and `logs/`.
