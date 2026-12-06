# Phone parity ledger

What the desktop harness does, and where the phone stands on each. Built by reading the code, not the plans: the sections' ports (`extensions/ui/crates/ui-sections`), what the phone's adapters answer `Withheld` (`extensions/ui/crates/ui-phone/src/state`, `src/live`, `src/bind`), the phone's routes (`extensions/ui/crates/ui-phone/src/destinations.tsv`) and the desktop host (`extensions/ui/hosts/desktop/src/live`).

Status is one of: **Done**; **Withheld** (the phone lists it and says why it cannot do it); **Not applicable**; **Open** (work that is still owed, and by whom).

## Features

| Area | Harness feature | Phone status |
|------|-----------------|--------------|
| Shell | Sign-in: instance address, restore, options, pairing, key trust, first sync | Done |
| Shell | Home, drawer, session search, one stack of pushed pages | Done |
| Shell | Add an instance, switch between accounts | Withheld: the phone's settings port refuses `AddInstance` and `Instances`; the mobile core holds one signed-in instance. Open on the server and the mobile core |
| Shell | Command palette, menu bar, tabs, split panes, keyboard shortcuts | Not applicable: pointer and keyboard chrome |
| Shell | In-app update flow | Not applicable: the phone updates through its store; Settings shows the version, and opening the store is the host's (`Store` is Withheld where it cannot) |
| Conversation | List, open, rename, archive, restore, delete | Done, through `ConversationPort` |
| Conversation | Send, stop, streaming reply, tool runs folded, held calls decided inline | Done |
| Conversation | Session title | Done on the client: the title the instance gives, else the first prompt once the transcript is read (`conversation::naming`), kept on the device (`state/titles.rs`) so the drawer and home head the chat the same way after a relaunch; signing out forgets them. Open on the server: `PastConversation` carries no first prompt (or derived title), so an unnamed session that was never opened on this phone is headed by its agent |
| Conversation | Agent display name | Done on the client: the identifier title-cased (`agent_display`). Open on the server: `AgentProfile` has no display name |
| Conversation | Copy a message, select part of it | Done; the copy needs the host's clipboard (`copy_text`, below) |
| Conversation | Per-session model and effort | Withheld: `Models`, `Effort`. Open on the server: the mobile surface carries neither |
| Conversation | Slash commands | Withheld: `Commands`. Open on the server |
| Conversation | Question panel, review panel | Withheld: `Questions`, `Reviews`. Open on the server |
| Conversation | Retry, edit and resend, revert | Withheld: `Retry`, `EditResend`, `Revert`. Open on the server |
| Conversation | Plans | Withheld: the mobile snapshot carries no plan data. Open on the server |
| Conversation | Artifacts, kept | Done at Compact, through `ArtifactPort`: the conversation's Drive documents are listed (`DocumentScope::Conversation`), read as HTML and decoded with `artifact-wire`; the block draws inline in the transcript and opens as a full page (`Screen::Artifact`). Sort, filter, copy (Light haptic) and form submit (a chat line) run in the section; an edit is a raw write to the document's content over the revision it was read at, a 409 puts the body back as stale; Refresh, consent and declare go through the fork's broker exports (`extensions/mobile/core/src/artifacts`, the session's address and bearer from `App::instance_access`, never over the binding). Open: Rune R14 (`UPSTREAM-REQUESTS.md`) still reorders fast typed text in composing fields: filter and plain cell fields use the non-composing hint, the text-cell and markdown editors stay composing and are exposed to it |
| Conversation | Artifacts, session (never kept) | Done as a reference: title, kind, version and the reason its content is on the computer where the chat ran. Withheld: Keep, because core's mobile snapshot carries only artifact references, no bodies (unchanged on purpose); Pin, because the pin store is the desktop's, window-local. Open on the server: bodies in the snapshot, or a per-person pin record |
| Conversation | Artifact tool action approval | Done: a sheet with no default action, Deny first and focused, the exact input shown; Allow takes a tap only and the return key never approves; an island that changed after the ask sends nothing. Its mic sits in the confirm sheet's slot |
| Conversation | Artifacts count and list in the chat header | Done: hidden at none, a count that opens the list otherwise |
| Conversation | Attachments | Withheld: `Attachments`. Open on the server and both hosts |
| Conversation | @mentions sheet | Withheld: `Mentions`. Open on the server |
| Conversation | Dictation | Done (phone only) |
| Approvals | Queue, one request, allow once, deny with a reason, widening confirm | Done, through `ApprovalsPort` |
| Inbox | Feed, one notice, mark read, mark all read | Done, through `NotificationsPort` |
| Inbox | Push permission ask and its failure | Done as drawn; delivery is not provable on a simulator (below) |
| Runs | List by scope, start a run, one run's log and outputs, steer, cancel | Done, with phone-local state (`ui-phone/src/view/runs`, `state`, `bind/queue.rs`). Open: it is not a `ui-sections` section |
| Scheduled | List, tabs, filters, search, open, create, edit, pause, resume, run now, duplicate, delete | Done, through `ScheduledPort` |
| Scheduled | A schedule that is manual-only, in a time zone other than UTC, with a model, inputs or outputs, credentials, or starting paused | Withheld: `Unscheduled`, `TimeZone`, `Model`, `Io`, `Credentials`, `StartPaused`; the instance's mobile schedule is a name, an agent, a prompt and a UTC cron |
| Scheduled | Runs of a schedule, open one run | Withheld: `Runs`. Open on the server |
| Scheduled | Move a task to this computer, credentials page | Withheld: `MoveHere`, `Credentials` |
| Governance | Decisions list, filter, one decision | Done, through `GovernancePort`; an instance that does not serve them is the neutral Withheld state |
| Governance | Permission rules editing, ask for access | Withheld: `Rules`, `Access` |
| Brain | Facts, search, status filter, one fact, dispute, retract, pin, edit, erase, add a fact, review proposals | Done, through `BrainPort` |
| Brain | Overview, Graph and Activity tabs | Open: the Compact view has Facts and Review only |
| Drive | Scopes, search, sort, folders, open, rename, move, copy, share, trash, new folder, Markdown and text reader, comments, revisions | Done, through `DrivePort` |
| Drive | New document | Withheld: `NewDocument` |
| Drive | Upload, download, copy text, page view of a document | Done on iOS through the host seams; Withheld on Android: `Upload`, `Download`, `Clipboard`, `PageView` |
| Settings | Account, agents, permission policy (read-only), appearance, notifications, updates, about, sign out | Done, through `SettingsPort` |
| Settings | Models and providers, MCP servers | Withheld: `Models`, `Servers`; neither list reaches the phone |
| Settings | Licences, copy a value | Withheld: `Licences`; `Clipboard` where the host has none |
| Remote control | Desktops, pair, sessions, one session | Done (the phone's own pages) |
| Messages | Channels, threads, direct messages | Open: no phone route; the desktop section and the server exist |
| Members, projects, publishing, work trees, terminal | Desktop workspace features | Open: no phone route in `destinations.tsv`; none is planned here |

## One create action

Every section's create action on the phone is the plus at the bar's trailing end (`ui-phone/src/view/page_action.rs`): New schedule, Add a fact, New in the Drive, Start a run. The section is told the host's bar holds it (`PageChrome::Host` on its state) and its page draws no button of its own; the plus is absent while the section takes nothing new (a Drive scope that is not the person's own, the Brain's review, a blocked run start, whose reason the page states).

## Words

The phone's own words are catalogue keys in en, es, fr and nl; `scripts/check-ui-strings.sh` fails on an English literal in `ui-phone/src` outside a catalogue. Open: `clock.rs` words relative and absolute time in English only ("5 min ago", "3 Dec"), and a `MobileError` the app has no key for is shown in core's English.

## Sections whose desktop side is not on the port

A section is shared only when both hosts drive it through its port. The phone implements all nine ports. The desktop implements five (`ApprovalsPort`, `NotificationsPort`, `GovernancePort`, `ScheduledPort`, `DrivePort`).

| Section | Desktop |
|---------|---------|
| Settings | Open: `live/settings*.rs` is the desktop's own state |
| Conversation | Open: the desktop's composer, history and stream are its own |
| Brain | Open: `live/destinations/brain*.rs` over the harness's `BrainService` |
| Scheduled runs desk | Open: the desktop draws the runs of a schedule (`ui-views/src/scheduled/runs`); the phone's port answers `Runs` Withheld, so the desk has one host |

## Android host seams

`Platform::pick_file`, `Platform::copy_text` and `Platform::shows_pages` default to `false` (`ui-phone/src/platform.rs`). `hosts/ios/src/phone.rs` implements them; `hosts/android` does not, so on Android an upload, a copy and a document's page view are Withheld.

## What a simulator cannot prove

- Push delivery: the permission ask and the registered token are drawn and tested; a notification arriving needs a device and the push service.
- The real file picker: the pick is a host seam; the simulator has no user files of the kinds the Drive takes.
- Haptics and dictation: both are recorded by the test platform and need a device to be felt and heard.
