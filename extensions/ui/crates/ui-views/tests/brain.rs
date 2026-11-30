// One test binary for the Brain page: every state at every size, brand and
// scheme, the one-key decisions with their haptics, and the motion.

mod brain_design;
mod brain_host;
mod brain_keys;
mod brain_motion;
mod brain_states;
#[allow(
    dead_code,
    reason = "shared with the Drive test binary, which uses the rest"
)]
mod library_support;
