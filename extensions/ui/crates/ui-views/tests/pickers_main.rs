// One test binary for the pickers, so the shared host compiles and links
// once: each part's tests live in their own pickers_*.rs file.

mod dp;
mod pickers_keys;
mod pickers_motion;
mod pickers_states;
