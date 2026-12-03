// One test binary for the phone: the shell, every screen in its states at
// Compact (and Regular where the layout differs), the bindings from the
// client's snapshots, time in words, and the flows against core's scripted
// instance.
#![cfg(test)]

mod approvals_tests;
mod bind_tests;
mod cadence_tests;
mod chat_tests;
mod clock_tests;
mod dictation_tests;
mod drawer_tests;
mod flows;
mod follow_tests;
mod home_tests;
mod inbox_tests;
mod knowledge_tests;
mod lapse_tests;
mod library_flows;
mod library_tests;
mod look_tests;
mod motion_tests;
mod overlay_tests;
mod pictures;
mod registry_tests;
mod remote_join_tests;
mod remote_tests;
mod runs_tests;
mod scenes;
mod schedule_detail_tests;
mod schedules_tests;
mod session_flows;
mod shell_tests;
mod signin_tests;
mod support;
mod title_tests;
mod transcript_tests;
