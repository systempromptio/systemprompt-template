//! The embedded web view.
//!
//! A sandboxed system web view (`WebView2`, `WKWebView`,
//! `WebKitGTK`) shown in a rectangle of a Rune window, for the Drive's HTML
//! documents and live pages, the one surface `DynWork`'s port cannot draw
//! natively (dynwork/RUNE.md, "What Rune lacks").
//!
//! [`policy`] decides what a page may do, [`report`] reads what its observer
//! says, and [`pane`] is the plain-data contract between the app and the
//! pane: requests in, reports out, each report checked against the frame it
//! names.

pub mod pane;
pub mod policy;
pub mod report;

#[cfg(test)]
mod tests;
