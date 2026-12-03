# The desktop Drive on the shared section: mapping

Written 2026-12-03 from a read of future at 9c0893c6, before the migration. Line numbers are as of that commit. Paths are relative to extensions/ui.

## A. The section's surface (`crates/ui-sections/src/drive/`)

**DriveState** (`state.rs:155-184`)

| Field | Meaning |
|---|---|
| `locale` 156 | language for words |
| `scope` 157 | Recent / Mine / Shared (`model.rs:11`) |
| `trail` 159 | folders opened from the top; the last one is the folder shown |
| `entries` 161 | `None` until the first read answers |
| `more`, `loading_more` 162-163 | paging |
| `failed` 164 | read failure; cleared by `read_afresh` (`reduce/mod.rs:38`) |
| `search` / `query` 165-167 | what is typed / the query the shown rows answer |
| `order` 168 | `{key: Name\|Modified, descending}` (`model.rs:165-176`) |
| `selected` 170 | `Some` while picking rows |
| `sheet` 171 | one overlay: Menu, Create, Sort, Name, Move, Trash, Share, Comments, Revisions, RestoreRevision (`:66-79`) |
| `naming`, `people`, `commenting` 174-176 | text fields lent to views |
| `page` 177 | List or Document(id) |
| `reader` 178 | open document: opened, body, comments, sending, revisions, viewing, restore_proposed (`:120-135`) |
| `optimism` 179 | Renamed/Removed changes not yet kept |
| `uploading` 180 | the name of the single upload under way |
| `trashed` 181 | for undo |
| `notice` 182 | message shown |
| `tickets` 183 | ticket counter |

`shown()` (`:228-256`) applies optimism, puts folders first, then sorts.

**DriveIntent** (`intent.rs:9-62`), one line per group:
- Browse: Show(scope), Open, OpenCrumb, Up, Search, ClearSearch, AskSort, SortBy, Refresh, More.
- Sheets: ToggleMenu, CloseSheet, AskCreate.
- Create: AskNewFolder, AskNewDocument, Upload.
- Rename: AskRename, SubmitName.
- Move/copy picker: AskMove, AskCopy, PickerOpen, PickerUp, PickerConfirm.
- Trash: AskTrash, ConfirmTrash, UndoTrash, DismissTrashed.
- Selection: Select, ToggleSelect, SelectAll, ClearSelection, AskMoveSelected, AskTrashSelected.
- Reader: Back, RetryBody, ShowComments, SendComment, SettleComment, ShowRevisions, ViewRevision, AskRestoreRevision, ConfirmRestoreRevision.
- Share: AskShare, FindPeople, SetLevel, ShareWith, InviteTyped, Revoke, CreateLink, CopyMadeLink, RevokeLink, RevokeInvite.
- DismissNotice.

**DriveRequest** (`port.rs:14-112`)
- Read{scope, folder, query}; More; Folders(parent).
- CreateFolder / CreateDocument{ticket, name, parent}; Upload{parent} (the host runs its own picker).
- Rename / Move / Trash{ticket, Target}; Copy{ticket, id, name, to}; Restore{ticket, id} (untrash).
- Open(id); Body{id, kind, revision}; Comment{id, body}; SettleComment{id, comment, reopen}; Revisions(id); RestoreRevision{id, revision, head}.
- Access(id); FindPeople; Share; Invite; Revoke; RevokeInvite; CreateLink; RevokeLink; CopyText.

**DriveAnswer** (`port.rs:135-186`)
- Listed{listing, extends}; Folders{parent, folders}.
- Kept(ticket); Created{ticket, entry}.
- Uploading(name); Uploaded(Option<entry>).
- Opened; Body; Comments; Commented; Revisions; RevisionRestored{proposed}.
- Access{sharing}; People{query, found}; Shared; LinkMade.
- Refused{asked, problem}.

The trait is `DrivePort { drive(), request() }` (`:193-196`).

**How the phone carries requests out** (`crates/ui-phone/src/live/drive/mod.rs`): each request becomes a `DriveCall` (`:26`). It runs async (`:146`), and every answer is pushed back as `Update::Drive` (`:137`). A failed call becomes `Refused{asked(req)}` (`:68-96`, `:130-134`). Upload and CopyText are carried out on the device (`:124`).

**The desktop pattern to copy** is `impl ScheduledPort for LiveApp` (`hosts/desktop/src/live/scheduled/port.rs:112-123`). `carry()` pushes an `Effect` or answers at once, then the notice is turned into a toast.

## B. Mapping

**BrowserIntent** (`crates/ui-views/src/drive/browser/mod.rs:52-106`; the host handles it in `hosts/desktop/src/live/drive/ui/browser_intents.rs:142-198`)

| Desktop | Section |
|---|---|
| ShowMine/Shared/Recent | `Show(scope)` |
| ShowConversation | **MISSING** (also a no-op today, `:192`) |
| Up / Open | `Up` / `Open` |
| ToggleLayout | **MISSING** |
| CycleSort, ToggleSortMenu, SortBy | `AskSort`, `SortBy`. **MISSING**: the Type key and an explicit direction |
| ToggleFilters, Refilter, ClearFilters | **MISSING** |
| ToggleNewMenu / NewFolder / NewDocument | `AskCreate` / `AskNewFolder` / `AskNewDocument` → `CreateDocument` |
| NewSheet, NewSlides | **MISSING**: no kind on `CreateDocument` |
| Upload | `Upload` → `Request::Upload` |
| Cancel/Retry/DismissUpload | **MISSING** |
| OpenMenu / CloseMenu | `ToggleMenu` / `CloseSheet` |
| Rename / SaveRename / CancelRename | `AskRename` / `SubmitName` / `CloseSheet` (the section's rename is a sheet, not inline) |
| Move, MoveTo, CancelMove | `AskMove`, `PickerOpen`+`PickerConfirm`, `CloseSheet` |
| Copy | `AskCopy` |
| Transfer | **MISSING** |
| Trash / Restore / UndoTrash | `AskTrash`+`ConfirmTrash` / `Request::Restore` (no intent of its own) / `UndoTrash` |
| Share | `AskShare` |
| CopyLink | `CopyMadeLink` covers only a link just made; copying an entry's link is **MISSING** |
| ToggleSelect, SelectAll, ClearSelection, TrashSelected, MoveSelected | the same names, `AskTrashSelected`, `AskMoveSelected` |
| Retry / Search / ClearSearch / LoadMore / DismissNotice | `Refresh` / `Search` / `ClearSearch` / `More` / `DismissNotice` |
| AskForAccess | **MISSING** |
| ChooseSyncFolder, StopSync, RetrySync, ToggleSyncIssues, Resolve | stay host-side (desktop sync, `DriveIntent` in ui-views) |

**WorkspaceIntent** (`crates/ui-views/src/drive/workspace/mod.rs:52-96`; the host handles it in `hosts/desktop/src/live/drive/ui/workspace_intents.rs:206-270`)

| Desktop | Section |
|---|---|
| Back | `Back` |
| ToggleOutline, ToggleMarks, ToggleDrawer, OpenTab, ToggleMore, CloseMore, ToggleNameMenu, GoToHeading, Present/ExitPresent, PreviousPage/NextPage, OpenInDrive | stay host-side (layout and window) |
| Share | `AskShare(reader.id)` |
| Download | **MISSING** (host save dialog) |
| Rename / Move | `AskRename` / `AskMove` on `reader.id` |
| Restore(rev) | `AskRestoreRevision` + `ConfirmRestoreRevision` |
| CommentOn(para), SendComment | `SendComment`, but **MISSING** the anchor |
| OpenThread, ReplyTo, SendReply, CancelReply | **MISSING** (replies) |
| Resolve / Reopen | `SettleComment` (a toggle; the request carries `reopen`) |
| ShowOpen/ResolvedComments | **MISSING** (comment filter) |

**actions/** families (`hosts/desktop/src/live/drive/actions/`)

| Family | Section |
|---|---|
| `state.rs:155-187` list/more/search (generation) | `Read`/`More`/`Listed{extends}`. Generation becomes a host-side drop of superseded reads |
| rename/move_to/trash + `optimism.rs` | `Rename`/`Move`/`Trash` + `Kept`/`Refused(Edit)`; section optimism |
| RenameFolder, MoveFolder | `Target::Folder` in the same requests |
| Subfolders, `state_folders.rs` | `Folders` (picker only). Folder rows in the listing must come back inside `Listed` |
| CreateFolder | `CreateFolder`→`Created` |
| Owners / owner_names | **MISSING**: the host resolves names into `Entry.owner` |
| Untrash | `Restore`→`Created`/`Kept` |
| Restore(revision) | `RestoreRevision`→`RevisionRestored` |
| Copy | `Copy` |
| Transfer | **MISSING** |
| `call_share.rs` (links, invites, grants, people) | `Access`→`Access{sharing}`, Share/Invite/Revoke*/CreateLink/RevokeLink, `People` |
| Comments, Comment, Resolve/Reopen | `Comment`, `SettleComment`, `Comments`/`Commented` |
| Reply | **MISSING** |
| Thumbnail | **MISSING**: keep host-side |
| `upload.rs`, `state_uploads.rs` (tickets, progress, cancel, retry) | **MISSING** beyond a single `uploading` name |
| `abilities.rs` | partly covered: `Entry.access`/`Opened.access` (`Access` enum). Ability per verb is derived |
| `watch.rs` (polling cadence) | stays host-side; it issues `reread` through `Refresh` |
| `faults` | replaced by `failed` + `Refused` + `notice` |

## C. Gaps and the smallest addition for each

| Gap | Proposed addition |
|---|---|
| Select all over shown rows | Already correct in the section (`reduce/browse.rs:134-136` uses `shown()`). Once filters exist, `shown()` must apply them |
| List vs grid | `DriveState.layout: Layout{List, Grid}`; `Intent::SetLayout(Layout)` |
| Sort key and direction | Add `SortKey::Kind`; `Intent::SortDir(bool)` (for a column header press); keep `SortBy` toggling |
| Uploads with progress | `uploads: Vec<Upload{ticket, name, sent, total, stage}>` instead of `uploading`. `Answer::UploadProgress{ticket, sent, total}`, `Uploaded{ticket, Result}`. `Intent::CancelUpload/RetryUpload/DismissUploads`; `Request::CancelUpload(t)/RetryUpload(t)` |
| Filters / scopes | `filters: Filters{kinds: Vec<DocKind>, owners: Vec<String>}`, `filters_open`. `Intent::ToggleFilters/SetKinds/SetOwners/ClearFilters`, applied in `shown()`. Add a `DriveScope::Conversation(ctx)` variant later |
| Inline rename | Keep `DriveSheet::Name(Rename)`. A desktop view can draw that sheet inline in the row. No change |
| Move dialog | Covered (`MovePicker`) |
| New document / sheet / deck | `NameAsk::NewDocument(DocKind)`, `AskNewDocument(DocKind)`, `CreateDocument{.., kind}` |
| File drop | `Request::UploadPaths{parent, paths}` is not portable; prefer `Intent::Dropped(Vec<String>)` → `Request::UploadFiles{parent, names}`, with the host keeping the paths |
| Trash / restore | Add `Intent::Restore(RowRef)`, which maps to the existing `Request::Restore` |
| Sharing | Add `Request::Transfer{ticket, id, to}`, `Intent::Transfer(RowRef)`, `Intent::CopyLink(RowRef)` |
| Comments | `Comment.anchor: Option<String>`, `Comment.parent`. `Request::Comment{.., anchor}`, `Request::Reply{id, parent, body}`. `Intent::ReplyTo/SendReply/CancelReply/CommentOn(anchor)`, `comment_filter` |
| History / restore | Covered |
| Live collaboration | Section holds only `reader.editors: Vec<String>` and `reader.live: LiveFace{None, Text, Sheet, Deck, Html}`, filled by `Answer::Presence`. Transport and CRDT stay host-side |
| Sheets and decks | `Body::Desk(DocKind)`: the section knows "the host draws this body" so the workspace bar still frames it |
| Download | `Request::Download(id)` (host save dialog) |
| Access request | `Request::AskAccess(id)`, refused for now (N13) |

## D. Desktop host state once LiveApp implements DrivePort

**Deleted, or taken over by `DriveState`**
- In `DriveActions` (`hosts/desktop/src/live/drive/actions/state.rs:76-110`): `items, cursor*, scope, showing, folders (listing part), owners/owner_names (folded into Entry.owner), generation, optimism, open, links, made_link, invites, made_invite, grants, comments, comments_held, people, found, faults`.
  - `cursor` and the folder cache move into a host "listing session", like the phone's `DriveSurfaces` (`crates/ui-phone/src/live/drive/mod.rs:44`).
- In `BrowserUi` (`hosts/desktop/src/live/drive/ui/mod.rs:83-99`): `scope, sort, sort_open, selected, menu, new_open, editing, rename, search, notice, listing` (derived from `entries.is_none()`); later `layout, filters, filters_open`.
- In `destinations/drive.rs:137-157`: `browse, search, open.read (preview/threads/revisions), held, problem, version, page`.
- `destinations/drive_model.rs`, `drive_folder.rs`, `drive_intents.rs`, `drive_threads.rs`, `drive_preview.rs`, `drive_levels.rs`: their logic moves to a `BrowserPage`/`WorkspaceDoc` built from `DriveState`.

**Stays host-side**
- `actions/call*.rs`, which become the executor (as in the phone's `run`).
- `upload.rs` jobs, carrying file paths and progress.
- `watch.rs` cadence and `thumbnails`.
- `platform/file_drop.rs`, the file pickers (`run::choose_files`) and the save dialog.
- Desktop sync (`DriveStatus`, issues).
- `ui.tabs` (open-document tabs), `DocPanes`, drawer and popup state, `presenting`.
- The sheet/slides desks (`drive/sheet`, `drive/slides`), `edit/` (collab transport, `wire.rs`, `transport.rs`) and `live_frame/`.
- Share-card widget states (MentionState, DateTimeState, roles menus).

## E. Defects

| Defect | Where | Cause |
|---|---|---|
| New document / sheet / deck do nothing | `hosts/desktop/src/live/drive/ui/browser_intents.rs:145-153`, then `:193` → `view_intent` `_ => {}` at `:138` | Only `new_open` is closed. Nothing sends a create request (the old desktop request list has no CreateDocument either) |
| A stale fault can lock an empty scope | `hosts/desktop/src/live/drive/ui/browser_rows.rs:152-157` | `actions.faults.last()` is read regardless of verb or scope, and `faults` is never cleared on a scope or folder change. Any old Forbidden fault turns an empty listing into Denied or Failed. The section avoids this because `read_afresh` clears `failed` |
| Select all picks rows that are not shown | `hosts/desktop/src/live/drive/ui/browser_intents.rs:91-100` | Takes every `actions.items`, ignoring filters, search and trashed rows, and skips folder rows. The all-checked test at `crates/ui-views/src/drive/browser/table.rs:173` compares counts, so the state can disagree with what is shown |
| Rows shift under the pointer when selection starts | `crates/ui-views/src/drive/browser/toolbar.rs:187-198` | When `selected` is non-empty, the scopes line, compact search and filters are dropped from `browser-head`, so the list moves up on the first check |
| Sheets and decks bypass the workspace bar | `hosts/desktop/src/live/drive/ui/draw.rs:259-264` | `sheet()` returns `desks::draw` (or `live`) before building `document`/`drive_workspace_*`, so there is no bar, drawer or share. Desks open in `hosts/desktop/src/live/drive/ui/desks.rs:125-158` |
| File drop does nothing | `hosts/desktop/src/live/platform_requests.rs:172-180`, `hosts/desktop/src/platform/file_drop.rs:48,59-67,71` | `FileDrop::hovered` is never called anywhere in `hosts/desktop/src`, so `target()` is always `None` and `dropped()` returns `None` |

## F. Order of work

**Slice 1: port and state** (compiles with the views unchanged)
1. Section additions from C that the list needs: layout, `SortKey::Kind`, filters in `shown()`, uploads list, `DocKind` on create, Transfer, `Intent::Restore`, CopyLink, Dropped/UploadFiles.
   - Edit `crates/ui-sections/src/drive/{state,intent,port,model}.rs`, `reduce/{browse,edits,answers}.rs`.
   - Update the phone's exhaustive match at `crates/ui-phone/src/live/drive/mod.rs:68-127` (refuse or no-op the new requests).
2. Create `hosts/desktop/src/live/drive/port/{mod.rs, carry.rs, convert.rs}`:
   - `impl DrivePort for LiveApp`, with `drive()` returning `&mut self.drive.section`.
   - `carry` maps each `DriveRequest` to the existing `actions::DriveRequest` / `Effect`.
   - `convert` maps each `actions::DriveAnswer` to `section::DriveAnswer` (with `Refused`), applied in `actions/run.rs::answered` by calling `reduce::answer(app, ..)`.
   - Add `section: DriveState` to the Drive state in `hosts/desktop/src/live/destinations/drive.rs`.
   - Add the generation and supersede drop host-side.
   - Fix FileDrop: call `hovered` from the platform hover event → `Intent::Dropped`.
3. Nothing is deleted yet; the old state still drives the views.

**Slice 2: the list**
- Change `hosts/desktop/src/live/drive/ui/browser.rs`, `browser_rows.rs`, `browser_intents.rs`, `browser_nav.rs` and `browser_notice.rs` so that `BrowserPage` is built from `DriveState::shown()` and every `BrowserIntent` is translated to a `DriveIntent` before `dispatch`.
- Change `crates/ui-views/src/drive/browser/toolbar.rs` so the head keeps its height (show the bulk bar in place of the scopes, at equal height).
- Delete `BrowserUi` fields, the `DriveActions` listing fields, `faults`, `actions/optimism.rs`, `state_folders.rs`, `destinations/drive_folder.rs` and `drive_levels.rs`.
- Update `hosts/desktop/src/live/drive/row_keys.rs` and `part_list.rs`/`parts.rs`.

Keys that must survive:
- `drive-browser` (`crates/ui-views/src/drive/browser/page.rs:32`)
- `browser-items` (`crates/ui-views/src/drive/browser/table.rs:26`)
- `browser-items-row-<id>` (TableView)
- `<item_key>-select` and `-updated` (`crates/ui-views/src/drive/browser/items.rs:31`)
- `entry-name-<name>`
- `browser-search` and `browser-search-clear` (`crates/ui-views/src/drive/browser/scopes.rs:27,128`)
- `browser-scopes`, `browser-scope-<i>`, `browser-up`, `browser-place`
- `browser-head`, `browser-toolbar`, `browser-layout-list` / `browser-layout-grid`
- `browser-filter*`, `browser-sort*`, `browser-bulk`, `browser-uploads`, `browser-upload-<id>`
- `browser-empty`, `browser-loading`, `browser-failed`, `browser-denied`, `browser-retry`, `browser-offline`

**Slice 3: the open document**
- Section: comment anchor and replies, `Body::Desk`, the presence/editors answer.
- Change `hosts/desktop/src/live/drive/ui/workspace.rs`, `workspace_intents.rs`, `workspace_place.rs`, `draw.rs`, `centre.rs`, `share.rs` and `share_links.rs` so that `WorkspaceDoc` is built from `reader` and `sheet`.
- In `draw.rs`, wrap the desk and live bodies in `drive_workspace_centre`/`pane` so sheets and decks get the bar.
- Delete `destinations/drive_preview.rs`, `drive_threads.rs` and `drive_model.rs` (what remains), plus the share and comment fields of `DriveActions` and `actions/call_documents.rs` duplicates.
- Keep `edit/`, `sheet/`, `slides/` and `live_frame/`.
- Keys to keep: `drive-centre-document`, `drive-document-head`, `work-document-side` and the workspace/drawer keys.
