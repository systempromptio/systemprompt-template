//! Tests for the shell extension contract of systemprompt-harness-shared and
//! the desktop entry, application menu and bundle plist of
//! systemprompt-harness-shell, through the public API.

// What a test or a fixture returns, so a failed step is reported through `?`.
#[cfg(test)]
type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[cfg(test)]
mod desktop_entry_tests;
#[cfg(test)]
mod discovery_tests;
#[cfg(test)]
mod info_plist_tests;
#[cfg(test)]
mod menu_tests;
#[cfg(test)]
mod registration_tests;
#[cfg(test)]
mod single_instance_tests;
