//! The frame policy of the Drive viewer (dynwork `drive/frames.ts`): which
//! frames are the viewer's, where they may navigate, whether a page's scripts
//! run, and the bounds every report is held to.

pub const FRAME_NAME: &str = "dynwork-drive-frame";

pub const MAX_MARKS: usize = 100;

pub const FARTHEST: i64 = 1_000_000;

pub const MAX_BLOCKS: i64 = 100_000;

pub const MAX_QUOTE: usize = 500;

pub const MAX_ID: usize = 256;

pub const LONGEST_REPORT: usize = 32 * 1024;

pub const LONGEST_FRAME_MESSAGE: usize = 64 * 1024;

pub const LARGEST_DOCUMENT: usize = 64 * 1024 * 1024;

/// Whether a page's own scripts run (`DynWork`'s D5: the instance decides).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scripts {
    Blocked,
    Allowed,
}

pub fn is_viewer(frame: &str) -> bool {
    frame == FRAME_NAME
        || frame
            .strip_prefix(FRAME_NAME)
            .is_some_and(|rest| rest.starts_with(':'))
}

pub fn allows(name: &str, known: bool, url: &str, same_document: bool) -> bool {
    if !is_viewer(name) && !known {
        return true;
    }
    same_document || url == "about:srcdoc" || url == "about:blank"
}

pub fn reading(tops: &[f64], height: f64) -> Option<usize> {
    if tops.is_empty() {
        return None;
    }
    Some(
        tops.iter()
            .rposition(|top| *top <= height / 3.0)
            .unwrap_or(0),
    )
}

pub fn content_security_policy(scripts: Scripts) -> String {
    let script = match scripts {
        Scripts::Blocked => "script-src 'none'",
        Scripts::Allowed => "script-src 'unsafe-inline'",
    };
    format!(
        "default-src 'none'; {script}; style-src 'unsafe-inline'; img-src data:; font-src data:; \
         media-src data:; connect-src 'none'; frame-src 'none'; form-action 'none'; base-uri 'none'"
    )
}

pub const fn loadable(html: &str) -> bool {
    !html.is_empty() && html.len() <= LARGEST_DOCUMENT
}

pub fn within(value: f64) -> i64 {
    if value.is_nan() {
        return 0;
    }
    (value.round() as i64).clamp(-FARTHEST, FARTHEST)
}
