// One test binary for the docks, so the shared host compiles and links
// once: each part's tests live in their own docks_*.rs file.

mod docks_keys;
mod docks_motion;
mod docks_states;
mod dp;
#[path = "dp/requests.rs"]
mod requests;
