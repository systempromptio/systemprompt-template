# scripts/harness

Scripts for the harness desktop app: the Rune desktop host (crate
`systemprompt-ui-desktop` in `extensions/ui`, binary `harness`) and the
brand workspace it depends on (`extensions/harness`). A script lives here
when a recipe in `harness.just` and another caller (the pre-commit hook, the
evidence run) both need it, so the two cannot drift; anything one recipe alone
needs stays inline in `harness.just`.

| Script | Does |
|---|---|
| `toolchain.sh` | prints `rustc -Vv` and `cargo -V` as resolved from inside `extensions/harness` and from inside `extensions/ui`, the two directories whose `rust-toolchain.toml` the app's builds use |
| `cargo.sh` | runs `resolve`, `check`, `test`, `clippy`, `fmt-check` or `deny` from inside `extensions/harness` and then `extensions/harness/tests`, so rustup resolves the workspace's own toolchain (`fmt-check` uses the template's, for its `rustfmt.toml`); both build into `extensions/harness/target` unless `CARGO_TARGET_DIR` is set. `build-release` builds the `harness` binary from inside `extensions/ui` into `extensions/ui/target/release` |
| `walk/walk.sh` | the scripted walk of the real Windows window, run from WSL with no person in it: bundles HEAD to the Windows checkout and builds it there, signs a copy of the app in on its own data root (`harness --data-root`, a token minted on the local instance), runs each `walk/steps/*.json` against the window through `walk/walk.ps1` (pointer presses posted to that one window, typed keys and part positions through `harness --drive`), and writes the frames and `sheet.png` (`walk/sheet.py`) under `captures/<commit>/` on the Windows side. A segment named `*.fresh` starts signed out. The installed app is never touched |
| `seed-destinations.sh` | seeds Drive, Brain and Inbox rows on the local instance for the walk's user; see below |
| `seed-local.sh` (with `seed-lib.sh`, `seed-local-*.sh`) | `just harness-seed`: a general local seed so the desktop app has rows to test with; see "Seeding a fresh local instance" |
| `evidence/run`, `evidence/run.ps1` | the evidence run on macOS and Windows: the steps in `evidence/steps.txt` into an untracked `evidence/<host>-<timestamp>/` folder, `evidence/index.sh` writes its page |

## Seeding the destination pages

`seed-destinations.sh` fills the pages `50-notifications`, `60-brain` and `80-drive` walk, so
they are captured with rows in them. It runs against the local instance only (`localhost` or
`127.0.0.1`), reads the walk's `HARNESS_WALK_INSTANCE`, `HARNESS_WALK_PROFILE` and
`HARNESS_WALK_ADMIN`, and mints its key the way the walk does, so the rows belong to the user
the walk signs in as. It seeds a folder "Harness walk" with three Markdown documents (the first with a
comment and a reply, anchored to its last line), four brain facts of the first all-text kind under `services/brain/kinds/`,
and three notices on `instance-updates`. Nobody is told of their own notice, so the notices are
published by a second account, `harness-announcer`, which holds the admin role only while the
script runs. The API takes a session token, so each key is exchanged for one at
`/v1/auth/bridge/pat`, as a signed-in device does. `HARNESS_SEED_SESSION=ses_...` makes one notice about
that session. A row it already finds by title or name is not seeded again. No route or CLI
command creates a Brain proposal; only the `brain_analysis` job drafts them, so when none is open
the seed enters 50 facts of one kind under a subject of their own and runs the job, whose bloat
analysis then proposes retiring that kind. `HARNESS_SEED_ONLY` seeds some parts (drive, brain,
governance, inbox), `HARNESS_SEED_GOV_SESSIONS` names the sessions the governance calls are made
under, and `HARNESS_SEED_REQUIRE_PROPOSAL=1` fails when no proposal is open afterwards. A route that answers an error ends the run
naming it; a 404 from `/api/v1/brain` means the profile has the brain off.

## Seeding a fresh local instance

`just harness-seed [INSTANCE] [PROFILE]` (default `http://localhost:8080`, profile `full`) runs
`seed-local.sh`. It refuses any instance that is not `localhost`, `127.0.0.1` or `::1`, needs the
profile's flavour build (`target/flavour-<profile>/debug/systemprompt`), seeds only through the HTTP APIs
and the `systemprompt` CLI, and finds what an earlier run left by subject and text, title, name or slug, so
a second run seeds nothing twice. It mints keys the way `seed-destinations.sh` does (a PAT from the CLI,
exchanged at `/v1/auth/bridge/pat`; the JSON APIs refuse the PAT itself). `HARNESS_SEED_ONLY` takes any of
`planes members brain notify drive knowledge`.

| Part | Seeds |
|---|---|
| planes | `admin config planes apply --plane brain` and `--plane notifications`, `--mode insert-only`, so the kinds in `services/brain/kinds/` (`note`, `preference`, `policy`, `risk`) exist before a fact names them |
| members | `harness-ada` and `harness-grace` (people) and `harness-guest` (role `anonymous`), by `admin users create` |
| brain | twelve facts of four kinds at **org scope**, which every signed-in member reads (a user-scope fact is its author's alone): 2 candidate, 2 proposed, 5 confirmed, 1 disputed, 2 retired. **Stale and superseded are not seeded**: stale is set only when a document revision lands under a fact extracted from that document, superseded only by the store folding a revision; no route or command does either |
| notify | three `stream.published` notices on `instance-updates` for the admin, published by `harness-announcer` (admin role only while the seed runs), since nobody is told of their own notice. The kinds a person's act raises (share, mention, issue) are not seeded: core refuses them to a script's bridge credential |
| drive | folders "Team space" and "Client work", five documents (Markdown, text, CSV, HTML, Word); nothing is shared, for the same reason |
| knowledge | the space "Harness handbook", four documents (one nested), readable by role `user` |

**Scheduled tasks are not seeded.** The desktop reads them from the routines API at
`/api/dynwork/routines/v1` (`GET changes`, `PUT routines/{id}` with an `If-Match` revision, `PUT runs/{id}`),
which Governance serves. Neither core nor this template mounts that route, so no script can create a task on
this instance; the desktop's own local store (`systemprompt-routines`) is a file on the device, not reachable
from a seed. Seed tasks by creating them in the app, or once an instance serves that API.

## The walk's segments

`walk/walk.sh` runs every `walk/steps/*.json` in name order (`--steps "40-settings 90-chrome"`
runs some). Each starts a fresh copy of the app on the walk's data root, so a segment ends
where the next can start: the prefs it touched put back, on Home or a session. The step
verbs are listed at the top of `walk/walk.ps1`; the part keys and state fields a step names
are those `extensions/ui/hosts/desktop/src/live/drive/parts.rs` reports in `state.json`.

| Segment | Walks |
|---|---|
| `10-home` | the model picker, a typed send on Haiku and its reply streaming, Home, a tab, a new session, a narrow and a wide frame |
| `20-approvals` | a tool call approved and a second denied from the dock, a third allowed for good with Always allow, then Governance with that run's decision and rule |
| `30-signin.fresh` | the sign-in gate on a data root nobody signed in to |
| `40-settings` | Settings from the sidebar foot, each section in turn, a permission rule added in Permissions, Appearance switched to Dark and back to System, About |
| `50-notifications` | the tab strip's inbox button and unread dot, the app menu with its counts, Escape back from the inbox, the inbox's rows or its one-line empty state, a notice pressed (read, and opened where it leads somewhere), Mark all read by its key (Mod+Alt+A) and by its button |
| `60-brain` | the Brain's facts or its empty state, a status filter on and off, a fact opened and closed with Escape, the field filtering by kind |
| `70-governance` | the newest tab (the session 20-approvals ran a tool in), Governance with its rules and decisions, a rule opened into Settings, Permissions |
| `80-drive` | the tree, the sync folder line (captured, never pressed: it opens a system dialog), the first entry opened: a folder disclosed or a document's preview; the seeded `Launch plan.md` opened with its comment thread, a reply typed and sent, a search |
| `85-keys` | each destination opened by its key (Mod+Shift+D, B, L, I) and left with Escape, then Drive found in the palette and opened from it |
| `90-chrome` | the palette by Mod+K and by its bar control, a query, New session run from it; the project switcher's list; the details panel on and off; a narrow and a wide frame |
| `95-account.own` | Sign out from the palette and the gate it returns to |

A destination the instance does not admit is drawn disabled with its reason and reported
as `unavailable-<id>`: its segment captures it and passes. One the instance has said
nothing about is not listed, and the segment captures that and passes.

A segment sets up what it needs before its window starts. `steps/<segment>.turns.json` holds
the model turns it sends: walk.sh starts core's scripted instance on them for that segment
alone and points the server's recording proxy at it (`HARNESS_WALK_UPSTREAM`, the
`upstream-target.json` that `e2e/run.sh --hold` prints), so a segment never spends another's
turns and never reaches a real model. `steps/<segment>.setup.sh` seeds through the instance's
API (`seed-destinations.sh`): the Drive tree for `80-drive` and `85-working-pane`, an open
Brain proposal for `60-brain`, and governance decisions under the sessions the window last had
open for `70-governance`. A setup that fails fails its segment.

With `--on-screen` every capture and press first checks that the copy is the foreground window,
wholly on the desktop and the owner of its pixels, and that its element tree answers; it is
raised once, and then the capture is refused: no PNG, the step fails "window not in front", and
the proof marks the segment red with the foreground window's title.

A segment named `*.fresh` starts signed out with no folder. One named `*.own` is signed in
on a data root of its own with its own key, so what it ends (signing out) leaves the walk's
session alone.

| Flag | Does |
|---|---|
| `--no-build` | walks the build already on the Windows side |
| `--steps "A B"` | runs only the named segments |
| `--theme dark\|light` | starts each copy in that scheme |
| `--renderer cpu\|gpu\|auto` | `HARNESS_RENDERER`; `cpu` walks the CPU renderer |
| `--material mica\|micaalt\|acrylic\|none` | `HARNESS_MATERIAL`, the window's backdrop |
| `--reduce-transparency` | `RUNE_REDUCE_TRANSPARENCY=1` for the copy alone, read by Rune as the system's Reduce Transparency |
| `--reduce-motion` | `HARNESS_REDUCE_MOTION=1` for the copy alone, read once at start and held over the system's Reduce Motion |
| `--on-screen` | raises the copy and reads the screen, where DWM materials are drawn |
| `--display left` | moves the copy (not activated) to the leftmost monitor's work area at that display's scale, so it runs uncovered there while the owner works on other displays; with `--on-screen` it is raised there |
| `--tag NAME` | captures under `captures/<commit>-NAME` so variants sit side by side |

The accessibility variants of Home, each beside the plain walk:

```
scripts/harness/walk/walk.sh --no-build --steps 10-home --renderer cpu --tag cpu
scripts/harness/walk/walk.sh --no-build --steps 10-home --reduce-transparency --on-screen --tag clear
scripts/harness/walk/walk.sh --no-build --steps 10-home --reduce-motion --tag calm
```

Reduced motion has no variant: neither Rune nor the host reads an override for it, only the
system's own setting.

`walk/sheet.py` lays the captures out one band per segment, headed by its name and result.

The check, tests, clippy and UI gates of the app itself run through the
`ui-*` recipes (`ui.just`, `scripts/ui/cargo.sh`).

Every script here runs on macOS and Linux, and under Git Bash on a Windows
runner: no GNU-only flags.

The flavour-wide scripts stay in `scripts/`: `flavour.py` reads
`flavours/harness/flavour.yaml`, `flavour-build.sh`, `flavour-smoke.sh`,
`flavour-metrics.sh` and `flavour-setup.sh` branch on its `artefact`.
