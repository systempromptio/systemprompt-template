# Batch 4d case rows: composer and client views

The 197 `port` rows of batch 4's composer lane (catalogue areas Terminal UI and Native client (Rust), batch 4; 11 of them need a display), each replaced by one row per reference case, following core `documentation/future/harness/testing/04-test-migration.md` sections 2 and 5. Written by lane S2-C3d; the integrator publishes the counts.

- `id` is the parent row's id with a `.cN` suffix, N the case's ordinal among the declarations of the source file. `source` is the reference path at the pinned tag and that ordinal; reference case titles are not reproduced (rule D23). For a split parent row the file's cases were shared out among sibling rows by word overlap with each row's scope and behaviour, so a case may sit under a neighbouring sibling.
- `behaviour` is written for rows a test carries; for the rest the parent row's catalogue behaviour stands.
- `target` names the Rust test in this crate (`migrated-desktop-composer::<module>::<test>`) or another crate's test.
- `state`: `passing` (the test runs and passes); `ledger` (the harness behaves differently: the test asserting the reference behaviour carries `#[ignore = "parity ledger: …"]`, or, where no test can express it, `note` states the difference and where it lives; a target on a ledger row asserts the part that holds); `tour` (needs a display: recorded as a state on `extensions/harness/tests/tour/states.txt`, `note` names it); `manual` (the shell has the behaviour but its logic sits inside gpui views and entities with no public seam a test can drive without a window; checked on a manual walk until a seam exists).
- The two rows that need the scripted instance (TUI-e02bbf0f, TUI-3dc2733d) are `manual`: `harness run` takes prompts only, with no compact or fork command, and the pending state they assert is window view state.

Totals: port, manual 906, not-applicable 102, port, ledger 31, port, passing 14, port, tour 32; 1085 case rows from 197 rows.

| id | source | behaviour | kind | class | reason | target | needs | batch | note | state |
|---|---|---|---|---|---|---|---|---|---|---|
| TUI-ff6d8e06.3.c2 | `packages/tui/test/app-lifecycle.test.tsx` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ff6d8e06.3.c6 | `packages/tui/test/app-lifecycle.test.tsx` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ff6d8e06.3.c8 | `packages/tui/test/app-lifecycle.test.tsx` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ff6d8e06.3.c9 | `packages/tui/test/app-lifecycle.test.tsx` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ff6d8e06.3.c11 | `packages/tui/test/app-lifecycle.test.tsx` — case 11 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ff6d8e06.3.c12 | `packages/tui/test/app-lifecycle.test.tsx` — case 12 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ff6d8e06.3.c13 | `packages/tui/test/app-lifecycle.test.tsx` — case 13 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ff6d8e06.3.c14 | `packages/tui/test/app-lifecycle.test.tsx` — case 14 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ff6d8e06.3.c15 | `packages/tui/test/app-lifecycle.test.tsx` — case 15 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ff6d8e06.3.c16 | `packages/tui/test/app-lifecycle.test.tsx` — case 16 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ff6d8e06.3.c17 | `packages/tui/test/app-lifecycle.test.tsx` — case 17 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ff6d8e06.3.c19 | `packages/tui/test/app-lifecycle.test.tsx` — case 19 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ff6d8e06.3.c20 | `packages/tui/test/app-lifecycle.test.tsx` — case 20 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-c2ddf33d.1.c1 | `packages/tui/test/cli/cmd/tui/model-options.test.ts` — case 1 | — | unit | not-applicable | no-feature: favourite models |  | - | - |  |  |
| TUI-c2ddf33d.1.c3 | `packages/tui/test/cli/cmd/tui/model-options.test.ts` — case 3 | — | unit | not-applicable | no-feature: favourite models |  | - | - |  |  |
| TUI-c2ddf33d.1.c6 | `packages/tui/test/cli/cmd/tui/model-options.test.ts` — case 6 | — | unit | not-applicable | no-feature: favourite models |  | - | - |  |  |
| TUI-0ab24d0b.c1 | `packages/tui/test/cli/cmd/tui/notifications.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-0ab24d0b.c2 | `packages/tui/test/cli/cmd/tui/notifications.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-0ab24d0b.c3 | `packages/tui/test/cli/cmd/tui/notifications.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-0ab24d0b.c4 | `packages/tui/test/cli/cmd/tui/notifications.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-0ab24d0b.c5 | `packages/tui/test/cli/cmd/tui/notifications.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-0ab24d0b.c6 | `packages/tui/test/cli/cmd/tui/notifications.test.ts` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-0ab24d0b.c7 | `packages/tui/test/cli/cmd/tui/notifications.test.ts` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-0ab24d0b.c8 | `packages/tui/test/cli/cmd/tui/notifications.test.ts` — case 8 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-b2eda048.c1 | `packages/tui/test/cli/tui/collapse-tool-output.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-2414ed29.c1 | `packages/tui/test/cli/tui/command-palette.test.tsx` — case 1 | — | integration | not-applicable | no-feature: settings search |  | - | - |  |  |
| TUI-a0906626.2.c7 | `packages/tui/test/cli/tui/data.test.tsx` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c8 | `packages/tui/test/cli/tui/data.test.tsx` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c9 | `packages/tui/test/cli/tui/data.test.tsx` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c12 | `packages/tui/test/cli/tui/data.test.tsx` — case 12 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c13 | `packages/tui/test/cli/tui/data.test.tsx` — case 13 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c14 | `packages/tui/test/cli/tui/data.test.tsx` — case 14 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c16 | `packages/tui/test/cli/tui/data.test.tsx` — case 16 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c18 | `packages/tui/test/cli/tui/data.test.tsx` — case 18 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c20 | `packages/tui/test/cli/tui/data.test.tsx` — case 20 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c26 | `packages/tui/test/cli/tui/data.test.tsx` — case 26 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c29 | `packages/tui/test/cli/tui/data.test.tsx` — case 29 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c36 | `packages/tui/test/cli/tui/data.test.tsx` — case 36 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c37 | `packages/tui/test/cli/tui/data.test.tsx` — case 37 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c38 | `packages/tui/test/cli/tui/data.test.tsx` — case 38 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c39 | `packages/tui/test/cli/tui/data.test.tsx` — case 39 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c40 | `packages/tui/test/cli/tui/data.test.tsx` — case 40 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c41 | `packages/tui/test/cli/tui/data.test.tsx` — case 41 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c42 | `packages/tui/test/cli/tui/data.test.tsx` — case 42 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c44 | `packages/tui/test/cli/tui/data.test.tsx` — case 44 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c45 | `packages/tui/test/cli/tui/data.test.tsx` — case 45 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c46 | `packages/tui/test/cli/tui/data.test.tsx` — case 46 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a0906626.2.c47 | `packages/tui/test/cli/tui/data.test.tsx` — case 47 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-0a9d85f9.1.c1 | `packages/tui/test/cli/tui/dialog-open.test.tsx` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-0a9d85f9.1.c2 | `packages/tui/test/cli/tui/dialog-open.test.tsx` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-0a9d85f9.1.c3 | `packages/tui/test/cli/tui/dialog-open.test.tsx` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-0a9d85f9.1.c4 | `packages/tui/test/cli/tui/dialog-open.test.tsx` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-0a9d85f9.1.c5 | `packages/tui/test/cli/tui/dialog-open.test.tsx` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-0a9d85f9.1.c8 | `packages/tui/test/cli/tui/dialog-open.test.tsx` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-0a9d85f9.1.c10 | `packages/tui/test/cli/tui/dialog-open.test.tsx` — case 10 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-0a9d85f9.1.c11 | `packages/tui/test/cli/tui/dialog-open.test.tsx` — case 11 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-0a9d85f9.1.c12 | `packages/tui/test/cli/tui/dialog-open.test.tsx` — case 12 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-0a9d85f9.1.c13 | `packages/tui/test/cli/tui/dialog-open.test.tsx` — case 13 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-0a9d85f9.1.c14 | `packages/tui/test/cli/tui/dialog-open.test.tsx` — case 14 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-0a9d85f9.1.c15 | `packages/tui/test/cli/tui/dialog-open.test.tsx` — case 15 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-0a9d85f9.1.c16 | `packages/tui/test/cli/tui/dialog-open.test.tsx` — case 16 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-0a9d85f9.1.c17 | `packages/tui/test/cli/tui/dialog-open.test.tsx` — case 17 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-0a9d85f9.1.c20 | `packages/tui/test/cli/tui/dialog-open.test.tsx` — case 20 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c1 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c7 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c8 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 8 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c9 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 9 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c10 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 10 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c11 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 11 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c12 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 12 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c13 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 13 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c14 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 14 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c15 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 15 | — | unit | port |  | migrated-desktop-composer::selection_tests::removing_the_highlighted_last_option_highlights_the_new_last | unit | 4 | ignored test: moves to the first option instead | ledger |
| TUI-76964219.1.c16 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 16 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c17 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 17 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c18 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 18 | — | unit | port |  | migrated-desktop-composer::selection_tests::a_highlight_still_in_range_is_kept_and_one_out_of_range_moves_to_the_first | unit | 4 | the highlight is kept by position, not by option (pickers/search.rs initial) | ledger |
| TUI-76964219.1.c19 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 19 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c20 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 20 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c22 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 22 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c23 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 23 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-76964219.1.c25 | `packages/tui/test/cli/tui/dialog-select.test.tsx` — case 25 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-53c72078.c1 | `packages/tui/test/cli/tui/dialog-session-list.test.tsx` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c2 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c4 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c5 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c6 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c7 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c8 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c9 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c10 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 10 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c11 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 11 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c12 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 12 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c13 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 13 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c14 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 14 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c15 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 15 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c16 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 16 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c17 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 17 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c18 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 18 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c19 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 19 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c20 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 20 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c21 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 21 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c22 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 22 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c23 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 23 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c24 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 24 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c25 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 25 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c27 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 27 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c28 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 28 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c29 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 29 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c30 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 30 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c31 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 31 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c32 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 32 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c33 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 33 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c34 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 34 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c36 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 36 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c37 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 37 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c40 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 40 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c41 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 41 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c43 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 43 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c48 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 48 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c49 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 49 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c50 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 50 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c52 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 52 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c55 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 55 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c56 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 56 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c57 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 57 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c58 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 58 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c59 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 59 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c61 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 61 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c62 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 62 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c63 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 63 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c64 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 64 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c66 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 66 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c68 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 68 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a436b96c.1.c70 | `packages/tui/test/cli/tui/diff-viewer.test.tsx` — case 70 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c2 | `packages/tui/test/cli/tui/form.test.tsx` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c3 | `packages/tui/test/cli/tui/form.test.tsx` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c4 | `packages/tui/test/cli/tui/form.test.tsx` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c5 | `packages/tui/test/cli/tui/form.test.tsx` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c6 | `packages/tui/test/cli/tui/form.test.tsx` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c7 | `packages/tui/test/cli/tui/form.test.tsx` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c8 | `packages/tui/test/cli/tui/form.test.tsx` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c10 | `packages/tui/test/cli/tui/form.test.tsx` — case 10 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c11 | `packages/tui/test/cli/tui/form.test.tsx` — case 11 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c12 | `packages/tui/test/cli/tui/form.test.tsx` — case 12 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c13 | `packages/tui/test/cli/tui/form.test.tsx` — case 13 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c14 | `packages/tui/test/cli/tui/form.test.tsx` — case 14 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c15 | `packages/tui/test/cli/tui/form.test.tsx` — case 15 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c16 | `packages/tui/test/cli/tui/form.test.tsx` — case 16 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c17 | `packages/tui/test/cli/tui/form.test.tsx` — case 17 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c19 | `packages/tui/test/cli/tui/form.test.tsx` — case 19 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c20 | `packages/tui/test/cli/tui/form.test.tsx` — case 20 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c21 | `packages/tui/test/cli/tui/form.test.tsx` — case 21 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-ec521d80.1.c25 | `packages/tui/test/cli/tui/form.test.tsx` — case 25 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-b4210036.c1 | `packages/tui/test/cli/tui/group-boundary.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-b4210036.c2 | `packages/tui/test/cli/tui/group-boundary.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-b4210036.c3 | `packages/tui/test/cli/tui/group-boundary.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-b4210036.c4 | `packages/tui/test/cli/tui/group-boundary.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-b4210036.c5 | `packages/tui/test/cli/tui/group-boundary.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-ab4d3e38.c1 | `packages/tui/test/cli/tui/grouping-tree.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-ab4d3e38.c2 | `packages/tui/test/cli/tui/grouping-tree.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-ab4d3e38.c3 | `packages/tui/test/cli/tui/grouping-tree.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-ab4d3e38.c4 | `packages/tui/test/cli/tui/grouping-tree.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-ab4d3e38.c5 | `packages/tui/test/cli/tui/grouping-tree.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-ab4d3e38.c6 | `packages/tui/test/cli/tui/grouping-tree.test.ts` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d081d5cc.1.c1 | `packages/tui/test/cli/tui/inline-tool-wrap-snapshot.test.tsx` — case 1 | An unknown tool takes the generic kind. | snapshot | port |  | migrated-desktop-composer::tool_text_tests::an_unknown_tool_takes_the_generic_kind | unit | 4 |  | passing |
| TUI-d081d5cc.1.c2 | `packages/tui/test/cli/tui/inline-tool-wrap-snapshot.test.tsx` — case 2 | — | snapshot | port |  |  | unit | 4 |  | manual |
| TUI-d081d5cc.1.c3 | `packages/tui/test/cli/tui/inline-tool-wrap-snapshot.test.tsx` — case 3 | — | snapshot | port |  |  | unit | 4 |  | manual |
| TUI-d081d5cc.1.c5 | `packages/tui/test/cli/tui/inline-tool-wrap-snapshot.test.tsx` — case 5 | — | snapshot | port |  |  | unit | 4 |  | manual |
| TUI-d081d5cc.1.c6 | `packages/tui/test/cli/tui/inline-tool-wrap-snapshot.test.tsx` — case 6 | — | snapshot | port |  |  | unit | 4 |  | manual |
| TUI-d081d5cc.1.c7 | `packages/tui/test/cli/tui/inline-tool-wrap-snapshot.test.tsx` — case 7 | A shell row shows a multi-line command on one line. | snapshot | port |  | migrated-desktop-composer::tool_text_tests::a_shell_row_summarises_a_multi_line_command_on_one_line | unit | 4 |  | passing |
| TUI-d081d5cc.1.c8 | `packages/tui/test/cli/tui/inline-tool-wrap-snapshot.test.tsx` — case 8 | — | snapshot | port |  |  | unit | 4 |  | manual |
| TUI-d081d5cc.1.c9 | `packages/tui/test/cli/tui/inline-tool-wrap-snapshot.test.tsx` — case 9 | — | snapshot | port |  |  | unit | 4 |  | manual |
| TUI-d081d5cc.1.c10 | `packages/tui/test/cli/tui/inline-tool-wrap-snapshot.test.tsx` — case 10 | — | snapshot | port |  |  | unit | 4 |  | manual |
| TUI-b89cb71a.c1 | `packages/tui/test/cli/tui/message-navigation.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-b89cb71a.c2 | `packages/tui/test/cli/tui/message-navigation.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-b89cb71a.c3 | `packages/tui/test/cli/tui/message-navigation.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-b89cb71a.c4 | `packages/tui/test/cli/tui/message-navigation.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-b89cb71a.c5 | `packages/tui/test/cli/tui/message-navigation.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-b89cb71a.c6 | `packages/tui/test/cli/tui/message-navigation.test.ts` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-b89cb71a.c7 | `packages/tui/test/cli/tui/message-navigation.test.ts` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-b89cb71a.c8 | `packages/tui/test/cli/tui/message-navigation.test.ts` — case 8 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-aeb33379.c1 | `packages/tui/test/cli/tui/permission.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-1f1eddac.c1 | `packages/tui/test/cli/tui/session-grouping.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-5213d545.c1 | `packages/tui/test/cli/tui/session-history.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-5213d545.c2 | `packages/tui/test/cli/tui/session-history.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-5213d545.c3 | `packages/tui/test/cli/tui/session-history.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-5213d545.c4 | `packages/tui/test/cli/tui/session-history.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-5213d545.c5 | `packages/tui/test/cli/tui/session-history.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c1 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c2 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c3 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c4 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c5 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c6 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c7 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c8 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 8 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c9 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 9 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c10 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 10 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c11 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 11 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c12 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 12 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c13 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 13 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c14 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 14 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c15 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 15 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c16 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 16 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c17 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 17 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c18 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 18 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c19 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 19 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c20 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 20 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c21 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 21 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dc2fef94.c22 | `packages/tui/test/cli/tui/session-rows.test.ts` — case 22 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c1 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c2 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c3 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c4 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c5 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c6 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c7 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c8 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 8 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c9 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 9 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c10 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 10 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c11 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 11 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c12 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 12 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c13 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 13 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c14 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 14 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c15 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 15 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c16 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 16 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c9989da0.c17 | `packages/tui/test/cli/tui/session-verbosity.test.ts` — case 17 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-780d5413.1.c1 | `packages/tui/test/cli/tui/theme-mode.test.tsx` — case 1 | — | unit | port |  |  | unit | 4 | no theme choice beyond the scheme; no themes page yet (tour 13c) | ledger |
| TUI-780d5413.1.c2 | `packages/tui/test/cli/tui/theme-mode.test.tsx` — case 2 | — | unit | port |  |  | unit | 4 | no theme choice beyond the scheme; no themes page yet (tour 13c) | ledger |
| TUI-9af1d83a.c1 | `packages/tui/test/cli/tui/thinking.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-9af1d83a.c2 | `packages/tui/test/cli/tui/thinking.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-9af1d83a.c3 | `packages/tui/test/cli/tui/thinking.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-9af1d83a.c4 | `packages/tui/test/cli/tui/thinking.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-9af1d83a.c5 | `packages/tui/test/cli/tui/thinking.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-e02bbf0f.c1 | `packages/tui/test/compact-admission.test.tsx` — case 1 | — | e2e | port |  |  | scripted-instance | 4 | scripted instance not used: `harness run` has no compact command and the pending state is window view state (composer view, AppState); no seam reaches it headless | manual |
| TUI-e02bbf0f.c2 | `packages/tui/test/compact-admission.test.tsx` — case 2 | — | e2e | port |  |  | scripted-instance | 4 | scripted instance not used: `harness run` has no compact command and the pending state is window view state (composer view, AppState); no seam reaches it headless | manual |
| TUI-43dfdaa4.c1 | `packages/tui/test/completion-notices.test.tsx` — case 1 | — | e2e | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| TUI-43dfdaa4.c2 | `packages/tui/test/completion-notices.test.tsx` — case 2 | — | e2e | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| TUI-ea64db75.1.c1 | `packages/tui/test/component/dialog-shell-output.test.tsx` — case 1 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| TUI-ea64db75.1.c2 | `packages/tui/test/component/dialog-shell-output.test.tsx` — case 2 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| TUI-ea64db75.1.c3 | `packages/tui/test/component/dialog-shell-output.test.tsx` — case 3 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| TUI-ea64db75.1.c4 | `packages/tui/test/component/dialog-shell-output.test.tsx` — case 4 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| TUI-ea64db75.1.c6 | `packages/tui/test/component/dialog-shell-output.test.tsx` — case 6 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| TUI-7e627878.c1 | `packages/tui/test/context/local-selection.test.tsx` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-7e627878.c2 | `packages/tui/test/context/local-selection.test.tsx` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-7e627878.c3 | `packages/tui/test/context/local-selection.test.tsx` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-7e627878.c4 | `packages/tui/test/context/local-selection.test.tsx` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-7e627878.c5 | `packages/tui/test/context/local-selection.test.tsx` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-7e627878.c6 | `packages/tui/test/context/local-selection.test.tsx` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-7e627878.c7 | `packages/tui/test/context/local-selection.test.tsx` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-7e627878.c8 | `packages/tui/test/context/local-selection.test.tsx` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-7e627878.c9 | `packages/tui/test/context/local-selection.test.tsx` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-2c7c0a63.c1 | `packages/tui/test/context/local.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3256d833.c1 | `packages/tui/test/context/session-retention.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3256d833.c2 | `packages/tui/test/context/session-retention.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3256d833.c3 | `packages/tui/test/context/session-retention.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3256d833.c4 | `packages/tui/test/context/session-retention.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3256d833.c5 | `packages/tui/test/context/session-retention.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3256d833.c6 | `packages/tui/test/context/session-retention.test.ts` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3256d833.c7 | `packages/tui/test/context/session-retention.test.ts` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-1485853f.2.c9 | `packages/tui/test/context/session-tabs.test.tsx` — case 9 | — | integration | not-applicable | no-feature: session tabs and their unread marks |  | - | - |  |  |
| TUI-1485853f.2.c10 | `packages/tui/test/context/session-tabs.test.tsx` — case 10 | — | integration | not-applicable | no-feature: session tabs and their unread marks |  | - | - |  |  |
| TUI-1485853f.2.c11 | `packages/tui/test/context/session-tabs.test.tsx` — case 11 | — | integration | not-applicable | no-feature: session tabs and their unread marks |  | - | - |  |  |
| TUI-1485853f.2.c14 | `packages/tui/test/context/session-tabs.test.tsx` — case 14 | — | integration | not-applicable | no-feature: session tabs and their unread marks |  | - | - |  |  |
| TUI-1485853f.2.c15 | `packages/tui/test/context/session-tabs.test.tsx` — case 15 | — | integration | not-applicable | no-feature: session tabs and their unread marks |  | - | - |  |  |
| TUI-1485853f.2.c16 | `packages/tui/test/context/session-tabs.test.tsx` — case 16 | — | integration | not-applicable | no-feature: session tabs and their unread marks |  | - | - |  |  |
| TUI-1485853f.2.c17 | `packages/tui/test/context/session-tabs.test.tsx` — case 17 | — | integration | not-applicable | no-feature: session tabs and their unread marks |  | - | - |  |  |
| TUI-1485853f.2.c18 | `packages/tui/test/context/session-tabs.test.tsx` — case 18 | — | integration | not-applicable | no-feature: session tabs and their unread marks |  | - | - |  |  |
| TUI-af000519.c1 | `packages/tui/test/context/storage.test.ts` — case 1 | — | integration | not-applicable | no-feature: live reload of a settings file edited outside the app |  | - | - |  |  |
| TUI-12966ae6.c1 | `packages/tui/test/copy-session-id.test.tsx` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c1 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c2 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c3 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c4 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c5 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c6 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c7 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c8 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 8 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c9 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 9 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c10 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 10 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c11 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 11 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c12 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 12 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c13 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 13 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c14 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 14 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c15 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 15 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-40b621d8.c16 | `packages/tui/test/feature-plugins/diff-viewer-file-tree-utils.test.ts` — case 16 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-6b383f46.c1 | `packages/tui/test/feature-plugins/sidebar-context.test.tsx` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-6b383f46.c2 | `packages/tui/test/feature-plugins/sidebar-context.test.tsx` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3461391b.1.c2 | `packages/tui/test/keymap.test.tsx` — case 2 | — | unit | not-applicable | terminal-ui: terminal signals, argv and key glyphs, terminal escape sequences |  | - | - |  |  |
| TUI-3461391b.1.c3 | `packages/tui/test/keymap.test.tsx` — case 3 | — | unit | not-applicable | terminal-ui: terminal signals, argv and key glyphs, terminal escape sequences |  | - | - |  |  |
| TUI-824614e2.c1 | `packages/tui/test/markdown-streaming.test.tsx` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-eed34502.1.c1 | `packages/tui/test/mini/entry.body.test.ts` — case 1 | A failed shell call reads as an error, with its exit code. | unit | port |  | migrated-desktop-composer::tool_text_tests::a_failed_shell_call_reads_as_an_error_with_its_exit_code | unit | 4 |  | passing |
| TUI-eed34502.1.c2 | `packages/tui/test/mini/entry.body.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-eed34502.1.c3 | `packages/tui/test/mini/entry.body.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-eed34502.1.c4 | `packages/tui/test/mini/entry.body.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-eed34502.1.c5 | `packages/tui/test/mini/entry.body.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-eed34502.1.c6 | `packages/tui/test/mini/entry.body.test.ts` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-eed34502.1.c7 | `packages/tui/test/mini/entry.body.test.ts` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-eed34502.1.c8 | `packages/tui/test/mini/entry.body.test.ts` — case 8 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-eed34502.1.c9 | `packages/tui/test/mini/entry.body.test.ts` — case 9 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-eed34502.1.c10 | `packages/tui/test/mini/entry.body.test.ts` — case 10 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-eed34502.1.c11 | `packages/tui/test/mini/entry.body.test.ts` — case 11 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-eed34502.1.c12 | `packages/tui/test/mini/entry.body.test.ts` — case 12 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-eed34502.1.c13 | `packages/tui/test/mini/entry.body.test.ts` — case 13 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-eed34502.1.c14 | `packages/tui/test/mini/entry.body.test.ts` — case 14 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-eed34502.1.c15 | `packages/tui/test/mini/entry.body.test.ts` — case 15 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-eed34502.1.c16 | `packages/tui/test/mini/entry.body.test.ts` — case 16 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-6b7b85ee.c1 | `packages/tui/test/mini/footer.menu.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-6b7b85ee.c2 | `packages/tui/test/mini/footer.menu.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c1 | `packages/tui/test/mini/footer.view.test.tsx` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c2 | `packages/tui/test/mini/footer.view.test.tsx` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c3 | `packages/tui/test/mini/footer.view.test.tsx` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c4 | `packages/tui/test/mini/footer.view.test.tsx` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c5 | `packages/tui/test/mini/footer.view.test.tsx` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c6 | `packages/tui/test/mini/footer.view.test.tsx` — case 6 | A file attachment is labelled by its file name. | unit | port |  | migrated-desktop-composer::attachments_tests::a_file_attachment_is_labelled_by_its_file_name | unit | 4 | removal is composer view logic | passing |
| TUI-413bb138.1.c7 | `packages/tui/test/mini/footer.view.test.tsx` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c8 | `packages/tui/test/mini/footer.view.test.tsx` — case 8 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c9 | `packages/tui/test/mini/footer.view.test.tsx` — case 9 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c12 | `packages/tui/test/mini/footer.view.test.tsx` — case 12 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c13 | `packages/tui/test/mini/footer.view.test.tsx` — case 13 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c14 | `packages/tui/test/mini/footer.view.test.tsx` — case 14 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c15 | `packages/tui/test/mini/footer.view.test.tsx` — case 15 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c16 | `packages/tui/test/mini/footer.view.test.tsx` — case 16 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c17 | `packages/tui/test/mini/footer.view.test.tsx` — case 17 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c18 | `packages/tui/test/mini/footer.view.test.tsx` — case 18 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c19 | `packages/tui/test/mini/footer.view.test.tsx` — case 19 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c20 | `packages/tui/test/mini/footer.view.test.tsx` — case 20 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c21 | `packages/tui/test/mini/footer.view.test.tsx` — case 21 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c22 | `packages/tui/test/mini/footer.view.test.tsx` — case 22 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c23 | `packages/tui/test/mini/footer.view.test.tsx` — case 23 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c24 | `packages/tui/test/mini/footer.view.test.tsx` — case 24 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c25 | `packages/tui/test/mini/footer.view.test.tsx` — case 25 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c26 | `packages/tui/test/mini/footer.view.test.tsx` — case 26 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c27 | `packages/tui/test/mini/footer.view.test.tsx` — case 27 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c28 | `packages/tui/test/mini/footer.view.test.tsx` — case 28 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c29 | `packages/tui/test/mini/footer.view.test.tsx` — case 29 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c30 | `packages/tui/test/mini/footer.view.test.tsx` — case 30 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c31 | `packages/tui/test/mini/footer.view.test.tsx` — case 31 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c35 | `packages/tui/test/mini/footer.view.test.tsx` — case 35 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c36 | `packages/tui/test/mini/footer.view.test.tsx` — case 36 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c37 | `packages/tui/test/mini/footer.view.test.tsx` — case 37 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c38 | `packages/tui/test/mini/footer.view.test.tsx` — case 38 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c39 | `packages/tui/test/mini/footer.view.test.tsx` — case 39 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c40 | `packages/tui/test/mini/footer.view.test.tsx` — case 40 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c43 | `packages/tui/test/mini/footer.view.test.tsx` — case 43 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c44 | `packages/tui/test/mini/footer.view.test.tsx` — case 44 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c49 | `packages/tui/test/mini/footer.view.test.tsx` — case 49 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c51 | `packages/tui/test/mini/footer.view.test.tsx` — case 51 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c52 | `packages/tui/test/mini/footer.view.test.tsx` — case 52 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c60 | `packages/tui/test/mini/footer.view.test.tsx` — case 60 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c61 | `packages/tui/test/mini/footer.view.test.tsx` — case 61 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c62 | `packages/tui/test/mini/footer.view.test.tsx` — case 62 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c63 | `packages/tui/test/mini/footer.view.test.tsx` — case 63 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-413bb138.1.c64 | `packages/tui/test/mini/footer.view.test.tsx` — case 64 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-7d68b233.c1 | `packages/tui/test/mini/form.shared.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-7d68b233.c2 | `packages/tui/test/mini/form.shared.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-ccdaf184.c1 | `packages/tui/test/mini/permission.shared.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-ccdaf184.c2 | `packages/tui/test/mini/permission.shared.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-ccdaf184.c3 | `packages/tui/test/mini/permission.shared.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-ccdaf184.c4 | `packages/tui/test/mini/permission.shared.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-ccdaf184.c5 | `packages/tui/test/mini/permission.shared.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-ccdaf184.c6 | `packages/tui/test/mini/permission.shared.test.ts` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-ccdaf184.c7 | `packages/tui/test/mini/permission.shared.test.ts` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c34af5e7.c1 | `packages/tui/test/mini/prompt.shared.test.ts` — case 1 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-c34af5e7.c2 | `packages/tui/test/mini/prompt.shared.test.ts` — case 2 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-c34af5e7.c3 | `packages/tui/test/mini/prompt.shared.test.ts` — case 3 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-c34af5e7.c4 | `packages/tui/test/mini/prompt.shared.test.ts` — case 4 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-c34af5e7.c5 | `packages/tui/test/mini/prompt.shared.test.ts` — case 5 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-c34af5e7.c6 | `packages/tui/test/mini/prompt.shared.test.ts` — case 6 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-c34af5e7.c7 | `packages/tui/test/mini/prompt.shared.test.ts` — case 7 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-03ce33e3.c1 | `packages/tui/test/mini/session.shared.test.ts` — case 1 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-03ce33e3.c2 | `packages/tui/test/mini/session.shared.test.ts` — case 2 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-03ce33e3.c3 | `packages/tui/test/mini/session.shared.test.ts` — case 3 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-03ce33e3.c4 | `packages/tui/test/mini/session.shared.test.ts` — case 4 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-03ce33e3.c5 | `packages/tui/test/mini/session.shared.test.ts` — case 5 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-03ce33e3.c6 | `packages/tui/test/mini/session.shared.test.ts` — case 6 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-84e5222a.1.c3 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c4 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c5 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c7 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c8 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 8 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c9 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 9 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c12 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 12 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c13 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 13 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c14 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 14 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c15 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 15 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c16 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 16 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c20 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 20 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c27 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 27 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c28 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 28 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c33 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 33 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c34 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 34 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c35 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 35 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c36 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 36 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c37 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 37 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c38 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 38 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c39 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 39 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c40 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 40 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c41 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 41 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c45 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 45 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c48 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 48 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c52 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 52 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c57 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 57 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.1.c60 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 60 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c2 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c6 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c11 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 11 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c21 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 21 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c23 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 23 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c32 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 32 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c42 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 42 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c43 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 43 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c46 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 46 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c53 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 53 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c54 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 54 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c55 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 55 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c56 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 56 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c58 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 58 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c61 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 61 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c62 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 62 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c63 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 63 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.2.c64 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 64 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-84e5222a.3.c17 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 17 | — | unit | port |  |  | unit | 4 | mentions are written as plain @path text and sent as path attachments the composer collects, not as structured parts with ranges (composer/popup.rs insert_mention) | ledger |
| TUI-84e5222a.3.c18 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 18 | — | unit | port |  |  | unit | 4 | mentions are written as plain @path text and sent as path attachments the composer collects, not as structured parts with ranges (composer/popup.rs insert_mention) | ledger |
| TUI-84e5222a.3.c19 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 19 | — | unit | port |  |  | unit | 4 | mentions are written as plain @path text and sent as path attachments the composer collects, not as structured parts with ranges (composer/popup.rs insert_mention) | ledger |
| TUI-84e5222a.3.c50 | `packages/tui/test/mini/stream-v2.transport.test.ts` — case 50 | — | unit | port |  |  | unit | 4 | mentions are written as plain @path text and sent as path attachments the composer collects, not as structured parts with ranges (composer/popup.rs insert_mention) | ledger |
| TUI-2e0238aa.c1 | `packages/tui/test/mini/tool.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-2e0238aa.c2 | `packages/tui/test/mini/tool.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-2e0238aa.c3 | `packages/tui/test/mini/tool.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-2e0238aa.c4 | `packages/tui/test/mini/tool.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-2e0238aa.c5 | `packages/tui/test/mini/tool.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d3552c18.c1 | `packages/tui/test/mini/variant.shared.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d3552c18.c2 | `packages/tui/test/mini/variant.shared.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d3552c18.c3 | `packages/tui/test/mini/variant.shared.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d3552c18.c4 | `packages/tui/test/mini/variant.shared.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-6ad4bf6f.1.c1 | `packages/tui/test/model-preference.test.ts` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-6ad4bf6f.1.c2 | `packages/tui/test/model-preference.test.ts` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-e983cc0f.c1 | `packages/tui/test/new-session-location.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-e983cc0f.c2 | `packages/tui/test/new-session-location.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-e983cc0f.c3 | `packages/tui/test/new-session-location.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-e983cc0f.c4 | `packages/tui/test/new-session-location.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8cadcd5a.1.c1 | `packages/tui/test/plugin-select.test.tsx` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8cadcd5a.1.c2 | `packages/tui/test/plugin-select.test.tsx` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8cadcd5a.1.c3 | `packages/tui/test/plugin-select.test.tsx` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8cadcd5a.1.c4 | `packages/tui/test/plugin-select.test.tsx` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8cadcd5a.1.c5 | `packages/tui/test/plugin-select.test.tsx` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8cadcd5a.1.c6 | `packages/tui/test/plugin-select.test.tsx` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8cadcd5a.1.c7 | `packages/tui/test/plugin-select.test.tsx` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8cadcd5a.1.c8 | `packages/tui/test/plugin-select.test.tsx` — case 8 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8cadcd5a.1.c9 | `packages/tui/test/plugin-select.test.tsx` — case 9 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8cadcd5a.1.c11 | `packages/tui/test/plugin-select.test.tsx` — case 11 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-fbec8b29.c1 | `packages/tui/test/plugin-toast.test.tsx` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8f0038aa.c1 | `packages/tui/test/prompt-offset.test.tsx` — case 1 | Completing a mention after wide characters and a tab replaces only the typed mention. | integration | port |  | migrated-desktop-composer::completion_tests::completing_a_mention_after_wide_characters_replaces_only_the_typed_mention | unit | 4 |  | passing |
| TUI-8f0038aa.c2 | `packages/tui/test/prompt-offset.test.tsx` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-a2737d32.1.c1 | `packages/tui/test/prompt-paste.test.tsx` — case 1 | — | integration | not-applicable | terminal-ui: terminal signals, argv and key glyphs, terminal escape sequences |  | - | - |  |  |
| TUI-a2737d32.1.c4 | `packages/tui/test/prompt-paste.test.tsx` — case 4 | — | integration | not-applicable | terminal-ui: terminal signals, argv and key glyphs, terminal escape sequences |  | - | - |  |  |
| TUI-1e00f076.c1 | `packages/tui/test/prompt/attachment.test.ts` — case 1 | An identical attachment is added once. | unit | port |  | migrated-desktop-composer::attachments_tests::an_identical_attachment_is_added_once | unit | 4 |  | passing |
| TUI-1e00f076.c2 | `packages/tui/test/prompt/attachment.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-1e00f076.c3 | `packages/tui/test/prompt/attachment.test.ts` — case 3 | — | unit | port |  |  | unit | 4 | attachments are labelled by file name; images and documents are not numbered | ledger |
| TUI-1e00f076.c4 | `packages/tui/test/prompt/attachment.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-1e00f076.c5 | `packages/tui/test/prompt/attachment.test.ts` — case 5 | — | unit | port |  |  | unit | 4 | no attachment numbering | ledger |
| TUI-1e00f076.c6 | `packages/tui/test/prompt/attachment.test.ts` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-1e00f076.c7 | `packages/tui/test/prompt/attachment.test.ts` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-1e00f076.c8 | `packages/tui/test/prompt/attachment.test.ts` — case 8 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d1908a57.c1 | `packages/tui/test/prompt/autocomplete.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d1908a57.c2 | `packages/tui/test/prompt/autocomplete.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d1908a57.c3 | `packages/tui/test/prompt/autocomplete.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d1908a57.c4 | `packages/tui/test/prompt/autocomplete.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d1908a57.c5 | `packages/tui/test/prompt/autocomplete.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d1908a57.c6 | `packages/tui/test/prompt/autocomplete.test.ts` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d1908a57.c7 | `packages/tui/test/prompt/autocomplete.test.ts` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d1908a57.c8 | `packages/tui/test/prompt/autocomplete.test.ts` — case 8 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d1908a57.c9 | `packages/tui/test/prompt/autocomplete.test.ts` — case 9 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d1908a57.c10 | `packages/tui/test/prompt/autocomplete.test.ts` — case 10 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d1908a57.c11 | `packages/tui/test/prompt/autocomplete.test.ts` — case 11 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d1908a57.c12 | `packages/tui/test/prompt/autocomplete.test.ts` — case 12 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d1908a57.c13 | `packages/tui/test/prompt/autocomplete.test.ts` — case 13 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d1908a57.c14 | `packages/tui/test/prompt/autocomplete.test.ts` — case 14 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-2bc28991.1.c1 | `packages/tui/test/prompt/codec.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-2bc28991.1.c2 | `packages/tui/test/prompt/codec.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-2bc28991.1.c3 | `packages/tui/test/prompt/codec.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-2bc28991.1.c5 | `packages/tui/test/prompt/codec.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-130978ad.c1 | `packages/tui/test/prompt/display.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-130978ad.c2 | `packages/tui/test/prompt/display.test.ts` — case 2 | A trigger inside a word or right before whitespace opens no list. | unit | port |  | migrated-desktop-composer::completion_tests::a_trigger_followed_by_whitespace_opens_no_list; migrated-desktop-app::popup_tests::an_at_sign_inside_a_word_does_not_open_the_mention_list | unit | 4 |  | passing |
| TUI-130978ad.c3 | `packages/tui/test/prompt/display.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8a1b3726.c1 | `packages/tui/test/prompt/history-composer.test.tsx` — case 1 | — | integration | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-8a1b3726.c2 | `packages/tui/test/prompt/history-composer.test.tsx` — case 2 | — | integration | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-08ee6773.c1 | `packages/tui/test/prompt/history-provider.test.tsx` — case 1 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-08ee6773.c2 | `packages/tui/test/prompt/history-provider.test.tsx` — case 2 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-08ee6773.c3 | `packages/tui/test/prompt/history-provider.test.tsx` — case 3 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-08ee6773.c4 | `packages/tui/test/prompt/history-provider.test.tsx` — case 4 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-6337692f.c1 | `packages/tui/test/prompt/history.test.ts` — case 1 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-6337692f.c2 | `packages/tui/test/prompt/history.test.ts` — case 2 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-6337692f.c3 | `packages/tui/test/prompt/history.test.ts` — case 3 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-6337692f.c4 | `packages/tui/test/prompt/history.test.ts` — case 4 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-6337692f.c5 | `packages/tui/test/prompt/history.test.ts` — case 5 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-6337692f.c6 | `packages/tui/test/prompt/history.test.ts` — case 6 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-6337692f.c7 | `packages/tui/test/prompt/history.test.ts` — case 7 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-9b5e94ed.c1 | `packages/tui/test/prompt/jsonl.test.ts` — case 1 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-9b5e94ed.c2 | `packages/tui/test/prompt/jsonl.test.ts` — case 2 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| TUI-9300d900.c1 | `packages/tui/test/prompt/local-attachment.test.ts` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-9300d900.c2 | `packages/tui/test/prompt/local-attachment.test.ts` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-9300d900.c3 | `packages/tui/test/prompt/local-attachment.test.ts` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-9300d900.c4 | `packages/tui/test/prompt/local-attachment.test.ts` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-9300d900.c5 | `packages/tui/test/prompt/local-attachment.test.ts` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-9300d900.c6 | `packages/tui/test/prompt/local-attachment.test.ts` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-9300d900.c7 | `packages/tui/test/prompt/local-attachment.test.ts` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-9300d900.c8 | `packages/tui/test/prompt/local-attachment.test.ts` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-9300d900.c9 | `packages/tui/test/prompt/local-attachment.test.ts` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-9300d900.c10 | `packages/tui/test/prompt/local-attachment.test.ts` — case 10 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-9300d900.c11 | `packages/tui/test/prompt/local-attachment.test.ts` — case 11 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-9300d900.c12 | `packages/tui/test/prompt/local-attachment.test.ts` — case 12 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-d19cadd1.c1 | `packages/tui/test/prompt/mention.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d19cadd1.c2 | `packages/tui/test/prompt/mention.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d19cadd1.c3 | `packages/tui/test/prompt/mention.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-d19cadd1.c4 | `packages/tui/test/prompt/mention.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3a67fcec.c1 | `packages/tui/test/prompt/parse.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3a67fcec.c2 | `packages/tui/test/prompt/parse.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-ba2c8932.c1 | `packages/tui/test/prompt/part.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-ba2c8932.c2 | `packages/tui/test/prompt/part.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-85c9625c.1.c1 | `packages/tui/test/runtime.test.tsx` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-5d6a26a8.c1 | `packages/tui/test/session-activity-anchor.test.tsx` — case 1 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| TUI-5d6a26a8.c2 | `packages/tui/test/session-activity-anchor.test.tsx` — case 2 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| TUI-c2883657.c1 | `packages/tui/test/session-backfill-disclosure.test.tsx` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-b6b66444.c1 | `packages/tui/test/session-dialog-resync.test.tsx` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-b6b66444.c2 | `packages/tui/test/session-dialog-resync.test.tsx` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-3dc2733d.c1 | `packages/tui/test/session-fork-pending.test.tsx` — case 1 | — | integration | port |  |  | scripted-instance | 4 | scripted instance not used: `harness run` has no fork command and the pending state is window view state (composer view, AppState); no seam reaches it headless | manual |
| TUI-a4f4492f.c1 | `packages/tui/test/session-group-navigation.test.tsx` — case 1 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| TUI-4a4127ad.c1 | `packages/tui/test/session-history-interactions.test.tsx` — case 1 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| TUI-2537ac8a.c1 | `packages/tui/test/session-home.test.tsx` — case 1 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| TUI-3e1829b1.1.c4 | `packages/tui/test/session-panel.test.tsx` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-3e1829b1.1.c6 | `packages/tui/test/session-panel.test.tsx` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-3e1829b1.1.c7 | `packages/tui/test/session-panel.test.tsx` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-3e1829b1.1.c8 | `packages/tui/test/session-panel.test.tsx` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-3e1829b1.1.c11 | `packages/tui/test/session-panel.test.tsx` — case 11 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-e034881b.c1 | `packages/tui/test/session-shell-output.test.tsx` — case 1 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| TUI-6a127ad1.c1 | `packages/tui/test/session-shell-stopped.test.tsx` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| TUI-9e9f22e1.c1 | `packages/tui/test/session-submit-scroll.test.tsx` — case 1 | — | e2e | port |  |  | display | 4 | tour state 42 (manual walk) | tour |
| TUI-3c6f3fd9.c1 | `packages/tui/test/ui/file-path.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3c6f3fd9.c2 | `packages/tui/test/ui/file-path.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3c6f3fd9.c3 | `packages/tui/test/ui/file-path.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3c6f3fd9.c4 | `packages/tui/test/ui/file-path.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3c6f3fd9.c5 | `packages/tui/test/ui/file-path.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3c6f3fd9.c6 | `packages/tui/test/ui/file-path.test.ts` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3c6f3fd9.c7 | `packages/tui/test/ui/file-path.test.ts` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3c6f3fd9.c8 | `packages/tui/test/ui/file-path.test.ts` — case 8 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3c6f3fd9.c9 | `packages/tui/test/ui/file-path.test.ts` — case 9 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3c6f3fd9.c10 | `packages/tui/test/ui/file-path.test.ts` — case 10 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c66d6082.c1 | `packages/tui/test/ui/pane-resize.test.ts` — case 1 | — | unit | not-applicable | no-feature: side-pane resizing |  | - | - |  |  |
| TUI-c66d6082.c2 | `packages/tui/test/ui/pane-resize.test.ts` — case 2 | — | unit | not-applicable | no-feature: side-pane resizing |  | - | - |  |  |
| TUI-c66d6082.c3 | `packages/tui/test/ui/pane-resize.test.ts` — case 3 | — | unit | not-applicable | no-feature: side-pane resizing |  | - | - |  |  |
| TUI-c66d6082.c4 | `packages/tui/test/ui/pane-resize.test.ts` — case 4 | — | unit | not-applicable | no-feature: side-pane resizing |  | - | - |  |  |
| TUI-c66d6082.c5 | `packages/tui/test/ui/pane-resize.test.ts` — case 5 | — | unit | not-applicable | no-feature: side-pane resizing |  | - | - |  |  |
| TUI-c66d6082.c6 | `packages/tui/test/ui/pane-resize.test.ts` — case 6 | — | unit | not-applicable | no-feature: side-pane resizing |  | - | - |  |  |
| TUI-c66d6082.c7 | `packages/tui/test/ui/pane-resize.test.ts` — case 7 | — | unit | not-applicable | no-feature: side-pane resizing |  | - | - |  |  |
| TUI-192fd070.c1 | `packages/tui/test/ui/select-controller.test.ts` — case 1 | The highlight wraps at both ends, and a first step lands on the end it moves from. | unit | port |  | migrated-desktop-composer::selection_tests::the_highlight_wraps_at_both_ends_of_a_list; migrated-desktop-composer::selection_tests::with_nothing_highlighted_a_step_lands_on_the_end_it_moves_from | unit | 4 | the policy is always wrap | passing |
| TUI-192fd070.c2 | `packages/tui/test/ui/select-controller.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-192fd070.c3 | `packages/tui/test/ui/select-controller.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-192fd070.c4 | `packages/tui/test/ui/select-controller.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-385d9e6c.c1 | `packages/tui/test/ui/session-link.test.tsx` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-385d9e6c.c2 | `packages/tui/test/ui/session-link.test.tsx` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-385d9e6c.c3 | `packages/tui/test/ui/session-link.test.tsx` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-385d9e6c.c4 | `packages/tui/test/ui/session-link.test.tsx` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-385d9e6c.c5 | `packages/tui/test/ui/session-link.test.tsx` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-25300ca0.c1 | `packages/tui/test/util/added-patch.test.ts` — case 1 | — | unit | port |  |  | unit | 4 | an added file stays one hunk; it is not split into chunks | ledger |
| TUI-25300ca0.c2 | `packages/tui/test/util/added-patch.test.ts` — case 2 | An added file numbers its new lines and keeps the no-final-newline marker at its end. | unit | port |  | migrated-desktop-composer::diff_tests::a_patch_adding_a_whole_file_numbers_its_new_lines_and_keeps_the_marker | unit | 4 |  | passing |
| TUI-25300ca0.c3 | `packages/tui/test/util/added-patch.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8c987e65.c1 | `packages/tui/test/util/delayed-presence.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8c987e65.c2 | `packages/tui/test/util/delayed-presence.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8c987e65.c3 | `packages/tui/test/util/delayed-presence.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8c987e65.c4 | `packages/tui/test/util/delayed-presence.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8da987d0.c1 | `packages/tui/test/util/error-details.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-8da987d0.c2 | `packages/tui/test/util/error-details.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dbd3dbb3.c1 | `packages/tui/test/util/filetype.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dbd3dbb3.c2 | `packages/tui/test/util/filetype.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-dbd3dbb3.c3 | `packages/tui/test/util/filetype.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-94fc1803.c1 | `packages/tui/test/util/form.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-94fc1803.c2 | `packages/tui/test/util/form.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-94fc1803.c3 | `packages/tui/test/util/form.test.ts` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-94fc1803.c4 | `packages/tui/test/util/form.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-c455636f.c1 | `packages/tui/test/util/locale.test.ts` — case 1 | Text over its limit is cut at the end with an ellipsis. | unit | port |  | migrated-desktop-composer::tool_text_tests::text_within_its_limit_is_kept_and_longer_text_is_cut_with_an_ellipsis | unit | 4 | the limit is in characters; layout width is gpui's | passing |
| TUI-c455636f.c2 | `packages/tui/test/util/locale.test.ts` — case 2 | — | unit | port |  | migrated-desktop-composer::tool_text_tests::truncation_never_splits_a_grapheme | unit | 4 | ignored test: truncation counts characters, not graphemes | ledger |
| TUI-c455636f.c3 | `packages/tui/test/util/locale.test.ts` — case 3 | — | unit | port |  | migrated-desktop-composer::figures_tests::a_count_that_rounds_to_the_next_unit_rolls_over | unit | 4 | ignored test: 999950 shows 1000K | ledger |
| TUI-c455636f.c4 | `packages/tui/test/util/locale.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-3818dc7c.c1 | `packages/tui/test/util/path-format.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-06bef23e.c1 | `packages/tui/test/util/permission.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-1ea79719.1.c1 | `packages/tui/test/util/session.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-1ea79719.1.c2 | `packages/tui/test/util/session.test.ts` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-466679a4.1.c1 | `packages/tui/test/util/tool-display.test.ts` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-466679a4.1.c4 | `packages/tui/test/util/tool-display.test.ts` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-466679a4.1.c5 | `packages/tui/test/util/tool-display.test.ts` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| TUI-466679a4.1.c6 | `packages/tui/test/util/tool-display.test.ts` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-2b523e9e.c1 | `packages/cli-rs/crates/acp/src/permission/unified.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-2b523e9e.c2 | `packages/cli-rs/crates/acp/src/permission/unified.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-2b523e9e.c3 | `packages/cli-rs/crates/acp/src/permission/unified.rs` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-2b523e9e.c4 | `packages/cli-rs/crates/acp/src/permission/unified.rs` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-0c71147b.2.c7 | `packages/cli-rs/crates/api/src/events.rs` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-921d3ddb.c1 | `packages/cli-rs/crates/cli/src/signals.rs` — case 1 | — | unit | not-applicable | terminal-ui: terminal signals, argv and key glyphs, terminal escape sequences |  | - | - |  |  |
| NRS-921d3ddb.c2 | `packages/cli-rs/crates/cli/src/signals.rs` — case 2 | — | unit | not-applicable | terminal-ui: terminal signals, argv and key glyphs, terminal escape sequences |  | - | - |  |  |
| NRS-921d3ddb.c3 | `packages/cli-rs/crates/cli/src/signals.rs` — case 3 | — | unit | not-applicable | terminal-ui: terminal signals, argv and key glyphs, terminal escape sequences |  | - | - |  |  |
| NRS-921d3ddb.c4 | `packages/cli-rs/crates/cli/src/signals.rs` — case 4 | — | unit | not-applicable | terminal-ui: terminal signals, argv and key glyphs, terminal escape sequences |  | - | - |  |  |
| NRS-921d3ddb.c5 | `packages/cli-rs/crates/cli/src/signals.rs` — case 5 | — | unit | not-applicable | terminal-ui: terminal signals, argv and key glyphs, terminal escape sequences |  | - | - |  |  |
| NRS-a97188cb.c1 | `packages/cli-rs/crates/cli/tests/scratch.rs` — case 1 | — | integration | not-applicable | terminal-ui: terminal signals, argv and key glyphs, terminal escape sequences |  | - | - |  |  |
| NRS-a97188cb.c2 | `packages/cli-rs/crates/cli/tests/scratch.rs` — case 2 | — | integration | not-applicable | terminal-ui: terminal signals, argv and key glyphs, terminal escape sequences |  | - | - |  |  |
| NRS-a97188cb.c3 | `packages/cli-rs/crates/cli/tests/scratch.rs` — case 3 | — | integration | not-applicable | terminal-ui: terminal signals, argv and key glyphs, terminal escape sequences |  | - | - |  |  |
| NRS-a97188cb.c4 | `packages/cli-rs/crates/cli/tests/scratch.rs` — case 4 | — | integration | not-applicable | terminal-ui: terminal signals, argv and key glyphs, terminal escape sequences |  | - | - |  |  |
| NRS-1722dca5.c1 | `packages/cli-rs/crates/local/src/jsonl.rs` — case 1 | — | integration | not-applicable | no-feature: prompt history |  | - | - |  |  |
| NRS-1722dca5.c2 | `packages/cli-rs/crates/local/src/jsonl.rs` — case 2 | — | integration | not-applicable | no-feature: prompt history |  | - | - |  |  |
| NRS-1722dca5.c3 | `packages/cli-rs/crates/local/src/jsonl.rs` — case 3 | — | integration | not-applicable | no-feature: prompt history |  | - | - |  |  |
| NRS-1722dca5.c4 | `packages/cli-rs/crates/local/src/jsonl.rs` — case 4 | — | integration | not-applicable | no-feature: prompt history |  | - | - |  |  |
| NRS-1722dca5.c5 | `packages/cli-rs/crates/local/src/jsonl.rs` — case 5 | — | integration | not-applicable | no-feature: prompt history |  | - | - |  |  |
| NRS-1722dca5.c6 | `packages/cli-rs/crates/local/src/jsonl.rs` — case 6 | — | integration | not-applicable | no-feature: prompt history |  | - | - |  |  |
| NRS-ab56616a.c1 | `packages/cli-rs/crates/local/src/lock.rs` — case 1 | — | integration | not-applicable | reference-internal: cross-process lock of the reference client store |  | - | - |  |  |
| NRS-ab56616a.c2 | `packages/cli-rs/crates/local/src/lock.rs` — case 2 | — | integration | not-applicable | reference-internal: cross-process lock of the reference client store |  | - | - |  |  |
| NRS-ab56616a.c3 | `packages/cli-rs/crates/local/src/lock.rs` — case 3 | — | integration | not-applicable | reference-internal: cross-process lock of the reference client store |  | - | - |  |  |
| NRS-4e00e05a.c1 | `packages/cli-rs/crates/local/src/model_pref.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-4e00e05a.c2 | `packages/cli-rs/crates/local/src/model_pref.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-4e00e05a.c3 | `packages/cli-rs/crates/local/src/model_pref.rs` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-4e00e05a.c4 | `packages/cli-rs/crates/local/src/model_pref.rs` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-f5ba324b.c1 | `packages/cli-rs/crates/local/src/pins.rs` — case 1 | — | integration | not-applicable | no-feature: pinned sessions and the quick switcher |  | - | - |  |  |
| NRS-f5ba324b.c2 | `packages/cli-rs/crates/local/src/pins.rs` — case 2 | — | integration | not-applicable | no-feature: pinned sessions and the quick switcher |  | - | - |  |  |
| NRS-751161e4.c1 | `packages/cli-rs/crates/local/src/storage.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-751161e4.c2 | `packages/cli-rs/crates/local/src/storage.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-751161e4.c3 | `packages/cli-rs/crates/local/src/storage.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-751161e4.c4 | `packages/cli-rs/crates/local/src/storage.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-95add2bb.c1 | `packages/cli-rs/crates/mini/src/footers/menu.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-e23972e4.1.c1 | `packages/cli-rs/crates/mini/src/footers/mod.rs` — case 1 | — | unit | port |  |  | unit | 4 | nothing filters link schemes before opening (same as S2-C3a) | ledger |
| NRS-e23972e4.2.c2 | `packages/cli-rs/crates/mini/src/footers/mod.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-e23972e4.2.c3 | `packages/cli-rs/crates/mini/src/footers/mod.rs` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-c984a966.c1 | `packages/cli-rs/crates/mini/src/prompt/history.rs` — case 1 | — | unit | not-applicable | no-feature: prompt history |  | - | - |  |  |
| NRS-d993d215.c1 | `packages/cli-rs/crates/mini/src/prompt/menu.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-d993d215.c2 | `packages/cli-rs/crates/mini/src/prompt/menu.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-b34f927a.2.c2 | `packages/cli-rs/crates/mini/src/prompt/mod.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-b34f927a.2.c3 | `packages/cli-rs/crates/mini/src/prompt/mod.rs` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-28140458.2.c2 | `packages/cli-rs/crates/mini/src/prompt/parts.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-781af13e.c1 | `packages/cli-rs/crates/mini/src/prompt/status.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-3e7e58e8.3.c3 | `packages/cli-rs/crates/mini/src/replay.rs` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-3e7e58e8.3.c5 | `packages/cli-rs/crates/mini/src/replay.rs` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-3e7e58e8.3.c6 | `packages/cli-rs/crates/mini/src/replay.rs` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-3e7e58e8.3.c7 | `packages/cli-rs/crates/mini/src/replay.rs` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-3e7e58e8.3.c9 | `packages/cli-rs/crates/mini/src/replay.rs` — case 9 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-3e7e58e8.3.c11 | `packages/cli-rs/crates/mini/src/replay.rs` — case 11 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-3e7e58e8.3.c12 | `packages/cli-rs/crates/mini/src/replay.rs` — case 12 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-3e7e58e8.3.c13 | `packages/cli-rs/crates/mini/src/replay.rs` — case 13 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-3e7e58e8.3.c15 | `packages/cli-rs/crates/mini/src/replay.rs` — case 15 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-3e7e58e8.3.c18 | `packages/cli-rs/crates/mini/src/replay.rs` — case 18 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-22a3d92b.2.c1 | `packages/cli-rs/crates/mini/src/shell.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-22a3d92b.2.c2 | `packages/cli-rs/crates/mini/src/shell.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-22a3d92b.2.c4 | `packages/cli-rs/crates/mini/src/shell.rs` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-fc1dcb18.c1 | `packages/cli-rs/crates/mini/src/splash.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-0efb1655.c1 | `packages/cli-rs/crates/mini/src/subagents.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-0efb1655.c2 | `packages/cli-rs/crates/mini/src/subagents.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-0efb1655.c3 | `packages/cli-rs/crates/mini/src/subagents.rs` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-5476b684.c1 | `packages/cli-rs/crates/mini/src/tools.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-5338876f.c1 | `packages/cli-rs/crates/mini/src/variants.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-dfdeb1f1.c1 | `packages/cli-rs/crates/store/src/messages.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-99842c3f.c1 | `packages/cli-rs/crates/store/src/projects.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c1 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c2 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c4 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c5 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c6 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c7 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c8 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c10 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 10 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c11 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 11 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c14 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 14 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c16 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 16 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c17 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 17 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c18 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 18 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c19 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 19 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c20 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 20 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c21 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 21 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c22 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 22 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c23 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 23 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e0361ba.1.c24 | `packages/cli-rs/crates/store/tests/all/data.rs` — case 24 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-613cc51d.c1 | `packages/cli-rs/crates/store/tests/all/eviction.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-613cc51d.c2 | `packages/cli-rs/crates/store/tests/all/eviction.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-613cc51d.c3 | `packages/cli-rs/crates/store/tests/all/eviction.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-613cc51d.c4 | `packages/cli-rs/crates/store/tests/all/eviction.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-300dfd84.c1 | `packages/cli-rs/crates/store/tests/all/history.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-300dfd84.c2 | `packages/cli-rs/crates/store/tests/all/history.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-300dfd84.c3 | `packages/cli-rs/crates/store/tests/all/history.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-300dfd84.c4 | `packages/cli-rs/crates/store/tests/all/history.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-300dfd84.c5 | `packages/cli-rs/crates/store/tests/all/history.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e9f827be.c1 | `packages/cli-rs/crates/store/tests/all/inbox_race.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e9f827be.c2 | `packages/cli-rs/crates/store/tests/all/inbox_race.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e9f827be.c3 | `packages/cli-rs/crates/store/tests/all/inbox_race.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e9f827be.c4 | `packages/cli-rs/crates/store/tests/all/inbox_race.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e9f827be.c5 | `packages/cli-rs/crates/store/tests/all/inbox_race.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e9f827be.c6 | `packages/cli-rs/crates/store/tests/all/inbox_race.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e9f827be.c7 | `packages/cli-rs/crates/store/tests/all/inbox_race.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-82b01f8a.c1 | `packages/cli-rs/crates/store/tests/all/jobs.rs` — case 1 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| NRS-82b01f8a.c2 | `packages/cli-rs/crates/store/tests/all/jobs.rs` — case 2 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| NRS-82b01f8a.c3 | `packages/cli-rs/crates/store/tests/all/jobs.rs` — case 3 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| NRS-82b01f8a.c4 | `packages/cli-rs/crates/store/tests/all/jobs.rs` — case 4 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| NRS-09a42fdb.2.c1 | `packages/cli-rs/crates/store/tests/all/location.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-09a42fdb.2.c2 | `packages/cli-rs/crates/store/tests/all/location.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-09a42fdb.2.c3 | `packages/cli-rs/crates/store/tests/all/location.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-09a42fdb.2.c7 | `packages/cli-rs/crates/store/tests/all/location.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-09a42fdb.2.c11 | `packages/cli-rs/crates/store/tests/all/location.rs` — case 11 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-09a42fdb.2.c12 | `packages/cli-rs/crates/store/tests/all/location.rs` — case 12 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-09a42fdb.2.c14 | `packages/cli-rs/crates/store/tests/all/location.rs` — case 14 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-7fd74547.1.c1 | `packages/cli-rs/crates/store/tests/all/model.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-7fd74547.1.c2 | `packages/cli-rs/crates/store/tests/all/model.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-7fd74547.1.c3 | `packages/cli-rs/crates/store/tests/all/model.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-7fd74547.1.c4 | `packages/cli-rs/crates/store/tests/all/model.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-7fd74547.1.c5 | `packages/cli-rs/crates/store/tests/all/model.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-7fd74547.1.c6 | `packages/cli-rs/crates/store/tests/all/model.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-7fd74547.1.c8 | `packages/cli-rs/crates/store/tests/all/model.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-7fd74547.1.c13 | `packages/cli-rs/crates/store/tests/all/model.rs` — case 13 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-fee0dc60.c1 | `packages/cli-rs/crates/store/tests/all/pending_status.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-fee0dc60.c2 | `packages/cli-rs/crates/store/tests/all/pending_status.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-fee0dc60.c3 | `packages/cli-rs/crates/store/tests/all/pending_status.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-fee0dc60.c4 | `packages/cli-rs/crates/store/tests/all/pending_status.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-fee0dc60.c5 | `packages/cli-rs/crates/store/tests/all/pending_status.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-fee0dc60.c6 | `packages/cli-rs/crates/store/tests/all/pending_status.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-fee0dc60.c7 | `packages/cli-rs/crates/store/tests/all/pending_status.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-fee0dc60.c8 | `packages/cli-rs/crates/store/tests/all/pending_status.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-fee0dc60.c9 | `packages/cli-rs/crates/store/tests/all/pending_status.rs` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-f8c13551.1.c5 | `packages/cli-rs/crates/store/tests/all/refresh.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-f8c13551.1.c6 | `packages/cli-rs/crates/store/tests/all/refresh.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-f8c13551.1.c7 | `packages/cli-rs/crates/store/tests/all/refresh.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-88602b2e.2.c10 | `packages/cli-rs/crates/store/tests/all/review_fixes.rs` — case 10 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-88602b2e.2.c14 | `packages/cli-rs/crates/store/tests/all/review_fixes.rs` — case 14 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-88602b2e.2.c16 | `packages/cli-rs/crates/store/tests/all/review_fixes.rs` — case 16 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-88602b2e.2.c20 | `packages/cli-rs/crates/store/tests/all/review_fixes.rs` — case 20 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-88602b2e.2.c21 | `packages/cli-rs/crates/store/tests/all/review_fixes.rs` — case 21 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-6942f4fc.c1 | `packages/cli-rs/crates/tui/src/dialogs/open.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-a2ad5fc7.c1 | `packages/cli-rs/crates/tui/src/dialogs/session_list.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-38c8d7ad.c1 | `packages/cli-rs/crates/tui/src/features/links.rs` — case 1 | — | integration | port |  |  | unit | 4 | nothing filters link schemes before opening (same as S2-C3a) | ledger |
| NRS-38c8d7ad.c2 | `packages/cli-rs/crates/tui/src/features/links.rs` — case 2 | — | integration | port |  |  | unit | 4 | nothing filters link schemes before opening (same as S2-C3a) | ledger |
| NRS-6c872d0a.c1 | `packages/cli-rs/crates/tui/src/plugins/diffs/tree.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-55f17bf3.1.c1 | `packages/cli-rs/crates/tui/src/plugins/host.rs` — case 1 | — | unit | not-applicable | no-feature: installable theme files |  | - | - |  |  |
| NRS-5e2d10b5.c1 | `packages/cli-rs/crates/tui/src/plugins/notifications.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-5e2d10b5.c2 | `packages/cli-rs/crates/tui/src/plugins/notifications.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-5e2d10b5.c3 | `packages/cli-rs/crates/tui/src/plugins/notifications.rs` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-5e2d10b5.c4 | `packages/cli-rs/crates/tui/src/plugins/notifications.rs` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-5e2d10b5.c5 | `packages/cli-rs/crates/tui/src/plugins/notifications.rs` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-a6eef869.c1 | `packages/cli-rs/crates/tui/src/plugins/sidebar_context.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-a6eef869.c2 | `packages/cli-rs/crates/tui/src/plugins/sidebar_context.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-2555a034.c1 | `packages/cli-rs/crates/tui/src/plugins/stats.rs` — case 1 | — | unit | port |  | migrated-desktop-composer::figures_tests::counts_are_shown_plain_then_in_thousands_then_in_millions | unit | 4 | thousands are whole (1500 shows 2K), millions keep one truncated decimal; the reference keeps one decimal for both | ledger |
| NRS-bb23fb70.c1 | `packages/cli-rs/crates/tui/src/prompt/autocomplete/mod.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bb23fb70.c2 | `packages/cli-rs/crates/tui/src/prompt/autocomplete/mod.rs` — case 2 | Commands with an equal match rank by name. | unit | port |  | migrated-desktop-composer::completion_tests::commands_rank_prefix_matches_first_and_ties_by_name | unit | 4 | byte order of names, same as locale order for ASCII names | passing |
| NRS-556c40a2.c1 | `packages/cli-rs/crates/tui/src/prompt/editor.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-f118838c.1.c1 | `packages/cli-rs/crates/tui/src/prompt/paste.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-19aff255.c1 | `packages/cli-rs/crates/tui/src/routes/session/grouping.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-19aff255.c2 | `packages/cli-rs/crates/tui/src/routes/session/grouping.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-19aff255.c3 | `packages/cli-rs/crates/tui/src/routes/session/grouping.rs` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-19aff255.c4 | `packages/cli-rs/crates/tui/src/routes/session/grouping.rs` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-0fce7b13.c1 | `packages/cli-rs/crates/tui/src/routes/session/messages/list.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-0fce7b13.c2 | `packages/cli-rs/crates/tui/src/routes/session/messages/list.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-0fce7b13.c3 | `packages/cli-rs/crates/tui/src/routes/session/messages/list.rs` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-89feb719.c1 | `packages/cli-rs/crates/tui/src/routes/session/messages/shell.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-89feb719.c2 | `packages/cli-rs/crates/tui/src/routes/session/messages/shell.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-f346d624.c1 | `packages/cli-rs/crates/tui/src/routes/session/tools/diagnostics.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-3340bb0e.c1 | `packages/cli-rs/crates/tui/src/routes/session/tools/patch.rs` — case 1 | A patch reports each file with its path and line counts. | unit | port |  | migrated-desktop-composer::diff_tests::a_patch_reports_each_files_path_and_line_counts | unit | 4 |  | passing |
| NRS-3340bb0e.c2 | `packages/cli-rs/crates/tui/src/routes/session/tools/patch.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-9c6ec742.c1 | `packages/cli-rs/crates/tui/src/routes/session/tools/question.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-07a2c5ab.c1 | `packages/cli-rs/crates/tui/src/routes/session/tools/subagent.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-6800ce50.1.c1 | `packages/cli-rs/crates/tui/tests/all/actions.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-6800ce50.1.c2 | `packages/cli-rs/crates/tui/tests/all/actions.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-6800ce50.1.c3 | `packages/cli-rs/crates/tui/tests/all/actions.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-6800ce50.1.c4 | `packages/cli-rs/crates/tui/tests/all/actions.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-6800ce50.1.c5 | `packages/cli-rs/crates/tui/tests/all/actions.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-6800ce50.1.c6 | `packages/cli-rs/crates/tui/tests/all/actions.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-6800ce50.1.c7 | `packages/cli-rs/crates/tui/tests/all/actions.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-6800ce50.1.c8 | `packages/cli-rs/crates/tui/tests/all/actions.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-6800ce50.1.c9 | `packages/cli-rs/crates/tui/tests/all/actions.rs` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-6800ce50.1.c10 | `packages/cli-rs/crates/tui/tests/all/actions.rs` — case 10 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-6800ce50.1.c12 | `packages/cli-rs/crates/tui/tests/all/actions.rs` — case 12 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-6800ce50.1.c13 | `packages/cli-rs/crates/tui/tests/all/actions.rs` — case 13 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-6800ce50.2.c14 | `packages/cli-rs/crates/tui/tests/all/actions.rs` — case 14 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-6800ce50.2.c15 | `packages/cli-rs/crates/tui/tests/all/actions.rs` — case 15 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-9f3bb4a4.c1 | `packages/cli-rs/crates/tui/tests/all/animations.rs` — case 1 | — | integration | port |  |  | display | 4 | tour state 47 (manual walk) | tour |
| NRS-9f3bb4a4.c2 | `packages/cli-rs/crates/tui/tests/all/animations.rs` — case 2 | — | integration | port |  |  | display | 4 | tour state 47 (manual walk) | tour |
| NRS-9f3bb4a4.c3 | `packages/cli-rs/crates/tui/tests/all/animations.rs` — case 3 | — | integration | port |  |  | display | 4 | tour state 47 (manual walk) | tour |
| NRS-71c1e4e2.1.c1 | `packages/cli-rs/crates/tui/tests/all/attach.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-71c1e4e2.1.c2 | `packages/cli-rs/crates/tui/tests/all/attach.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-71c1e4e2.1.c3 | `packages/cli-rs/crates/tui/tests/all/attach.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-71c1e4e2.1.c4 | `packages/cli-rs/crates/tui/tests/all/attach.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-71c1e4e2.1.c5 | `packages/cli-rs/crates/tui/tests/all/attach.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-71c1e4e2.1.c6 | `packages/cli-rs/crates/tui/tests/all/attach.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-71c1e4e2.1.c8 | `packages/cli-rs/crates/tui/tests/all/attach.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-71c1e4e2.1.c9 | `packages/cli-rs/crates/tui/tests/all/attach.rs` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-71c1e4e2.1.c10 | `packages/cli-rs/crates/tui/tests/all/attach.rs` — case 10 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-71c1e4e2.1.c11 | `packages/cli-rs/crates/tui/tests/all/attach.rs` — case 11 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-71c1e4e2.1.c12 | `packages/cli-rs/crates/tui/tests/all/attach.rs` — case 12 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-41478118.1.c1 | `packages/cli-rs/crates/tui/tests/all/click_focus.rs` — case 1 | — | integration | port |  |  | display | 4 | tour state 48 (manual walk) | tour |
| NRS-41478118.1.c2 | `packages/cli-rs/crates/tui/tests/all/click_focus.rs` — case 2 | — | integration | port |  |  | display | 4 | tour state 48 (manual walk) | tour |
| NRS-41478118.1.c3 | `packages/cli-rs/crates/tui/tests/all/click_focus.rs` — case 3 | — | integration | port |  |  | display | 4 | tour state 48 (manual walk) | tour |
| NRS-41478118.1.c4 | `packages/cli-rs/crates/tui/tests/all/click_focus.rs` — case 4 | — | integration | port |  |  | display | 4 | tour state 48 (manual walk) | tour |
| NRS-41478118.1.c5 | `packages/cli-rs/crates/tui/tests/all/click_focus.rs` — case 5 | — | integration | port |  |  | display | 4 | tour state 48 (manual walk) | tour |
| NRS-41478118.1.c6 | `packages/cli-rs/crates/tui/tests/all/click_focus.rs` — case 6 | — | integration | port |  |  | display | 4 | tour state 48 (manual walk) | tour |
| NRS-20ca05b0.c1 | `packages/cli-rs/crates/tui/tests/all/cold_catalogs.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-20ca05b0.c2 | `packages/cli-rs/crates/tui/tests/all/cold_catalogs.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-20ca05b0.c3 | `packages/cli-rs/crates/tui/tests/all/cold_catalogs.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-20ca05b0.c4 | `packages/cli-rs/crates/tui/tests/all/cold_catalogs.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d3f9509c.1.c1 | `packages/cli-rs/crates/tui/tests/all/complete.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d3f9509c.1.c2 | `packages/cli-rs/crates/tui/tests/all/complete.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d3f9509c.1.c3 | `packages/cli-rs/crates/tui/tests/all/complete.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d3f9509c.1.c4 | `packages/cli-rs/crates/tui/tests/all/complete.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d3f9509c.1.c5 | `packages/cli-rs/crates/tui/tests/all/complete.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d3f9509c.1.c7 | `packages/cli-rs/crates/tui/tests/all/complete.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d3f9509c.1.c8 | `packages/cli-rs/crates/tui/tests/all/complete.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d3f9509c.1.c9 | `packages/cli-rs/crates/tui/tests/all/complete.rs` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d3f9509c.1.c12 | `packages/cli-rs/crates/tui/tests/all/complete.rs` — case 12 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d3f9509c.1.c14 | `packages/cli-rs/crates/tui/tests/all/complete.rs` — case 14 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d3f9509c.1.c15 | `packages/cli-rs/crates/tui/tests/all/complete.rs` — case 15 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d3f9509c.1.c19 | `packages/cli-rs/crates/tui/tests/all/complete.rs` — case 19 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-c89dffcf.1.c3 | `packages/cli-rs/crates/tui/tests/all/composer.rs` — case 3 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| NRS-c89dffcf.1.c6 | `packages/cli-rs/crates/tui/tests/all/composer.rs` — case 6 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| NRS-c89dffcf.1.c8 | `packages/cli-rs/crates/tui/tests/all/composer.rs` — case 8 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| NRS-c89dffcf.1.c9 | `packages/cli-rs/crates/tui/tests/all/composer.rs` — case 9 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| NRS-c89dffcf.1.c10 | `packages/cli-rs/crates/tui/tests/all/composer.rs` — case 10 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| NRS-c89dffcf.1.c11 | `packages/cli-rs/crates/tui/tests/all/composer.rs` — case 11 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| NRS-c89dffcf.1.c12 | `packages/cli-rs/crates/tui/tests/all/composer.rs` — case 12 | — | integration | not-applicable | no-feature: background shell jobs and their dock |  | - | - |  |  |
| NRS-b3f83d76.1.c5 | `packages/cli-rs/crates/tui/tests/all/config_live.rs` — case 5 | — | integration | not-applicable | no-feature: live reload of a settings file edited outside the app |  | - | - |  |  |
| NRS-b3f83d76.1.c6 | `packages/cli-rs/crates/tui/tests/all/config_live.rs` — case 6 | — | integration | not-applicable | no-feature: live reload of a settings file edited outside the app |  | - | - |  |  |
| NRS-b3f83d76.1.c7 | `packages/cli-rs/crates/tui/tests/all/config_live.rs` — case 7 | — | integration | not-applicable | no-feature: live reload of a settings file edited outside the app |  | - | - |  |  |
| NRS-1c55d301.1.c2 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c3 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c4 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c6 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c7 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 7 | Added, deleted, renamed and modified files are told apart. | integration | port |  | migrated-desktop-composer::diff_tests::every_kind_of_file_change_is_told_apart | unit | 4 |  | passing |
| NRS-1c55d301.1.c9 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c12 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 12 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c13 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 13 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c14 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 14 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c16 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 16 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c17 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 17 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c20 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 20 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c23 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 23 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c24 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 24 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c25 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 25 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c26 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 26 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c27 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 27 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c28 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 28 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c29 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 29 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c31 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 31 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c32 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 32 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c33 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 33 | A hash in a file name is part of its path. | integration | port |  | migrated-desktop-composer::diff_tests::a_hash_in_a_file_name_is_part_of_the_path | unit | 4 |  | passing |
| NRS-1c55d301.1.c34 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 34 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c35 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 35 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c36 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 36 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c37 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 37 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c38 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 38 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c39 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 39 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c40 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 40 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c43 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 43 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c44 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 44 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c46 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 46 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c49 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 49 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.1.c50 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 50 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c55d301.2.c8 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 8 | — | integration | port |  |  | display | 4 | tour state 41 (manual walk) | tour |
| NRS-1c55d301.2.c11 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 11 | — | integration | port |  |  | display | 4 | tour state 41 (manual walk) | tour |
| NRS-1c55d301.2.c45 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 45 | — | integration | port |  |  | display | 4 | tour state 41 (manual walk) | tour |
| NRS-1c55d301.2.c47 | `packages/cli-rs/crates/tui/tests/all/diffs.rs` — case 47 | — | integration | port |  |  | display | 4 | tour state 41 (manual walk) | tour |
| NRS-47d01193.1.c1 | `packages/cli-rs/crates/tui/tests/all/form.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-47d01193.1.c2 | `packages/cli-rs/crates/tui/tests/all/form.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-47d01193.1.c4 | `packages/cli-rs/crates/tui/tests/all/form.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-47d01193.1.c6 | `packages/cli-rs/crates/tui/tests/all/form.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-47d01193.1.c7 | `packages/cli-rs/crates/tui/tests/all/form.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-47d01193.1.c8 | `packages/cli-rs/crates/tui/tests/all/form.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-47d01193.1.c9 | `packages/cli-rs/crates/tui/tests/all/form.rs` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-47d01193.1.c10 | `packages/cli-rs/crates/tui/tests/all/form.rs` — case 10 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-47d01193.1.c12 | `packages/cli-rs/crates/tui/tests/all/form.rs` — case 12 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-47d01193.1.c13 | `packages/cli-rs/crates/tui/tests/all/form.rs` — case 13 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-47d01193.1.c14 | `packages/cli-rs/crates/tui/tests/all/form.rs` — case 14 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-b2425530.2.c3 | `packages/cli-rs/crates/tui/tests/all/home_footer.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-b2425530.2.c7 | `packages/cli-rs/crates/tui/tests/all/home_footer.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-f382a1a1.c1 | `packages/cli-rs/crates/tui/tests/all/hover_pointer.rs` — case 1 | — | integration | port |  |  | display | 4 | tour state 48 (manual walk) | tour |
| NRS-f382a1a1.c2 | `packages/cli-rs/crates/tui/tests/all/hover_pointer.rs` — case 2 | — | integration | port |  |  | display | 4 | tour state 48 (manual walk) | tour |
| NRS-c9616889.1.c1 | `packages/cli-rs/crates/tui/tests/all/mcp.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-c9616889.1.c3 | `packages/cli-rs/crates/tui/tests/all/mcp.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-c9616889.1.c4 | `packages/cli-rs/crates/tui/tests/all/mcp.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-c9616889.1.c5 | `packages/cli-rs/crates/tui/tests/all/mcp.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-c9616889.1.c6 | `packages/cli-rs/crates/tui/tests/all/mcp.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-c9616889.1.c7 | `packages/cli-rs/crates/tui/tests/all/mcp.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-c9616889.1.c8 | `packages/cli-rs/crates/tui/tests/all/mcp.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d77725a1.1.c1 | `packages/cli-rs/crates/tui/tests/all/messages.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d77725a1.1.c2 | `packages/cli-rs/crates/tui/tests/all/messages.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d77725a1.1.c3 | `packages/cli-rs/crates/tui/tests/all/messages.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d77725a1.1.c4 | `packages/cli-rs/crates/tui/tests/all/messages.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d77725a1.1.c7 | `packages/cli-rs/crates/tui/tests/all/messages.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d77725a1.1.c8 | `packages/cli-rs/crates/tui/tests/all/messages.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-d77725a1.1.c9 | `packages/cli-rs/crates/tui/tests/all/messages.rs` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e9158927.2.c11 | `packages/cli-rs/crates/tui/tests/all/models.rs` — case 11 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e9158927.2.c14 | `packages/cli-rs/crates/tui/tests/all/models.rs` — case 14 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e9158927.2.c16 | `packages/cli-rs/crates/tui/tests/all/models.rs` — case 16 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e9158927.2.c17 | `packages/cli-rs/crates/tui/tests/all/models.rs` — case 17 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e9158927.2.c18 | `packages/cli-rs/crates/tui/tests/all/models.rs` — case 18 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e9158927.2.c19 | `packages/cli-rs/crates/tui/tests/all/models.rs` — case 19 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e9158927.2.c22 | `packages/cli-rs/crates/tui/tests/all/models.rs` — case 22 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-12fbd670.1.c3 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-12fbd670.1.c6 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-12fbd670.1.c7 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-12fbd670.1.c9 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-12fbd670.1.c11 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 11 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-12fbd670.1.c12 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 12 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-12fbd670.1.c13 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 13 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-12fbd670.1.c14 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 14 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-12fbd670.1.c15 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 15 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-12fbd670.1.c16 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 16 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-12fbd670.1.c18 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 18 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-12fbd670.1.c21 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 21 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-12fbd670.2.c1 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 1 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| NRS-12fbd670.2.c2 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 2 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| NRS-12fbd670.2.c5 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 5 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| NRS-12fbd670.2.c10 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 10 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| NRS-12fbd670.2.c20 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 20 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| NRS-12fbd670.2.c22 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 22 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| NRS-12fbd670.2.c23 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 23 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| NRS-12fbd670.2.c24 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 24 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| NRS-12fbd670.2.c25 | `packages/cli-rs/crates/tui/tests/all/navigate.rs` — case 25 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| NRS-8119030c.1.c1 | `packages/cli-rs/crates/tui/tests/all/permission.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-8119030c.1.c2 | `packages/cli-rs/crates/tui/tests/all/permission.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-8119030c.1.c3 | `packages/cli-rs/crates/tui/tests/all/permission.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-8119030c.1.c4 | `packages/cli-rs/crates/tui/tests/all/permission.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-8119030c.1.c7 | `packages/cli-rs/crates/tui/tests/all/permission.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-8119030c.1.c8 | `packages/cli-rs/crates/tui/tests/all/permission.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-6f6c3d5b.2.c9 | `packages/cli-rs/crates/tui/tests/all/plugin_machines.rs` — case 9 | — | snapshot | port |  |  | unit | 4 |  | manual |
| NRS-6f6c3d5b.2.c10 | `packages/cli-rs/crates/tui/tests/all/plugin_machines.rs` — case 10 | — | snapshot | port |  |  | unit | 4 |  | manual |
| NRS-f35739f5.1.c1 | `packages/cli-rs/crates/tui/tests/all/prompt_footer.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-5bd2d363.2.c2 | `packages/cli-rs/crates/tui/tests/all/prompt.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-5bd2d363.2.c3 | `packages/cli-rs/crates/tui/tests/all/prompt.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-5bd2d363.2.c4 | `packages/cli-rs/crates/tui/tests/all/prompt.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-5bd2d363.2.c5 | `packages/cli-rs/crates/tui/tests/all/prompt.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-5bd2d363.2.c6 | `packages/cli-rs/crates/tui/tests/all/prompt.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-5bd2d363.2.c9 | `packages/cli-rs/crates/tui/tests/all/prompt.rs` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-5bd2d363.2.c10 | `packages/cli-rs/crates/tui/tests/all/prompt.rs` — case 10 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-5bd2d363.2.c11 | `packages/cli-rs/crates/tui/tests/all/prompt.rs` — case 11 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-5bd2d363.2.c13 | `packages/cli-rs/crates/tui/tests/all/prompt.rs` — case 13 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-5bd2d363.2.c15 | `packages/cli-rs/crates/tui/tests/all/prompt.rs` — case 15 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-5bd2d363.2.c16 | `packages/cli-rs/crates/tui/tests/all/prompt.rs` — case 16 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-5bd2d363.2.c18 | `packages/cli-rs/crates/tui/tests/all/prompt.rs` — case 18 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-5bd2d363.2.c19 | `packages/cli-rs/crates/tui/tests/all/prompt.rs` — case 19 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e1ea8c47.c1 | `packages/cli-rs/crates/tui/tests/all/pump.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-e1ea8c47.c2 | `packages/cli-rs/crates/tui/tests/all/pump.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-c0e7755c.c1 | `packages/cli-rs/crates/tui/tests/all/queue.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-c0e7755c.c2 | `packages/cli-rs/crates/tui/tests/all/queue.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-c0e7755c.c3 | `packages/cli-rs/crates/tui/tests/all/queue.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-c0e7755c.c4 | `packages/cli-rs/crates/tui/tests/all/queue.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-c0e7755c.c5 | `packages/cli-rs/crates/tui/tests/all/queue.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-c0e7755c.c6 | `packages/cli-rs/crates/tui/tests/all/queue.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-c0e7755c.c7 | `packages/cli-rs/crates/tui/tests/all/queue.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-c0e7755c.c8 | `packages/cli-rs/crates/tui/tests/all/queue.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-62d626b1.1.c1 | `packages/cli-rs/crates/tui/tests/all/review_ms1.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-62d626b1.1.c3 | `packages/cli-rs/crates/tui/tests/all/review_ms1.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e3e4bf7.1.c1 | `packages/cli-rs/crates/tui/tests/all/review_ms34.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e3e4bf7.1.c2 | `packages/cli-rs/crates/tui/tests/all/review_ms34.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e3e4bf7.1.c5 | `packages/cli-rs/crates/tui/tests/all/review_ms34.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e3e4bf7.1.c6 | `packages/cli-rs/crates/tui/tests/all/review_ms34.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e3e4bf7.1.c7 | `packages/cli-rs/crates/tui/tests/all/review_ms34.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e3e4bf7.1.c8 | `packages/cli-rs/crates/tui/tests/all/review_ms34.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0e3e4bf7.1.c9 | `packages/cli-rs/crates/tui/tests/all/review_ms34.rs` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-373456a7.1.c1 | `packages/cli-rs/crates/tui/tests/all/session_links.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-373456a7.1.c2 | `packages/cli-rs/crates/tui/tests/all/session_links.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-373456a7.1.c3 | `packages/cli-rs/crates/tui/tests/all/session_links.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-373456a7.1.c6 | `packages/cli-rs/crates/tui/tests/all/session_links.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-b404e4a1.1.c1 | `packages/cli-rs/crates/tui/tests/all/session_view.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-b404e4a1.1.c2 | `packages/cli-rs/crates/tui/tests/all/session_view.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-b404e4a1.1.c3 | `packages/cli-rs/crates/tui/tests/all/session_view.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-b404e4a1.1.c4 | `packages/cli-rs/crates/tui/tests/all/session_view.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-b404e4a1.1.c7 | `packages/cli-rs/crates/tui/tests/all/session_view.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c4c5382.1.c1 | `packages/cli-rs/crates/tui/tests/all/sessions.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c4c5382.1.c2 | `packages/cli-rs/crates/tui/tests/all/sessions.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c4c5382.1.c5 | `packages/cli-rs/crates/tui/tests/all/sessions.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c4c5382.1.c7 | `packages/cli-rs/crates/tui/tests/all/sessions.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c4c5382.1.c8 | `packages/cli-rs/crates/tui/tests/all/sessions.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c4c5382.1.c9 | `packages/cli-rs/crates/tui/tests/all/sessions.rs` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c4c5382.1.c10 | `packages/cli-rs/crates/tui/tests/all/sessions.rs` — case 10 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c4c5382.1.c11 | `packages/cli-rs/crates/tui/tests/all/sessions.rs` — case 11 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c4c5382.1.c12 | `packages/cli-rs/crates/tui/tests/all/sessions.rs` — case 12 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-1c4c5382.1.c13 | `packages/cli-rs/crates/tui/tests/all/sessions.rs` — case 13 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c1 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c2 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c3 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c4 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c6 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c7 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c8 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c10 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 10 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c11 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 11 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c13 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 13 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c14 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 14 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c15 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 15 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c16 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 16 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c17 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 17 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c18 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 18 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c19 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 19 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c20 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 20 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0b551222.1.c21 | `packages/cli-rs/crates/tui/tests/all/settings.rs` — case 21 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-2217f610.1.c1 | `packages/cli-rs/crates/tui/tests/all/shared_state.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-2217f610.1.c4 | `packages/cli-rs/crates/tui/tests/all/shared_state.rs` — case 4 | — | integration | port |  | migrated-desktop-composer::attachments_tests::each_session_keeps_its_own_draft_until_it_is_taken; migrated-desktop-composer::attachments_tests::a_blank_draft_replaces_and_clears_the_kept_one | unit | 4 | drafts are kept per session (targets pass); clearing on acknowledgement is in the composer view. Drafts are in memory only (S2-C3a ledger) | manual |
| NRS-2217f610.1.c6 | `packages/cli-rs/crates/tui/tests/all/shared_state.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-2217f610.1.c7 | `packages/cli-rs/crates/tui/tests/all/shared_state.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-2217f610.1.c8 | `packages/cli-rs/crates/tui/tests/all/shared_state.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-b9be22f7.2.c2 | `packages/cli-rs/crates/tui/tests/all/shell.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-20451061.1.c1 | `packages/cli-rs/crates/tui/tests/all/sidebar.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-20451061.1.c2 | `packages/cli-rs/crates/tui/tests/all/sidebar.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-20451061.1.c4 | `packages/cli-rs/crates/tui/tests/all/sidebar.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-20451061.1.c5 | `packages/cli-rs/crates/tui/tests/all/sidebar.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-20451061.1.c7 | `packages/cli-rs/crates/tui/tests/all/sidebar.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-20451061.1.c8 | `packages/cli-rs/crates/tui/tests/all/sidebar.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-8063545d.1.c3 | `packages/cli-rs/crates/tui/tests/all/system_commands.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-8063545d.1.c5 | `packages/cli-rs/crates/tui/tests/all/system_commands.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-8063545d.1.c6 | `packages/cli-rs/crates/tui/tests/all/system_commands.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-8063545d.1.c7 | `packages/cli-rs/crates/tui/tests/all/system_commands.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-fd6c9e46.1.c1 | `packages/cli-rs/crates/tui/tests/all/system.rs` — case 1 | — | integration | port |  |  | unit | 4 | no theme picker or preview; no themes page yet (tour 13c) | ledger |
| NRS-fd6c9e46.1.c2 | `packages/cli-rs/crates/tui/tests/all/system.rs` — case 2 | — | integration | port |  |  | unit | 4 | no theme picker or preview; no themes page yet (tour 13c) | ledger |
| NRS-fd6c9e46.1.c3 | `packages/cli-rs/crates/tui/tests/all/system.rs` — case 3 | — | integration | port |  |  | unit | 4 | no theme picker or preview; no themes page yet (tour 13c) | ledger |
| NRS-fd6c9e46.1.c11 | `packages/cli-rs/crates/tui/tests/all/system.rs` — case 11 | — | integration | port |  |  | unit | 4 | no theme picker or preview; no themes page yet (tour 13c) | ledger |
| NRS-fd6c9e46.1.c12 | `packages/cli-rs/crates/tui/tests/all/system.rs` — case 12 | — | integration | port |  |  | unit | 4 | no theme picker or preview; no themes page yet (tour 13c) | ledger |
| NRS-060cf578.1.c1 | `packages/cli-rs/crates/tui/tests/all/tools.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-060cf578.1.c2 | `packages/cli-rs/crates/tui/tests/all/tools.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-060cf578.1.c3 | `packages/cli-rs/crates/tui/tests/all/tools.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-060cf578.1.c4 | `packages/cli-rs/crates/tui/tests/all/tools.rs` — case 4 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-060cf578.1.c7 | `packages/cli-rs/crates/tui/tests/all/tools.rs` — case 7 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-060cf578.1.c8 | `packages/cli-rs/crates/tui/tests/all/tools.rs` — case 8 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-060cf578.1.c9 | `packages/cli-rs/crates/tui/tests/all/tools.rs` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-060cf578.1.c10 | `packages/cli-rs/crates/tui/tests/all/tools.rs` — case 10 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-060cf578.1.c11 | `packages/cli-rs/crates/tui/tests/all/tools.rs` — case 11 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-060cf578.1.c13 | `packages/cli-rs/crates/tui/tests/all/tools.rs` — case 13 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-060cf578.1.c15 | `packages/cli-rs/crates/tui/tests/all/tools.rs` — case 15 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-060cf578.1.c16 | `packages/cli-rs/crates/tui/tests/all/tools.rs` — case 16 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-060cf578.1.c19 | `packages/cli-rs/crates/tui/tests/all/tools.rs` — case 19 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0dd6467f.1.c1 | `packages/cli-rs/crates/tui/tests/all/transcript.rs` — case 1 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0dd6467f.1.c2 | `packages/cli-rs/crates/tui/tests/all/transcript.rs` — case 2 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0dd6467f.1.c3 | `packages/cli-rs/crates/tui/tests/all/transcript.rs` — case 3 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0dd6467f.1.c5 | `packages/cli-rs/crates/tui/tests/all/transcript.rs` — case 5 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0dd6467f.1.c6 | `packages/cli-rs/crates/tui/tests/all/transcript.rs` — case 6 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0dd6467f.1.c9 | `packages/cli-rs/crates/tui/tests/all/transcript.rs` — case 9 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0dd6467f.1.c12 | `packages/cli-rs/crates/tui/tests/all/transcript.rs` — case 12 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0dd6467f.1.c13 | `packages/cli-rs/crates/tui/tests/all/transcript.rs` — case 13 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0dd6467f.1.c17 | `packages/cli-rs/crates/tui/tests/all/transcript.rs` — case 17 | — | integration | port |  |  | unit | 4 |  | manual |
| NRS-0dd6467f.2.c10 | `packages/cli-rs/crates/tui/tests/all/transcript.rs` — case 10 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| NRS-0dd6467f.2.c11 | `packages/cli-rs/crates/tui/tests/all/transcript.rs` — case 11 | — | integration | port |  |  | display | 4 | tour state 46 (manual walk) | tour |
| NRS-07c9e16f.2.c5 | `packages/cli-rs/crates/tui/tests/all/worktrees.rs` — case 5 | — | integration | not-applicable | no-feature: pinned sessions and the quick switcher |  | - | - |  |  |
| NRS-cf670ad2.c1 | `packages/cli-rs/crates/ui/src/fuzzy.rs` — case 1 | — | unit | port |  | migrated-desktop-composer::selection_tests::a_search_ignores_accents | unit | 4 | ignored test: search does not fold accents (pickers/search.rs matches) | ledger |
| NRS-cf670ad2.c2 | `packages/cli-rs/crates/ui/src/fuzzy.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-282eb20b.1.c2 | `packages/cli-rs/crates/ui/src/grammars/mod.rs` — case 2 | — | unit | not-applicable | reference-internal: grammar registry of the terminal highlighter (gpui-kit owns highlighting) |  | - | - |  |  |
| NRS-282eb20b.1.c3 | `packages/cli-rs/crates/ui/src/grammars/mod.rs` — case 3 | — | unit | not-applicable | reference-internal: grammar registry of the terminal highlighter (gpui-kit owns highlighting) |  | - | - |  |  |
| NRS-282eb20b.1.c4 | `packages/cli-rs/crates/ui/src/grammars/mod.rs` — case 4 | — | unit | not-applicable | reference-internal: grammar registry of the terminal highlighter (gpui-kit owns highlighting) |  | - | - |  |  |
| NRS-282eb20b.1.c5 | `packages/cli-rs/crates/ui/src/grammars/mod.rs` — case 5 | — | unit | not-applicable | reference-internal: grammar registry of the terminal highlighter (gpui-kit owns highlighting) |  | - | - |  |  |
| NRS-282eb20b.1.c6 | `packages/cli-rs/crates/ui/src/grammars/mod.rs` — case 6 | — | unit | not-applicable | reference-internal: grammar registry of the terminal highlighter (gpui-kit owns highlighting) |  | - | - |  |  |
| NRS-d4f9dd53.2.c3 | `packages/cli-rs/crates/ui/src/lib.rs` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-8f611e06.c1 | `packages/cli-rs/crates/ui/src/locale.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-ce5e8cc8.c1 | `packages/cli-rs/crates/ui/src/open.rs` — case 1 | — | unit | port |  |  | unit | 4 | nothing filters link schemes before opening (same as S2-C3a) | ledger |
| NRS-ce5e8cc8.c2 | `packages/cli-rs/crates/ui/src/open.rs` — case 2 | — | unit | port |  |  | unit | 4 | nothing filters link schemes before opening (same as S2-C3a) | ledger |
| NRS-ce5e8cc8.c3 | `packages/cli-rs/crates/ui/src/open.rs` — case 3 | — | unit | port |  |  | unit | 4 | nothing filters link schemes before opening (same as S2-C3a) | ledger |
| NRS-ce5e8cc8.c4 | `packages/cli-rs/crates/ui/src/open.rs` — case 4 | — | unit | port |  |  | unit | 4 | nothing filters link schemes before opening (same as S2-C3a) | ledger |
| NRS-cec6c857.c1 | `packages/cli-rs/crates/ui/src/prompt_input/attach.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-cec6c857.c2 | `packages/cli-rs/crates/ui/src/prompt_input/attach.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-cec6c857.c3 | `packages/cli-rs/crates/ui/src/prompt_input/attach.rs` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-473f27df.1.c1 | `packages/cli-rs/crates/ui/src/prompt_input/parse.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-473f27df.1.c3 | `packages/cli-rs/crates/ui/src/prompt_input/parse.rs` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bcd06f97.c1 | `packages/cli-rs/crates/ui/src/prompt_input/paste.rs` — case 1 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-7e4bb053.1.c1 | `packages/cli-rs/crates/ui/src/theme/state.rs` — case 1 | — | unit | port |  |  | unit | 4 | no theme choice beyond the scheme; no themes page yet (tour 13c) | ledger |
| NRS-7e4bb053.1.c4 | `packages/cli-rs/crates/ui/src/theme/state.rs` — case 4 | — | unit | port |  |  | unit | 4 | no theme choice beyond the scheme; no themes page yet (tour 13c) | ledger |
| NRS-7e4bb053.1.c5 | `packages/cli-rs/crates/ui/src/theme/state.rs` — case 5 | — | unit | port |  |  | unit | 4 | no theme choice beyond the scheme; no themes page yet (tour 13c) | ledger |
| NRS-7e4bb053.1.c10 | `packages/cli-rs/crates/ui/src/theme/state.rs` — case 10 | — | unit | port |  |  | unit | 4 | no theme choice beyond the scheme; no themes page yet (tour 13c) | ledger |
| NRS-282ec308.3.c15 | `packages/cli-rs/crates/ui/tests/all/content.rs` — case 15 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.1.c9 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 9 | — | snapshot | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.1.c16 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 16 | — | snapshot | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.1.c20 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 20 | — | snapshot | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.1.c21 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 21 | — | snapshot | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.1.c30 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 30 | — | snapshot | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.2.c2 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 2 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.2.c3 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 3 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.2.c4 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 4 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.2.c5 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 5 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.2.c6 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 6 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.2.c7 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 7 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.2.c8 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 8 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.2.c11 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 11 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.2.c12 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 12 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.2.c13 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 13 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.2.c22 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 22 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.2.c26 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 26 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.2.c27 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 27 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-bf6bd230.2.c29 | `packages/cli-rs/crates/ui/tests/all/dialogs.rs` — case 29 | — | unit | port |  |  | unit | 4 |  | manual |
| NRS-2b6a89dd.c1 | `packages/cli-rs/crates/ui/tests/all/tool_info_oracle.rs` — case 1 | — | snapshot | port |  |  | unit | 4 |  | manual |
| NRS-2b6a89dd.c2 | `packages/cli-rs/crates/ui/tests/all/tool_info_oracle.rs` — case 2 | — | snapshot | port |  |  | unit | 4 |  | manual |
| NRS-2b6a89dd.c3 | `packages/cli-rs/crates/ui/tests/all/tool_info_oracle.rs` — case 3 | — | snapshot | port |  |  | unit | 4 |  | manual |
