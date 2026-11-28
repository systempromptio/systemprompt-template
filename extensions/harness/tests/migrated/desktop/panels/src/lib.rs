//! Panels and shared view pieces of the desktop shell (changes, details and
//! file panels, transcript markdown, theme tokens, path display), migrated case
//! by case from the reference suite: batch 4, panels lane. Each test states one
//! behaviour in the harness's own terms; the link from a test to the case it
//! carries lives in `cases.md` beside this crate, never in the test itself.

// What a test returns, so a failed step is reported through `?`.
#[cfg(test)]
type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[cfg(test)]
mod changes_tests;
#[cfg(test)]
mod markdown_tests;
#[cfg(test)]
mod mcp_tests;
#[cfg(test)]
mod paths_tests;
#[cfg(test)]
mod picker_list_tests;
#[cfg(test)]
mod theme_tests;
