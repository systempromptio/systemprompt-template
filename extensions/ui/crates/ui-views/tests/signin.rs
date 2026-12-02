// One test binary for the sign-in flow: its host, its states at every size
// and brand, its keyboard path.

mod signin_host;
mod signin_key_trust;
mod signin_keys;
mod signin_splash;
mod signin_stages;
mod signin_states;
#[expect(
    dead_code,
    reason = "shared with the other view test binaries, which use the rest"
)]
mod views_support;
