# DynWork parity: rows proposed as not ported

The parity ledger (`docs/ui/dynwork-parity.tsv`) holds one row per DynWork test, source file, contract and string table. An audit on 2026-12-03 read every open row against the port. The 119 rows below have no behaviour a native app needs, in the audit's reading: CSS whose values became theme tokens, Electron and OpenCode seams, web build scripts, type shims, test fakes and demo fixtures. **Ruled on 2026-12-03: the owner accepted all 119.** Each is `absent` in the ledger with this reason, dated.

Sources are relative to their repository (`dynwork-desktop@main` or `systemprompt-dynapps@next`).

## brain (2)

| Source | Why it is proposed as not ported |
|---|---|
| `dynwork-desktop@main:dynwork/packages/gui/src/views/brain/brain.css` | Stylesheet for the web Brain view; its values are theme tokens in the native knowledge views. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/brain/demo.ts` | Built-in demo data from a mockup; the native knowledge views read real spaces from core. |

## drive (21)

| Source | Why it is proposed as not ported |
|---|---|
| `dynwork-desktop@main:dynwork/packages/gui/src/drive/contract.ts` | Electron IPC channel definitions (Drive, Shares, Seen, Frames, LivePages) between renderer and main; the native host calls core DriveClient in process, so no IPC contract is needed. The frame report shapes live in the webview report parser. |
| `dynwork-desktop@main:dynwork/packages/gui/src/drive/bridge.ts` | Renderer-to-main RPC bridge with refresh and person-ask relay; the native host reaches the Drive in process through its actions layer. |
| `dynwork-desktop@main:dynwork/packages/gui/src/drive/client.ts` | Electron window connection holder for the IPC client; no native counterpart needed. |
| `dynwork-desktop@main:dynwork/packages/gui/src/drive/docx-vendor.ts` | SRI pin list for the vendored web docx editor modules and wasm; the native app does not load the web editor. |
| `dynwork-desktop@main:dynwork/packages/gui/src/drive/docx-view.ts` | Electron session partition hosting the hidden docx renderer page; an Electron-only seam. |
| `dynwork-desktop@main:dynwork/packages/gui/src/drive/main.ts` | Electron main-process wiring of the drive service to accounts and windows; the native host composes this in hosts/desktop live/drive. |
| `dynwork-desktop@main:dynwork/packages/gui/src/drive/thumb-view.ts` | Offscreen Electron renderer that draws thumbnails client-side; core renders thumbnails server-side, so the client renderer is not needed. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/drive/drive.css` | Web stylesheet; its values are theme tokens and Rune layout in the native views. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/src/drive/answer.ts` | JSON encoder shim stripping undefined keys for the Effect RPC codec; serde handles this. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/src/drive/capabilities.ts` | Per-instance feature switches for 0.83/0.84 servers awaiting deliveries; the native app targets the pinned core which has them all. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/src/drive/fake-broker.ts` | Test fake of the live-page broker. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/src/drive/fake.ts` | Test fake of the instance; core has the scripted instance for this. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/src/drive/rpc.ts` | RPC method table between plugin and window; no process boundary in the native host. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/src/drive/runtime.ts` | Plugin lease and saved-state adoption across the OpenCode plugin process; the harness drive member owns lifecycle natively. |
| `dynwork-desktop@main:dynwork/packages/gui/test/drive/client.test.ts` | Tests the Electron window connection holder, which has no native counterpart. |
| `dynwork-desktop@main:dynwork/packages/gui/test/drive/docx.test.ts` | Tests the vendored web docx renderer page and its load policy, an Electron-only seam. |
| `dynwork-desktop@main:dynwork/packages/gui/test/views/drive/docx.test.ts` | Tests marks on the web docx editor's blocks, which the native rich view does not use. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/drive/answer.test.ts` | Tests the RPC encoder shim. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/drive/capabilities.test.ts` | Tests per-version capability switches that the pinned core makes moot. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/drive/runtime.test.ts` | Tests the plugin lease and process runtime, an OpenCode-only seam. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/drive/service.test.ts` | Tests the RPC service wrapper. |

## look (28)

| Source | Why it is proposed as not ported |
|---|---|
| `dynwork-desktop@main:dynwork/packages/ui/src/contract.ts` | Checks CSS override hooks against OpenCode data-component/data-slot sources; the native views have no upstream DOM to restyle. |
| `dynwork-desktop@main:dynwork/packages/branding/src/wordmark.css` | A dark-mode opacity override of an upstream DOM layer; no native equivalent needed. |
| `dynwork-desktop@main:dynwork/packages/ui/legacy/bubble.css` | The flag-off pre-redesign bubble look; the native port ships only the redesign. |
| `dynwork-desktop@main:dynwork/packages/ui/overrides/button.css` | Pill buttons, variants, press scale and focus ring are kit values in the dynwork theme declaration. |
| `dynwork-desktop@main:dynwork/packages/ui/overrides/contexts.css` | Specificity fixes for OpenCode contexts (search field pills); the native kit draws one search field look from tokens. |
| `dynwork-desktop@main:dynwork/packages/ui/overrides/dialog.css` | Dialog radius, shadow, backdrop and padding are theme tokens of the kit sheet dialog. |
| `dynwork-desktop@main:dynwork/packages/ui/overrides/input.css` | Text field border, radius and focus ring are theme tokens. |
| `dynwork-desktop@main:dynwork/packages/ui/overrides/menu.css` | Menu box and row metrics are theme tokens of the kit menu. |
| `dynwork-desktop@main:dynwork/packages/ui/overrides/popover.css` | Popover surface values are theme tokens. |
| `dynwork-desktop@main:dynwork/packages/ui/overrides/select.css` | Select values are theme tokens. |
| `dynwork-desktop@main:dynwork/packages/ui/overrides/settings.css` | Settings card and row typography restyle OpenCode classes; native settings take theme tokens. |
| `dynwork-desktop@main:dynwork/packages/ui/overrides/shell.css` | Window ground, region cards and 6 px insets are surface roles and layout tokens in the theme. |
| `dynwork-desktop@main:dynwork/packages/ui/overrides/sidebar.css` | Sidebar row and active pill colours are surface roles in the theme. |
| `dynwork-desktop@main:dynwork/packages/ui/overrides/switch.css` | Switch values and its control spring are theme tokens. |
| `dynwork-desktop@main:dynwork/packages/ui/overrides/toast.css` | Toast inversion is the dw-toast extras in the theme. |
| `dynwork-desktop@main:dynwork/packages/ui/overrides/tooltip.css` | Tooltip values are theme tokens. |
| `dynwork-desktop@main:dynwork/packages/ui/script/chat-parts.ts` | Build script writing SVG assets for CSS; native draws in Rune. |
| `dynwork-desktop@main:dynwork/packages/ui/script/font.ts` | Build-time font advance measurement for generating CSS container queries. |
| `dynwork-desktop@main:dynwork/packages/ui/script/foot.ts` | Build script writing foot.css. |
| `dynwork-desktop@main:dynwork/packages/ui/script/tokens.ts` | Build script turning tokens.json into CSS; the theme JSON is read directly. |
| `dynwork-desktop@main:dynwork/packages/ui/src/components/foot.css` | Generated container queries; the behaviour is the foot fit (foot.ts). |
| `dynwork-desktop@main:dynwork/packages/ui/src/components/view-shell.css` | View header and sub-navigation styling are kit tokens. |
| `dynwork-desktop@main:dynwork/packages/ui/src/contexts.ts` | An inventory of OpenCode CSS contexts for specificity; no native meaning. |
| `dynwork-desktop@main:dynwork/packages/ui/src/flag-view.tsx` | The redesign flag toggle; the native port ships only the redesigned look. |
| `dynwork-desktop@main:dynwork/packages/ui/src/flag.ts` | The dynwork-ui-v2 flag switches CSS; native has no old look to switch to. |
| `dynwork-desktop@main:dynwork/packages/ui/test/cascade.test.ts` | Tests CSS specificity against OpenCode contexts. |
| `dynwork-desktop@main:dynwork/packages/ui/test/contract.test.ts` | Tests OpenCode hook existence. |
| `dynwork-desktop@main:dynwork/packages/ui/test/flag.test.ts` | The redesign flag is not ported. |

## plans (4)

| Source | Why it is proposed as not ported |
|---|---|
| `dynwork-desktop@conversation-plans:dynwork/packages/gui/src/plans/plans.css` | Stylesheet whose values became theme tokens in the Rune views. |
| `dynwork-desktop@conversation-plans:dynwork/packages/server-plugin/src/plans/flag.ts` | Release-channel flag gating plans to canary/dev; a build-channel seam, not behaviour. |
| `dynwork-desktop@conversation-plans:dynwork/packages/gui/test/plans/flag.test.ts` | Tests channel gating of plans, a build-channel seam. |
| `dynwork-desktop@conversation-plans:dynwork/packages/server-plugin/test/plans/probe-live.test.ts` | Probes OpenCode session behaviour (automation-run prefix, session.wait) for the plugin; OpenCode-only seam. |

## remote (7)

| Source | Why it is proposed as not ported |
|---|---|
| `dynwork-desktop@main:dynwork/packages/gui/src/remote/legacy.ts` | Reads the pre-service Electron main store for adoption; its own RUNE note says a Rune install has no such store. |
| `dynwork-desktop@main:dynwork/packages/mobile-model/src/shapes.ts` | Structure differ for the OpenCode session recorder script; the port reads core transcripts and keeps fixed fixtures, no recorder. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/src/remote/client.ts` | Electron main typed RPC caller over loopback; its RUNE note says a Rune client calls the member directly. |
| `dynwork-desktop@main:dynwork/packages/gui/test/remote/bridge.test.ts` | Tests the Electron window/main/service lease and legacy-store adoption, which the native harness does not have. |
| `dynwork-desktop@main:dynwork/packages/gui/test/remote/isolation.test.ts` | Tests the macOS install-channel script and the DynWork service port override, build tooling with no native counterpart. |
| `dynwork-desktop@main:dynwork/packages/mobile-model/test/fixtures.test.ts` | Checks the Hermes bundle and the OpenCode recorder output; the port ships converted fixtures read by remote_model tests. |
| `dynwork-desktop@main:dynwork/packages/mobile-model/test/shapes.test.ts` | Tests the recorder shape differ, which was not ported (see shapes.ts). |

## scheduled (14)

| Source | Why it is proposed as not ported |
|---|---|
| `dynwork-desktop@main:dynwork/packages/gui/src/routines/client.ts` | Solid signal holding the live Ipc client for views; the native shell reaches RoutinesHandle directly, so there is no window/main Ipc to hand over. |
| `dynwork-desktop@main:dynwork/packages/gui/src/routines/i18n/said.ts` | Reverse-maps main English text to translation keys because main wrote English over Ipc; the native port uses typed word enums per locale so no reverse lookup is needed. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/agents/agents.css` | Stylesheet whose sizes and colours became theme tokens and Rune layout in the scheduled views. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/agents/editor.css` | Form stylesheet; its sizes and breakpoints became theme tokens and Rune layout. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/agents/escape.ts` | DOM shim marking dropdowns as Escape owners in the web dialog stack; Rune bindings route Escape per layer. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/agents/proposal.css` | Proposal card stylesheet, replaced by Rune drawing in proposals/card.rs and theme tokens. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/runs/runs.css` | Runs panel stylesheet replaced by theme tokens and Rune layout. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/src/routines/demo.ts` | Fictional demo routines for a mockup; the port has fakes for tests and the app needs no demo backend. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/src/routines/rpc.ts` | The dynwork.routines RPC schema between service and window; the native client calls RoutinesHandle in-process. |
| `dynwork-desktop@main:dynwork/packages/gui/test/routines/handover.test.ts` | A source-hygiene test that the TypeScript tree carries no farm handover markers; it guards that repository, not app behaviour. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/cloud-homes.test.ts` | Tests the OpenCode server plugin's home folder for a user versus the superuser; a native client has no such seam. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/routines/farm.test.ts` | Tests the pre-farm skeleton backend that answered not-implemented; the port went straight to the real farm client. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/routines/registry.test.ts` | The pluggable backend registry let a real backend replace its fake; the port has a fixed local store and farm client, no registry. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/runs-live.test.ts` | The automation-run session prefix that keeps OpenCode from waking the anchor is an OpenCode-only seam. |

## shell (40)

| Source | Why it is proposed as not ported |
|---|---|
| `dynwork-desktop@main:dynwork/packages/gui/src/accounts/bridge.ts` | The renderer-to-service subscription with retry and resubscribe exists because accounts lived in a separate service process; the Rune app reads the accounts change feed in process (core:crates/infra/device/src/accounts/handle.rs). |
| `dynwork-desktop@main:dynwork/packages/gui/src/accounts/index.ts` | Plugin definition and re-exports for the OpenCode GUI plugin host; no behaviour. |
| `dynwork-desktop@main:dynwork/packages/gui/src/accounts/ipc.ts` | Electron IPC implementation of the accounts contract; the native app calls the accounts API directly. |
| `dynwork-desktop@main:dynwork/packages/gui/src/accounts/renderer.ts` | Renderer-side IPC client handle; an Electron process seam. |
| `dynwork-desktop@main:dynwork/packages/gui/src/accounts/ui/accounts.css` | Stylesheet whose values became theme tokens; the accounts views draw with ui-theme. |
| `dynwork-desktop@main:dynwork/packages/gui/src/brand.css` | Brand colour variables, now theme tokens in ui-theme. |
| `dynwork-desktop@main:dynwork/packages/gui/src/service.ts` | Layout of the separate OpenCode background service (ports, XDG dirs, plugin path); the Rune app runs no such service. |
| `dynwork-desktop@main:dynwork/packages/gui/src/signin/connect.css` | Stylesheet of the connect form, now theme tokens. |
| `dynwork-desktop@main:dynwork/packages/gui/src/signin/flag.ts` | Removes a localStorage key left by the old mock sign-in; there is no renderer storage to migrate. |
| `dynwork-desktop@main:dynwork/packages/gui/src/signin/index.ts` | Re-exports only. |
| `dynwork-desktop@main:dynwork/packages/gui/src/signin/signin.css` | Stylesheet of the sign-in screen, now theme tokens. |
| `dynwork-desktop@main:dynwork/packages/gui/src/sync/bridge.ts` | Renderer-to-service sync subscription with service retry; the sync engine runs in process. |
| `dynwork-desktop@main:dynwork/packages/gui/src/update-test/main-off.ts` | Empty stub swapped in for builds that are not update tests; a Vite build seam. |
| `dynwork-desktop@main:dynwork/packages/gui/src/update-test/renderer-off.ts` | Empty stub swapped in for builds that are not update tests; a Vite build seam. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/badges.css` | Badge styles, now theme tokens. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/brand.css` | Sidebar brand styles, now theme tokens. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/clock.tsx` | A custom SVG clock icon for the Scheduled row; the native glyph set provides it. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/nav.css` | Navigation styles, now theme tokens. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/primary.css` | Primary button styles, now theme tokens. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/shell.tsx` | A re-export of the view shell from the ui package. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/titlebar.css` | Titlebar styles, now theme tokens and the native titlebar. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/v2.ts` | The redesign feature flag; the port draws the redesign only. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/vibrancy.css` | Transparent chrome over Electron vibrancy; the native window effect replaces it. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/src/lease.ts` | The client lease kept a separate background service from running app-only work after the window closed; the native app runs that work in its own process. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/src/shell.ts` | Restores the user XDG variables the OpenCode service overrode for its shells; there is no such service environment in the port. |
| `dynwork-desktop@main:dynwork/packages/sp-client/src/index.ts` | A TypeScript barrel re-exporting modules; no behaviour, the Rust crate root plays this role. |
| `dynwork-desktop@main:dynwork/packages/sp-client/src/server.ts` | A TypeScript entry that re-exports the client without the phone module for plugin packaging; a native build has no such seam. |
| `dynwork-desktop@main:dynwork/packages/gui/test/accounts/client.test.ts` | Pins the HTTP RPC from the Electron window to the plugin sidecar; the native app calls the harness in-process, so no such wire exists. |
| `dynwork-desktop@main:dynwork/packages/gui/test/accounts/registration.test.ts` | Tests OpenCode built-in registration and window-entry composition in Electron/Solid; the native shell has no plugin registry. |
| `dynwork-desktop@main:dynwork/packages/gui/test/naming/naming.test.ts` | Rewrites OpenCode to DynWork in upstream catalogs; the native app has its own strings and no upstream catalog to rename. |
| `dynwork-desktop@main:dynwork/packages/gui/test/service/service-layout.test.ts` | Specifies the sidecar service ports, paths and channel layout of the Electron+OpenCode service; native data roots are covered separately by data_root_tests. |
| `dynwork-desktop@main:dynwork/packages/gui/test/signin/flag.test.ts` | Migrates away a mock sign-in localStorage key; web storage only. |
| `dynwork-desktop@main:dynwork/packages/gui/test/sync/bridge.test.ts` | Tests the window-to-plugin sync bridge over the sidecar lease and event stream; the native harness runs the sync engine in-process. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/accounts/background.test.ts` | Lease-driven secret retention in a sidecar that outlives the window; the native app holds secrets in-process with no lease. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/automations-off.test.ts` | Checks upstream OpenCode Automations are disabled in the sidecar config; there is no OpenCode service. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/contract.test.ts` | Pins the OpenCode plugin hooks and transforms DynWork registers; the native harness has no OpenCode plugin API. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/gateway/client.test.ts` | Tests main pushing JWTs to the sidecar plugin over HTTP and reading its event stream; in-process natively. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/schema.test.ts` | Checks committed JSON Schema files for the TS RPC contracts; Rust types are the contract natively. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/service-lease.test.ts` | The client lease of the sidecar service; the native app has no separate service process. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/service-script.test.ts` | Starts the OpenCode service without Electron from a script; dev tooling with no native counterpart. |

## workspace (3)

| Source | Why it is proposed as not ported |
|---|---|
| `systemprompt-dynapps@next:storage/files/js/workspace/pane-dom.js` | DOM helper vocabulary for building panes as text-only elements; Rune views need no equivalent. |
| `systemprompt-dynapps@next:storage/files/js/workspace/panes.js` | Mounts drawer panes into the web block editor page's rail; the native workspace has one drawer. |
| `systemprompt-dynapps@next:storage/files/js/workspace/registry.js` | The web workspace's runtime registration surface for editors, tabs and commands; the native views wire these statically through intent tables. |

## scheduled: cloud chat (15, ruled 2026-12-06)

A separate ruling from the 119 above: the owner ruled on 2026-12-06 that DynWork's cloud chat server and client are not ported. Each row is `absent` in the ledger with the reason "cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages (owner's ruling 2026-12-06)".

| Source | Why it is not ported |
|---|---|
| `dynwork-desktop@main:dynwork/packages/gui/src/routines/farm/conversation.ts` | Cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages. |
| `dynwork-desktop@main:dynwork/packages/gui/src/views/agents/cloud-chat.ts` | Cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/src/cloud.ts` | Cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages. |
| `dynwork-desktop@main:dynwork/packages/gui/test/routines/farm-conversation-live.test.ts` | Cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages. |
| `dynwork-desktop@main:dynwork/packages/gui/test/routines/farm-conversation-real.test.ts` | Cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages. |
| `dynwork-desktop@main:dynwork/packages/gui/test/routines/farm-conversation.test.ts` | Cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages. |
| `dynwork-desktop@main:dynwork/packages/gui/test/views/agents/cloud-chat.test.ts` | Cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/cloud-live.test.ts` | Cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/cloud-repair.test.ts` | Cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/cloud-stranded.test.ts` | Cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/cloud-stream.test.ts` | Cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/routines/farm-backend-account.test.ts` | Cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/routines/farm-backend-agents.test.ts` | Cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/routines/farm-backend-runs.test.ts` | Cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages. |
| `dynwork-desktop@main:dynwork/packages/server-plugin/test/routines/farm-cloud.test.ts` | Cloud chat not ported: a run is opened through its own session; person-to-person talk is Messages. |
