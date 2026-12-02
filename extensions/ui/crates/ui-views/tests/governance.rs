// One test binary for the governance views: the live line in every sync
// state, the inspector detail in each of its states at every size, brand
// and scheme, a denial's way to ask for access, and an unadmitted instance.

mod governance_host;
mod governance_states;
#[expect(
    dead_code,
    reason = "shared with the other view test binaries, which use the rest"
)]
mod views_support;
