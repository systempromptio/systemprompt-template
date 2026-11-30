// One test binary for the composer views: each part's tests live in their
// own composer_*.rs file and share the session host with the transcript's.

mod composer_keys;
mod composer_motion;
mod composer_states;
// Why: the shared host and fixture serve the transcript binary too; this one
// uses only part of them.
#[allow(
    dead_code,
    reason = "shared with the transcript test binary, which uses the rest"
)]
mod conv;
