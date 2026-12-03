# Native UI

The native apps of the template: one design system and one set of pages for
the desktop harness, the iPhone and the Android phone, drawn with Rune. This
directory is its own cargo workspace (see `Cargo.toml` for why and for the
Rune pin).

## Layers

Each layer knows only the ones above it in this list.

| Crate | What it holds |
|-------|---------------|
| `crates/ui-theme` | The tokens every brand declares: colour, type, space, motion. |
| `crates/ui-components` | The controls and surfaces, their own state (a text field, a pick) and the string catalogues. |
| `crates/ui-sections` | The sections of the app as every host shares them: state, intents, a pure reducer and one port each. |
| `crates/ui-views` | The pages. Drawing only: a view reads a section's state and adapts by size class. |
| `hosts/desktop`, `crates/ui-phone` | The adapters. Each implements the sections' ports over what it runs on: the desktop over the harness and the engine, the phone over `systemprompt-mobile`. |
| `hosts/ios`, `hosts/android` | The platform shells around the phone. |

## Sections

A section is one destination of the app (Scheduled is the reference) written
once for every host, in four parts under `crates/ui-sections/src/<section>/`:

- **State** (`state.rs`, `model.rs`): everything a page of the section reads.
  Rows are named by `RowRef`, a typed reference the host mints from its own
  identifier, never by an engine or store id.
- **Intents** (`intent.rs`): the presses and keys a view sends.
- **Reducer** (`reduce/`): `dispatch(port, intent)` and `answer(port, answer)`
  move the state and do nothing else. No clock, no network, no store, no
  drawing; every effect is a request handed to the port. A change is drawn
  at once under a ticket and put back, with its reason, when the host refuses
  it.
- **Port** (`port.rs`): the one trait a host implements. It lends the state
  and carries out a request (`ScheduledPort::{scheduled, request}`); what it
  heard back comes in as an answer. A host may answer from inside `request`.

The views draw a section from its state alone (`ui-views`,
`scheduled::scheduled_page`), Compact and Regular. A host adapts: it converts
what it holds into the section's rows, turns each request into its own calls,
and hands back answers. What a host cannot serve it answers
`Refused` with `ScheduledProblem::Withheld { capability }`, and the page states
that reason; it never hides the control or fails silently.

To add a section, copy `scheduled/`: the module in `ui-sections` with its
reducer tests under `tests/` against a recording port, the views drawing
from its state, then one adapter per host. `scripts/check-section-closure.sh`
keeps `ui-sections` free of host crates, engines and drawing types.

## Signing in: the agent and the person

The desktop signs in through the instance's device-link page. The key it gets
back is the agent credential: the engine, its tools and the projected MCP
servers act with it, and the instance treats them as an agent. When the
instance declares the desktop's `person_ui` OAuth client
(`services/identity/harness-person-ui.yaml`, matching
`hosts/desktop/src/live/person.rs`), the same approval also opens the
person's own UI session, held only by the host (`PersonDrive` in
`Services`). Accepting or rejecting a proposal, sharing, renaming, moving,
trashing and restoring, and a new folder then go through it. Without one (a
PAT sign-in, an instance that declares no such client) those acts use the
agent credential, and a refused card falls back to reviewing in the browser.
