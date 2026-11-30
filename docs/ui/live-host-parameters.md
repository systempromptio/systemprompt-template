# What the live host passes to the views

For the harness session (desktop host) and the mobile session (phone host). Every view in `extensions/ui/crates/ui-views` takes plain parameters and holds no fixture data; the host builds each model from the instance and passes it in. Written by the theming session on 2026-11-30 from lanes T3 and T4; not compiled until theming milestone 1, so read a signature in the source before relying on a detail here.

Rules that hold for all of them:

- A view never reads the instance. What it shows is what the host passed.
- A panel or control whose parameter is `None` is absent, not empty: the details toggle, the suggestions row, the session header.
- A destination the instance does not admit is passed with its reason and drawn disabled (N11). It is not left out.
- `size` is the `SizeClass` of the window. The same call draws desktop and phone.

## Frame

| Entry point | Parameters |
|---|---|
| `titlebar(t, &TitleBarModel, &TitleBarStatus, header: Option<El>, SizeClass, Dispatch<S>)` | `TitleBarModel { sidebar_open, project, projects, signed_in }`: `project` is the open project; its name is shown, never its path. `TitleBarStatus { instance: Option<&InstanceName>, sync: SyncLine, window_controls, inspector: Option<bool> }`: `window_controls` is `Cx::titlebar_inset`; `inspector` is `None` when there is nothing real to show, which removes the toggle. `header` is the `session_header` element when a session is open |
| `session_header(t, &HeaderParts { state: &HeaderState, session: &SessionId }, size, send)` | Core's loading, missing or ready state, with the run phase and the change summary |
| `sidebar(t, &SidebarModel, SidebarParts { destinations, search, filter, status, signed_in, open }, size, send)` | `SidebarModel` is the session rows by day, or an `EmptyList` reason. `Destination { id, label, icon, count: Option<u64>, selected, unavailable: Option<String> }`: list every destination the build has a screen for. `count` is what waits there (pending approvals, unread) and is drawn as a dot with the figure in the tooltip. `unavailable` is `None` when the instance admits it, else the one-line reason from `frame::admission_reason(page.admission)` (Drive, Governance and other extensions) or `frame::availability_reason(brain.availability)` (Brain); the row is then drawn muted, cannot be pressed and says why in its tooltip. The host also ignores `FrameIntent::OpenDestination` for an unavailable id, since the window's shortcuts cannot see the list |
| `frame(t, &FrameModel<K>, size, FrameParts, FrameEvents)` | `FrameParts { titlebar, sidebar, main, composer, gate, inspector: Option<El>, safe_area, width, drawer, inspector_drawer, drawer_edge_drag, reduced_motion }`: `gate` is the sign-in screen while gated; `inspector` is real content or `None`. `FrameEvents { send, drawer, inspector }` |

## Conversation, composer, docks, pickers

| Entry point | Parameters |
|---|---|
| `transcript(t, &TranscriptState, TranscriptHost, size)` | The rows, including the streaming one, approvals and their phases, and the following and unseen state. Streaming text is appended; the view stays pinned to the end while following |
| `composer(t, &ComposerState, ComposerHost, size, Placement)` | The draft, `attachments`, `model: Option<String>` (the chosen model's name), `tokens: Option<u64>` (session token use, drawn as "24.6k tokens" with the full count in the tooltip), `phase: SendPhase` (Sending, Streaming, Failed with its cause, otherwise Send) |
| `empty_session(t, suggestions: &[String], composer_el, size, send)` | Pass `&[]` when the host has no suggestions; the row is then absent |
| `dock(t, &DockState, size, DockHost, offline: bool)`, `with_composer(dock, composer)` | The pending approval or question |
| `picker(t, &PickerState, PickerParts { list: &PickerList, size, width, inset }, PickerHost)` | The model list comes from `pickers::model_items(...)` into `PickerList::Ready`. The opener's key held in the state anchors the panel |

## Sign-in, settings, governance, notifications, Drive, Brain

| Entry point | Parameters |
|---|---|
| `sign_in(t, &SignInModel { stage, address, default_instance, known, insets }, address_lens, size, send)` | `stage` from `stage_from(&SignInState, online)`. `default_instance: Option<&str>` is the brand's default instance; with `None` the address field is empty and says what to enter. `known` is the instances this device has used; `insets` the keyboard and safe-area height |
| `settings(t, &SettingsModel { section, load, account, models, default_model, rules, draft, theme, brand, about, search, saves, reduced_motion }, size, SettingsHost { send, governance, permission, pattern, search })` | `reduced_motion` only stops the save spinner |
| `live_line(t, &LiveLine { instance, sync, policy, scope, last }, size, send)`, `detail(t, &GovernanceDetail { admission, load, line, applied, decisions }, size, send)` | `admission` is whether the instance admits governance; unadmitted is one line saying why |
| `inbox(t, &InboxModel { load, notices, unread, capped, more }, size, send)`, `toasts(t, &queue, lens, open)` | |
| `drive_page(t, &DrivePage { admission, read, path, entries, version, selected, sort, searching, more, sync, issues_open, preview }, &search, DriveHost { read, search, send }, size)`, `drive_preview(t, &DrivePreview, size, send)` | `entries` is the flattened tree; `version` changes whenever the entries do |
| `brain_page(t, &BrainPage { availability, link, facts, filters, searching, more, selected, queue, open }, &edit, BrainHost { search, send }, size)`, `fact_detail(t, &FactOpen, size, send)` | `availability` is core's admission for the Brain; `link` is online, or offline with a saved time |

## Owed

- Two sign-in refusals (the instance serves no harness host; the account is not enabled for it) are one arm each in `signin/strings.rs` and `signin/model.rs` once core's fault type has the variants.
- The engine, harness and device imports become `systemprompt_screens` imports (theming lane T6) once the UI workspace pins the core head.
