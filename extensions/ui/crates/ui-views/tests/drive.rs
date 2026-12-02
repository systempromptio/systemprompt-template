// One test binary for the Drive page: every state at every size, brand
// and scheme, the tree by keyboard, the 5,000-row scroll
// and the tree's stillness outside the folder disclosure.

mod drive_design;
mod drive_host;
mod drive_keys;
mod drive_pane;
mod drive_scroll;
mod drive_states;
#[expect(
    dead_code,
    reason = "shared with the other view test binaries, which use the rest"
)]
mod views_support;
