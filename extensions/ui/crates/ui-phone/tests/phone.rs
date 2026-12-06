// One test binary for the phone: the shell, every screen in its states at
// Compact (and Regular where the layout differs), the bindings from the
// client's snapshots, time in words, and the flows against core's scripted
// instance.
#![cfg(test)]

mod approvals_tests;
mod artifact_bind_tests;
mod artifact_live_tests;
mod artifact_look;
mod artifact_reads_tests;
mod artifact_scene;
mod artifact_tests;
mod bind_tests;
mod brain_flows;
mod brain_tests;
mod chat_flows;
mod chat_tests;
mod clock_tests;
mod device_tests;
mod dictation_tests;
mod drawer_tests;
mod drive_flows;
mod drive_tests;
mod flows;
mod follow_tests;
mod governance_flows;
mod governance_tests;
mod home_tests;
mod inbox_tests;
mod lapse_tests;
mod look_tests;
mod motion_tests;
mod overlay_tests;
mod pictures;
mod registry_tests;
mod remote_join_tests;
mod remote_tests;
mod runs_tests;
mod scenes;
mod scheduled_edit_tests;
mod scheduled_tests;
mod session_actions_tests;
mod session_flows;
mod shell_tests;
mod signin_tests;
mod support;
mod title_tests;
mod titles_tests;
mod transcript_tests;
mod words_tests;
