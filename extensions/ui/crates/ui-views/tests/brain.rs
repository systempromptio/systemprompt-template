// One test binary for the Brain page: every state at every size, brand and
// scheme, the one-key decisions with their haptics.

mod brain_design;
mod brain_host;
mod brain_keys;
mod brain_rows;
mod brain_states;
#[expect(
    dead_code,
    reason = "shared with the other view test binaries, which use the rest"
)]
mod views_support;
