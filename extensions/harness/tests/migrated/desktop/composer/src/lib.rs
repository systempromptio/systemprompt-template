//! Composer and client views of the desktop shell (attachments and drafts,
//! the completion lists, list selection, diffs, the text of tool rows and the
//! compact figures), migrated case by case from the reference suite: batch 4,
//! the composer lane, which carries the terminal and native-client rows. Each
//! test states one behaviour in the harness's own terms; the link from a test
//! to the case it carries lives in `cases.md` beside this crate, never in the
//! test itself. A test marked `#[ignore = "parity ledger: …"]` asserts the
//! reference behaviour where the harness differs.

// What a test or a fixture returns, so a failed step is reported through `?`.
#[cfg(test)]
type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

// One clock for every id the tests mint, so ids a test compares are ordered.
#[cfg(test)]
static IDS: systemprompt_engine::store::IdClock = systemprompt_engine::store::IdClock::new();

#[cfg(test)]
mod app_shell;
#[cfg(test)]
mod attachments_tests;
#[cfg(test)]
mod client_shell;
#[cfg(test)]
mod completion_tests;
#[cfg(test)]
mod composer_state_tests;
#[cfg(test)]
mod diff_tests;
#[cfg(test)]
mod diff_view;
#[cfg(test)]
mod dock_forms;
#[cfg(test)]
mod figures_tests;
#[cfg(test)]
mod picker_state_tests;
#[cfg(test)]
mod selection_tests;
#[cfg(test)]
mod session_nav;
#[cfg(test)]
mod store_state;
#[cfg(test)]
mod stream_feed;
#[cfg(test)]
mod tool_text_tests;
#[cfg(test)]
mod transcript_client;
#[cfg(test)]
mod transcript_rows;
