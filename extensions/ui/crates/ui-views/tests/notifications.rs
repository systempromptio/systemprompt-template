// One test binary for notifications: the inbox in each state at every size,
// brand and scheme, the day groups and unread markers, toasts in a live
// region, the keyboard path and the motion of opening a notice.

mod notifications_host;
mod notifications_motion;
mod notifications_states;
#[allow(
    dead_code,
    reason = "shared with the other view test binaries, which use the rest"
)]
mod views_support;
