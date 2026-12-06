//! The embedded web view.
//!
//! A sandboxed system web view (`WebView2`, `WKWebView`,
//! `WebKitGTK`) shown in a rectangle of a Rune window, for the Drive's HTML
//! documents and live pages, the one surface `DynWork`'s port cannot draw
//! natively (dynwork/RUNE.md, "What Rune lacks").
//!
//! [`policy`] decides what a page may do, [`observer`] is the script each
//! page runs in (reports, block numbers, marks, the scroll restored),
//! [`report`] reads what it says, [`window`] holds the window's panes, [`pane`]
//! is the plain-data contract between the app and the pane, and [`driver`] is
//! the host loop's side: a [`driver::PaneDriver`] shows the views (over wry
//! behind the `webview` feature) and a [`driver::PaneHost`] turns requests into
//! its calls and its events into reports.

pub mod driver;
pub mod marker;
pub mod observer;
pub mod pane;
pub mod policy;
pub mod report;
pub mod slot;
pub mod window;
#[cfg(feature = "webview")]
pub mod wry_driver;

#[cfg(test)]
mod driver_tests;
#[cfg(test)]
pub(crate) mod fake;
#[cfg(test)]
mod observer_tests;
#[cfg(test)]
mod slot_tests;
#[cfg(test)]
mod tests;
