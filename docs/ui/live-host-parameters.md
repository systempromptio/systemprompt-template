# What the live host passes to the views

For the harness session (desktop host) and the mobile session (phone host). Every view in `extensions/ui/crates/ui-views` takes plain parameters and holds no fixture data; the host builds each model from the instance and passes it in. Written by the theming session on 2026-11-30 from lanes T3 and T4; not compiled until theming milestone 1, so read a signature in the source before relying on a detail here.

Rules that hold for all of them:

- A view never reads the instance. What it shows is what the host passed.
- A panel or control whose parameter is `None` is absent, not empty: the details toggle, the suggestions row, the session header.
- A destination the instance does not admit is passed with its reason and drawn disabled (N11). It is not left out.
- `size` is the `SizeClass` of the window. The same call draws desktop and phone.
- Still by default is structural. Rune fades every element mounted after the first frame in over 0.3 s; `frame()` turns that off at its root. A root the host builds outside `frame()` (a sign-in window before the frame exists, a standalone window, a column that holds the frame plus the picker layer) needs the same one line, or what mounts in it fades: `let root = systemprompt_ui_components::motion::still_root(root);`

## Frame

| Entry point | Parameters |
|---|---|
| `titlebar(t, &TitleBarModel, &TitleBarStatus, header: Option<El>, SizeClass, Dispatch<S>)` | `TitleBarModel { sidebar_open, project, projects, signed_in }`: `project` is the open project; its name is shown, never its path. `TitleBarStatus { instance: Option<&InstanceName>, sync: Option<SyncLine>, status_open: bool, switcher: Option<bool>, palette: Option<bool>, window_controls: f32, inspector: Option<bool>, key_review: bool }`: each `Option` is a control the host wires; `None` leaves it out (not drawn, no space, no tab stop, no shortcut, no palette entry). `Some(open)` on `switcher`, `palette` and `inspector` is whether its popup or panel is open. `sync: None` removes the status dot and Retry in the bar and the sidebar foot. `key_review` is whether the host can review a changed signing key: with `false` a sync failure that needs one (`Fix::ReviewKey`) still shows as the failed dot and its line, but the Review key control is not drawn and `FrameIntent::FixSync(Fix::ReviewKey)` is not admitted; the live desktop app passes `false` until it has a key review. `inspector: None` also removes the details chord and palette entry. `window_controls` is `Cx::chrome_insets().leading` (see the caption section below). `TitleBarStatus::offers()` gives the `FrameOffers` the frame, `frame_key` and `palette_entries` take. `header` is the `session_header` element when a session is open |
| `session_header(t, &HeaderParts { state: &HeaderState, session: &SessionId }, size, send)` | Core's loading, missing or ready state, with the run phase and the change summary |
| `sidebar(t, &SidebarModel, SidebarParts { destinations, search, filter, status, signed_in, open, failed: Option<&str> }, size, send)` | `failed` is the cause when the session list did not load: the list becomes one line with the cause and a Retry icon that sends `FrameIntent::RetrySessions`. `SidebarModel` is the session rows by day, or an `EmptyList` reason. `Destination { id, label, icon, count: Option<u64>, selected, unavailable: Option<String> }`: list every destination the build has a screen for. `count` is what waits there (pending approvals, unread) and is drawn as a dot with the figure in the tooltip. `unavailable` is `None` when the instance admits it, else the one-line reason from `frame::admission_reason(page.admission)` (Drive, Governance and other extensions) or `frame::availability_reason(brain.availability)` (Brain); the row is then drawn muted, cannot be pressed and says why in its tooltip. The host also ignores `FrameIntent::OpenDestination` for an unavailable id, since the window's shortcuts cannot see the list |
| `frame(t, &FrameModel<K>, size, FrameParts, FrameEvents)` | `FrameParts { titlebar, sidebar, main, composer, gate, inspector: Option<El>, offers: FrameOffers, safe_area, caption_trailing, width, drawer, inspector_drawer, drawer_edge_drag, reduced_motion }` (set `offers` from `status.offers()`; `frame_key(state, ev, offers, send)` and `palette_entries(offers)` take the same value): `gate` is the sign-in screen while gated; `inspector` is real content or `None`. `FrameOffers { project_switcher, palette, instance, status, inspector, key_review }` (all `true` in `FrameOffers::ALL`); `offers()` derives `inspector` from `status.inspector.is_some()` and `key_review` from `status.key_review`. At Compact the details are a pushed page that replaces the session at once, with no slide and no edge-back drag: its back button, Escape and the system Back key send `FrameIntent::ToggleInspector`, and the host pops it. `FrameEvents { send, drawer, inspector }` |

### The title bar is the window's caption (NF-23, NF-27, NF-31)

The view's `titlebar` is one row across the whole window and is drawn as the caption: its empty parts carry Rune's `.window_drag()` (move, double-click maximise, right-click window menu) and every control keeps its presses. Over the sidebar's column it carries the brand mark, "systemprompt" and the sidebar toggle; the sidebar itself no longer has a head row on a desktop window. What the desktop host (`extensions/ui/hosts/desktop`) must pass:

| Where | What | Why |
|---|---|---|
| `main.rs` | `platform::window(app, theme, Some(systemprompt_ui_views::frame::title_bar_height(tokens)))` in place of `None`, with the brand's tokens | Rune drops the system caption and draws the Windows caption buttons over the bar's trailing edge at the bar's height (the density's desktop bar: 32 pt in systemprompt, 28 in Graphite); macOS gets a full-size content view with drag regions only |
| `live/view.rs`, `frame_app/view.rs` | `TitleBarStatus.window_controls = cx.chrome_insets().leading` at Regular and Wide, `0.0` at Compact | The leading inset: the macOS traffic lights (and the Windows buttons in a right-to-left language). It replaces `cx.titlebar_inset()`, which covers macOS only |
| same | `FrameParts.caption_trailing = cx.chrome_insets().trailing` at Regular and Wide, `0.0` at Compact | The trailing inset: the Windows caption buttons. The frame leaves that width at the bar's end (`caption-controls`), so no control sits under them. `FrameParts::new` defaults it to `0.0` |
| same | `TitleBarStatus.instance = Some(&InstanceName)` from the signed-in instance | The sidebar foot's account row draws the instance only when it is passed; `None` today, which left the foot a lone dot (NF-27) |
| same | a `Destination { id: "settings", label: "Settings", icon: &glyphs::GEAR, .. }` in `SidebarParts.destinations`, handled on `FrameIntent::OpenDestination("settings")` | Settings is a destination row in the foot; the live host lists none it can open today (NF-27) |
| same | `TitleBarStatus.sync = Some(app.sync_line())` (already passed) | The foot now says the state in words beside the dot ("Synced 5 min ago", "Offline since ...", from `strings::sync_short`) |
| same | the search field built with `.leading_icon(t.kit.glyph.search)` on Rune's `TextInput` (or `TextFieldProps::leading_icon`) | The sidebar places the host's field as given; the magnifier is the field's own (NF-31) |

Rows and controls on a desktop window are 28 to 32 pt (the theme's `row` at most); 44 pt is the Compact touch minimum only (NF-32). The content column is the window's ground: no card, no inset, one hairline at the sidebar's edge (NF-33).

## Conversation, composer, docks, pickers

| Entry point | Parameters |
|---|---|
| `transcript(t, &TranscriptState, TranscriptHost, size)` | The rows, including the streaming one, approvals and their phases, and the following and unseen state. Streaming text is appended; the view stays pinned to the end while following |
| `composer(t, &ComposerState, ComposerHost, size, Placement)` | `ComposerHost { state, send, offers: ComposerOffers { attach, edit_last } }`: a control the host does not wire is left out; `ComposerOffers::admits(&intent)` filters the host's own key table. `ComposerState`: the draft, `attachments`, `picking_model: bool` (the model picker is open, which marks the chip expanded so the picker anchors to it), `model: Option<String>` (the chosen model's name), `tokens: Option<u64>` (session token use, drawn as "24.6k tokens" with the full count in the tooltip), `phase: SendPhase` (Sending, Streaming, Failed with its cause, otherwise Send) |
| `empty_session(t, suggestions: &[String], composer_el, size, send)` | Pass `&[]` when the host has no suggestions; the row is then absent |
| `dock(t, &DockState, size, DockHost, offline: bool)`, `with_composer(dock, composer)` | The pending approval or question |
| `picker(t, &PickerState, PickerParts { list: &PickerList, size, width, inset }, PickerHost)` | The model list comes from `pickers::model_items(...)` into `PickerList::Ready`. The opener's key held in the state anchors the panel |

## Sign-in, settings, governance, notifications, Drive, Brain

| Entry point | Parameters |
|---|---|
| `sign_in(t, &SignInModel { stage, address, default_instance, known, insets }, address_lens, size, send)` | `stage` from `stage_from(&SignInState, online)`. `SignInProblem` has `Insecure` (the device's secure store cannot keep the sign-in: map `SignInFailure::Insecure` to it, not to `Incompatible`), `NoHarnessHost` and `NotEnabled`. `default_instance: Option<&str>` is the brand's default instance; with `None` the address field is empty and says what to enter. `known` is the instances this device has used; `insets` the keyboard and safe-area height |
| `settings(t, &SettingsModel { section, load, account, models, default_model, rules, draft, theme, brand, about, search, saves, reduced_motion }, size, SettingsHost { send, governance, permission, pattern, search })` | `reduced_motion` only stops the save spinner |
| `live_line(t, &LiveLine { instance, sync, policy, scope, last }, size, send)`, `detail(t, &GovernanceDetail { admission, load, line, applied, decisions }, size, send)` | `admission` is whether the instance admits governance; unadmitted is one line saying why |
| `inbox(t, &InboxModel { load, notices, unread, capped, more }, size, send)`, `toasts(t, &queue, lens, open)` | |
| `drive_page(t, &DrivePage { admission, read, path, entries, version, selected, sort, searching, more, sync, issues_open, preview }, &search, DriveHost { read, search, send }, size)`, `drive_preview(t, &DrivePreview, size, send)` | `entries` is the flattened tree; `version` changes whenever the entries do |
| `brain_page(t, &BrainPage { availability, link, facts, filters, kinds, kind_list, topics, topic, searching, more, selected, queue, open, tab, overview, recalls, recalls_more, audience, open_recall, disputes, resolving, replay, subjects, find, form, admin, .. }, &edit, BrainHost { search, graph, send, subject, field, edit_field, note, find }, size)`, `fact_detail(t, &FactOpen, size, BrainHost)` | `availability` is core's admission for the Brain; `link` is online, or offline with a saved time. Every read is a `Load` (`Idle`/`Loading` draws a skeleton, `Failed(Forbidden)` the page's refused callout, any other failure the failed callout with a retry). `admin` is true when core's overview answered with `scope: global`; it gates Mine/Everyone, Resolve and the proposals. `FactActs { can_erase, can_edit }` are the host's reading of admin or owner (a `user` scoped fact owned by the signed-in person); a refusal from core still comes back as `Forbidden` and is drawn as a callout. `field` and `edit_field` lend the text of the Add a fact and Edit fields inputs by index; `note` lends the resolution note, `find` the graph's find field |

## Owed

- The engine, harness and device imports become `systemprompt_screens` imports (theming lane T6) once the UI workspace pins the core head.
