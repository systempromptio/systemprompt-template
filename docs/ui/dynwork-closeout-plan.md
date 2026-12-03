# DynWork port: the close-out plan (phase 8)

State as of 2026-12-03 10:40 CET. This is the working plan for what remains of the DynWork port. The running log of what happened is the "DynWork port" entries of section 11 in core's `documentation/future/README.md`; this file is the plan those entries refer to. Update the status column here when a wave or a part of one lands.

## Where it stands

| Item | State |
|---|---|
| Template `future` | `a5688f17`, every workspace pinned to core `14bc92fd5d` |
| Core `future` | carries three seam commits of this phase, not verified at that head (see "Owed first") |
| Ledger `docs/ui/dynwork-parity.tsv` | 754 rows: 298 done, 119 absent by the owner's ruling, 337 todo |
| Worklist `docs/ui/dynwork-audit-2026-12-03.tsv` | per-row verdict, targets and note for every open row: 243 partial, 94 missing |
| Open rows by area (partial / missing) | drive 48/6, docs 20/14, look 28/28, scheduled with plans 90/35, shell 44/11, remote 13/0 |

| Wave | What | Status |
|---|---|---|
| Step 0 | Start-up, the flaky phone test, the owner's decisions | done |
| A | The hosts use the core APIs that landed at `d54c32553f` | done, except the Remote page's live line |
| Seams | Core seams the owner's ruling calls for | written and pushed, not verified |
| B1 | Core halves of the ledger gaps | not started, apart from the seams |
| B2 | Template build and join, by area | not started |
| B3 | The open test rows | not started |
| C | Things that have never run | not started |
| D | Close | not started |

## The owner's rulings (2026-12-03)

1. All 119 not-ported proposals are accepted: `absent` in the ledger (`docs/ui/dynwork-not-ported-proposals.md`).
2. Architecture, in the owner's words: "we use drive and brain in core, they are our primitives, implementation should be in the extension, seams (only key things) should be cleanly landed in core". So DynWork-specific features live in template extensions built on core's Drive and Brain; core takes only the few general seams they need. Core's Brain of facts keeps the name Brain; nothing else is called Brain. The knowledge base is titled Knowledge.
3. Plans are not read-only: "we have remote execution in core, build the proper seam and extension".
4. A mention inside a document is a real mark in core's document model.
5. Knowledge access levels as the lane chose them stand; group grants are to work. They use the web extension's existing groups through its subject attribute provider, so core gains no groups.
6. Docx goes through the library core already uses, never a second one.
7. Update defaults stay: Later 4 h, Tonight 02:00 local, required countdown 60 s.
8. The local compose Postgres is `pgvector/pgvector:pg18` (done).

Decisions taken on the smallest-seam reading of ruling 2, to be confirmed or overturned by the owner: a knowledge node is a Drive folder with one Drive document per language; the indexing trigger is a reconcile job in the extension, with no extra core hook; signed links are Drive public links; the old `knowledge_*` tables are dropped with the core crates, since no instance ever ran them. Not extended to the other DynWork crates already in core (routines, remote, relay, live pages): the owner has not said whether they move.

## Taken by the desktop-repair session (owner's ruling, 2026-12-03 11:05 CET)

The owner tested the macOS desktop and ruled that a second session fixes what the test showed, in these files, pushing each unit. Close-out lanes build on what it pushes and do not rewrite these in parallel:

- **Drive browser**: one navigable browser in the centre (`crates/ui-views/src/drive/browser/**`, `hosts/desktop/src/live/drive/ui/{draw,browser,browser_intents}.rs`); the old page is no longer stacked under it.
- **Document view**: a size class from the document's own width, the drawer as tabs in a narrow pane, Accept and Reject on the proposal card (`drive/workspace/**`, `drive/proposal.rs`, `live/work/{view,draw,convert,intents}.rs`, `live/drive/ui/centre.rs`).
- **Scheduled list layout** (`scheduled/list/**`, `live/scheduled/draw.rs`); not `scheduled/form/**`.
- **Person UI session** (B1's row): `crates/infra/device` and the harness host surface.
- Also: light scheme under a dark system, title bar and status dots, switch and settings rows, Governance alignment, transcript tool rows, the question dock's free text.
- Landed in core: `drive_trash`, `drive_rename`, `drive_move` tools (`e5f1733bf8`), the question tool's `free_text` (`713dabba4d`), MCP tool titles (`4bcc5c26a9`). Landed here: `just harness-seed` (`9a8a466fc`).
- Person UI session, client half landed in core `future` (`crates/infra/device/src/accounts/person/**`, `systemprompt_harness::person::{PersonSession, PersonClient}`, changelog `device-person-ui-session.toml`; `exchange_code` now returns `ExchangedCode`, a breaking change for hosts). It reaches the template only with the pin of wave A step 2 (core `future` is 0.88.0, the template pins 0.87.0 at `14bc92fd5d`), which this session does not move. After that pin this session wires: `extensions/web/admin/src/handlers/ssr/ssr_bridge_device_link.rs` issuing `issue_device_link_code` from the `DEVICE_LINK_UI_*` parameters, a `person_ui` client in `services/identity/`, `PersonSession::take` in the desktop host and `person_client` in `hosts/desktop/src/live/work/review.rs`.
- **Root server build is red on core 0.88 (found 2026-12-03 20:30 CET).** Three causes, in order: (1) the root takes `extensions/ui/crates/messaging-wire` by path, so the root and UI pins must be the same rev or the lock holds two `systemprompt-identifiers` (the root was at `1dbf03e1f`, the UI at `09a0aca1f0`): this session moved the root, tests and phone-core pins to `09a0aca1f0` (`core-pin --check` passes, one copy); (2) core's `crates/domain/ai/src/extension/schemas.rs` included `../schema/ai_gateway_policies_cache_notify.sql`, one level short: fixed in core `2f53048866`; (3) still open, core's lane: `systemprompt-ai` (5 queries, e.g. `repository/request_analytics/tool_calls.rs:26`) and `systemprompt-mcp` (5 queries, `repository/event.rs`) have no entries in their per-crate `.sqlx/` since core `5f7f99a801`; regenerating needs a database migrated at core head (`r.tool_call_count`, `mcp_events` are absent from the local 0.87 database), so `scripts/sqlx-prepare.sh publish` there. Until then the `full` server on :8080 is the binary built at 17:21 CET on `14bc92fd5d` (it serves web's messaging at `a5fc2ad22`; it does not have the device-link `ui_*` page or the `harness-person-ui` client).
- Members and Messages: the same implementation as systemprompt-web `next` (owner's ruling), not a new design. `extensions/messaging`, `extensions/member-kit` and `extensions/ui/crates/messaging-wire` follow web by SHA (delta applied as a patch; each local difference is a gate reason and an upstream candidate); the desktop Messages destination is web's (`hosts/desktop/src/live/members/**`, `crates/ui-views/src/business/**`); Members is a thin local destination over web's `GET /api/messaging/directory`. In `flavour-full` only.

## Taken by the styling session (owner's ruling, 2026-12-03 11:45 CET)

The owner reviewed the installed Windows build and ruled a styling pass: Mica on the chrome only with opaque content, pages anchored to the leading edge and using the window's width, one page scaffold, one ladder of control states, the systemprompt brand in Light, Dark and System. It coordinates with the desktop-repair session and does not rewrite what that session holds; it builds on each unit as pushed. It holds, until it says otherwise:

- **Materials**: `crates/ui-theme/src/{materials,fixed}.rs`, `crates/ui-components/src/surface/**`, the material-only branches of `button/fill.rs` and `text_field/`.
- **Theme values and the contrast gate**: `themes/systemprompt/theme.json`, `tools/themegen/tests/**`, `crates/ui-theme/tests/snapshots/**`.
- **Component states** except the switch and the settings rows: `crates/ui-components/src/{radio,checkbox,text_field,select,focus,button,table,card,list_row,grouped,tabs}`, `crates/ui-theme/src/kit.rs`, their gallery stories.
- **The page scaffold**, a new module: `crates/ui-components/src/page/**`.
- **The headless picture of every page**: `hosts/desktop-tour/**`, `scripts/ui/tour.sh`.
- **Landed (`dc0e8626`, `994feafb`)**: the five items above; `ui-check` passes, the ui-components, ui-theme, themegen and gallery tests pass. Owed: one `just ui-themegen` at the head (the token files conflicted with a later regeneration and were left as the head had them).
- **In flight since 15:40 CET (wave 2, edited in a clean clone, pushed as one commit)**: the section host and content surfaces (`live/work/view.rs` `section_body`, `frame/window.rs`, `start_failure.rs`, the card's material branch); the sidebar (`frame/sidebar/**`); the pane frame, details panel and empty pane (`frame/details.rs`, `frame/work/{pane,columns}.rs`); Home (`home/**`); the Settings frame and forms (`settings/{page,layout,nav,rules,account,agents,shortcuts,about}.rs`, not the rows or the switch); Remote, Accounts, Knowledge (`remote/**`, `accounts/**`, `knowledge/**`, `live/{remote,knowledge}/draw.rs`); Scheduled detail, form, runs, credentials and proposals, `runs/**`, `plans/**`, Governance (`governance/**`, `live/scheduled/desks_draw.rs`; not `scheduled/list/**`); the composer and overlays (`composer/**`, `pickers/**`, the frame menus, and the kit's palette, menu, dialog, popover, toast, chip, tooltip). Brain, Drive, Notifications, Approvals, Messages, the switch, the settings rows, the title bar, the transcript rows and the scheduled list stay with their sessions.
- **The Inbox** (unheld, taken 2026-12-03): `crates/ui-views/src/notifications/{inbox,row}.rs`, its strings and `tests/notifications_states.rs`, drawn on `page::Page`. Keys kept: `inbox`, `mark-all`, `inbox-more`, `notice-<id>`. Behaviour (reads, marking, paging) is unchanged.

## Taken by the Brain session (owner's ruling, 2026-12-03 11:50 CET)

The owner reviewed the Brain page and ruled a rebuild: five tabs (Overview, Facts, Graph, Activity, Review), a graph drawn from core's real subject links, the recalls made for the signed-in person, per-kind health, and actions that reach core (dispute, resolve, edit fields, enter, erase). It builds on the kit as it stands and on the styling session's page scaffold when that lands; it does not write a page shell of its own. It holds, until it says otherwise:

- **The Brain views**: `crates/ui-views/src/brain/**` and their tests (`crates/ui-views/tests/brain_*`).
- **The Brain's host wiring**: `hosts/desktop/src/live/destinations/brain*.rs`; in the shared `live/*` files, added lines only.
- **The kit graph**: `crates/ui-components/src/graph/**` and its gallery story (edge labels, a legend, collapse and expand, focus, label collision).
- **Core's Brain read routes**: branch `pin/brain-reads` off the pin (`/overview`, `/recalls`, `/graph`, `/search`, `/disputes`, `/kinds`, `/topics`, and their `BrainClient` methods). The pin moves only when both other sessions are told.
- Left to the styling session: the outer column, title and gutter of the Brain page (the scaffold), the tour's picture of it, and the states of every kit control the page uses.

## Taken by the Drive session (owner's ruling, 2026-12-03 11:52 CET)

The owner reviewed the Drive on the installed Windows build against the web workspace (dynapps: one top bar, icon toolbar groups, outline, canvas and drawer, coloured carets) and ruled a native rebuild of the Drive surfaces to that standard, built on the shared primitives: the styling session's page scaffold and control states, and core's Drive types (no template copies of core types are added; a missing type is asked of the core session). It takes over the Drive browser and document view from the desktop-repair session as that session has pushed them (`1bbbee88`), and merges anything that session pushes there afterwards rather than overwriting it. It holds, until it says otherwise:

- **The Drive views**: `crates/ui-views/src/{drive,editor,sheet,slides}/**`, `crates/ui-views/src/frame/work/tabs.rs`, and their tests (`crates/ui-views/tests/{drive_*,editor_*,frame_pane_tabs,work_pane}.rs`).
- **The Drive's host wiring**: `hosts/desktop/src/live/drive/**`; in the shared `live/*` files, added lines only.
- **Kit pieces it adds**: `crates/ui-components/src/toolbar/**` (icon tool groups with overflow, for editors; not the page's toolbar), `crates/ui-components/src/page_head/**` (the document workspace's top bar), `crates/ui-components/src/glyphs/**` (formatting and document icons), and in `crates/ui-components/src/table/` the files `{column,grid,head,row,tests}.rs` and `strings/` (`TableView`: element cells, a sortable header, selection, row activation), with their gallery stories. `DataTable` stays the styling session's and stays source-compatible.
- Not edited until the styling session announces its commit: `crates/ui-components/src/lib.rs`, `crates/ui-gallery/src/stories/mod.rs`, the `mod` lines for `TableView` in `table/mod.rs`, and anything under `crates/ui-views` or `hosts/desktop` (its integration build compiles this checkout).
- Left to the styling session: the outer column, title and gutter of the Drive browser (the scaffold), the tour's pictures, the states of every kit control. Left to the web session: merging `future` into web `next`; walk part keys (`drive`, `drive-tree`, `drive-search`, `drive-sort`, `entry-*`) are kept or announced.

## Owed first (before any new wave)

These close out work that is already pushed.

1. **Verify the three core seams** on a core head that compiles (the CI session's `s/green` merge): `b94fce8bf2` remote live line, `0e1df9e3e7` run executor, `fea3418060` folder inherit switch and mention mark.
   - Run the five integration tests in `crates/tests/integration/files/src/documents_inherit_grants.rs`: they have never run.
   - Compile the last move of the audit methods from `members/remote/ledger.rs` to `history.rs`.
   - Make the inherit cut correct for devices: `path_changes`, `grant_gains`, `grant_removals`, `folder_paths`, `folder_trash`, `grant_events` and `drive_audience::folder_holders` still walk the uncut ancestor chain.
   - Wire `new_mentions` into `documents/service/landing.rs`.
   - Add the `sharing_stopped` event to the phone model (`crates/app/mobile/src/model/state.rs`).
2. **Pin the template** to that verified core head (`just core-pin`), fixing the public items the CI session renamed: `bind_work` moved to `members::work`; `RoutinesError`, `ThumbnailRefusal` and `UpdateError` variants became struct variants.
3. **Finish wave A**: the desktop Remote page reads `view.driving`, `view.recent` and `view.key_changed` and calls `stop_sharing`, `stop_sharing_all` and `acknowledge_key_change`; a Remote entry in Settings.

## Wave B: the ledger gaps

Input for every lane: its rows from `docs/ui/dynwork-audit-2026-12-03.tsv` with the audit notes. A lane closes a row by building it with tests, or reports why it cannot.

### B1: core, then pin

Seams only, per ruling 2. Each is a general capability of a core primitive.

| Part | Where | State |
|---|---|---|
| Run executor for extensions that run agent sessions | `crates/app/harness/src/members/routines` | written (`0e1df9e3e7`); Remote withheld until a host attaches a sessions client; a remote run's end carries no text; a local run cannot resume |
| Folder inherit switch | `crates/domain/files` | written (`fea3418060`), unverified |
| Mention mark | `crates/domain/files`, `crates/shared/models/src/documents` | written (`fea3418060`); Drive's live model (`collab/rich/model.rs`) has no mention entry yet |
| @Agent mention follower and share-card settle | harness Drive member | not started |
| Guard over the app's data folders | `crates/domain/engine` | not started |
| Person UI session with renewal | `crates/infra/device` | not started |
| Access requests and classification | Drive client | not started |
| Live-page runtime served by core's frame route | `crates/app/documents/src/live_pages`, `crates/entry/files` | not started |
| Linux install fallback | `crates/infra/update` | not started |
| Phone tokens through OAuth issuance; a person's token for relay revoke on unpair | relay entry, mobile | not started |
| Remove the knowledge crates from core | `crates/domain/knowledge`, `crates/entry/knowledge`, `shared/models/src/knowledge`, `identifiers/src/knowledge.rs`, `CoreId::KnowledgeHttp` | after the template extension stands |

### B1 in the template: the two extensions

| Part | Design | State |
|---|---|---|
| Knowledge client contract | `extensions/ui/crates/knowledge-wire` | done |
| Knowledge server on Drive (extension, MCP toolset, tests), admin routes under `/api/v1/knowledge/admin` | `docs/ui/dynwork-knowledge-extension-design.md` | not started; needs the inherit switch pinned |
| Phone knowledge calls in `extensions/mobile/core` | same | not started |
| Plans runner crate `extensions/ui/crates/plans-runner`, its host join and views | `docs/ui/dynwork-plans-runner-design.md` | not started; needs the executor pinned |
| Native editor's mention entry; docx through core's codec | none yet | not started |

### B2: template build and join

Area chains run in parallel; lanes inside a chain run in order because they share directories. Shared host files (`live/{effect,reduce,runner,mod,services,shell}.rs`) take added lines only; an integration lane closes each run.

1. Drive, then docs (workspace, live pages, editor, sheet, slides, knowledge).
2. Scheduled list and form, then runs, proposals and plans.
3. Shell accounts and sign-in, then shell sync, channel label, status simulator, glass.
4. Look.
5. Remote.

Known gaps to carry into these lanes: no web pane delivers frame messages to the live-page router on this platform (needs a raw passthrough in the pane report parser and a window loop that owns a `PaneHost`); write-call approval for live pages is not wired; a slash command sent from a draft does not carry the effort level.

### B3: tests

The roughly 260 test rows still open: for each, the named port test exists and passes, or the lane writes it.

After each run: re-run the audit lanes over the rows still open, mark what is done, push.

## Wave C: things that have never run

- The desktop-tour test binary's hang, diagnosed and fixed, so `ui-test` runs without the exclusion (`live::states_tests` alone takes about 8 minutes; the whole binary never ends).
- A live instance: `just server-status`, then `just stop` and `just start`; then Drive, the editor with two harness windows, Scheduled, knowledge and the relay over HTTP per `scripts/harness/e2e/README.md`.
- Knowledge search with vectors on the local pgvector image; pdfium fetched for a real PDF render test.
- Tours re-recorded; motion budgets measured (`extensions/ui/budgets.json`).
- Knowledge web admin pages in `extensions/web/admin`.
- Never tried anywhere: a real window, a phone or emulator, the web pane, `wss`, the Postgres relay store.

## Wave D: close

- `scripts/check-dynwork-parity.sh --strict` at zero, or every open row carrying the owner's decision.
- CHANGELOG entries and changelog fragments in both repos; `just schema-baseline` if the workspace version moved.
- Section 11's final entry, with the Windows walk on the rig, the macOS asks (web pane, glass, keep-running, tray) and the mobile session's asks (emulator run with a paired desktop, camera scan seam, bindings for the `remote` and knowledge features).
- Throwaway workspaces removed.

## How the runs work

- Two workflow runs per wave (build, then join plus integration), Opus lanes, under 10 lanes a run.
- Core lanes compile in throwaway workspaces under the scratchpad with members symlinked into core; never cargo in the core checkout; rustfmt file by file only (rustfmt on a `mod.rs` reformats the modules it declares).
- The core path patch stays off: push core, then `just core-pin`, whenever the UI needs new core code.
- The orchestrator verifies on the pinned tree before every push: `ui-check`, `ui-clippy`, `ui-fmt-check`, `ui-test`, `check-dead-pub`, `check-intent-coverage`, parity, `core-pin --check`; root build and `preflight-static` reported with upstream reds named.
- Commit core by explicit path, after `git status` shows no other session's merge in progress; compare modified files against HEAD ignoring whitespace and commas and revert format-only diffs.
- After merging `origin/future` in the template, run `cargo metadata --locked` in `extensions/ui`: another session can move the root pin without the UI workspace.
- Read the first line of every lane report: a message the owner types mid-run reaches the lanes, and one lane dropped its brief to answer it.
- Clean build folders and throwaway targets after every wave (`internal/clean.md` in core).

## Size

Wave B about 6M to 8M subagent tokens across three runs; C and D about 2M. If tokens are short, the order of value is: "Owed first", the two extensions, B2 for drive, docs and shell, then the rest.
