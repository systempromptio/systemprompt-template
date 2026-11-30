# Requests to Rune upstream

Limits of Rune at the pinned revision (`extensions/ui/rune.lock-rev`) that the native bar (core `documentation/future/frontend/architecture/05-native-feel.md`) is held back by. Each is a request for a change upstream or a pin bump (`just ui-rune-bump`). None is worked around in the kit or the views: a workaround would be a second behaviour to remove later.

| # | Limit | Where in Rune | Rule | What is asked | Seen in |
|---|---|---|---|---|---|
| R1 | The text caret is drawn over the placeholder of an empty, focused field | `runtime/selection/caret.rs:274` | N6 (NF-16) | Draw the caret at the placeholder's leading edge, clear of its first glyph, or hide the placeholder while the field has focus | Every text field: the composer, sign-in address, search |
| R2 | The built-in hover tooltip (`El::help`) scales in from 0.96 and its durations are fixed inside Rune | the kit tooltip's enter transition | N1, section 4 (overlays: opacity only, no scale) | Let the tooltip's enter and exit take the caller's transition, or make it opacity only | Every icon button tooltip |
| R3 | An anchored popup (popover, menu, select) mounts at once and fades out on Rune's own 250 ms curve | rune-kit `Popover::build` | Section 4 (100 ms in, 80 ms out) | A motion parameter on the anchored surfaces. Today the kit re-wraps what rune-kit pushes into the overlay layer (`popover::fade_from`), which is the one place this is patched over, and goes when the parameter exists | Popover, menu, select |
| R4 | The element tree does not expose a matched id, an enter delay, a popup's anchor or the requested font family | the tree dump | Proof of N1, N6, N8 | Those four fields in the tree. Until then the tour reads flights and staggers from successive frames, anchoring from the opener's `expanded` flag, and the font from the family that drew | `ui-tour/src/native` |
| R5 | No finger velocity on release, no drag-driven flight, no predictive back | gesture layer | Section 7 (the phone uses the platform's navigation motion) | Already blocker B7 in the master plan | The Compact details page, the phone shell |

R1 and R2 are visible to a person using the app; R3 to R5 are not, today.
