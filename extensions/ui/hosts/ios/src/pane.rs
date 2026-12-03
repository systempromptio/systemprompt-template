//! The web pane the Swift shell lays over the Drive's page slot: which
//! rendered page it shows, the document handed to the web view, and where
//! the slot is.
//!
//! The document is the instance's page with its content security policy
//! (or [`DEFAULT_POLICY`] when the instance sent none) placed ahead of
//! everything that could load: a web view given a string takes no response
//! headers, so the policy travels as the document's first `meta`. The shell
//! runs no script in the pane and gives it no bridge.

use systemprompt_ui_phone::state::drive_device::PagePane;

// Why: nothing but what the page carries inline: no script, no network.
pub const DEFAULT_POLICY: &str = "default-src 'none'; script-src 'none'; style-src \
                                  'unsafe-inline'; img-src data:; font-src data:; media-src \
                                  data:; connect-src 'none'; frame-src 'none'; form-action \
                                  'none'; base-uri 'none'";

const VIEWPORT: &str = r#"<meta name="viewport" content="width=device-width, initial-scale=1">"#;

fn attribute(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn opens(rest: &str, tag: &str) -> bool {
    let bytes = rest.as_bytes();
    let named = bytes
        .get(..tag.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(tag.as_bytes()));
    named
        && bytes
            .get(tag.len())
            .is_some_and(|next| *next == b'>' || next.is_ascii_whitespace())
}

fn after(rest: &str, end: &str) -> Option<usize> {
    rest.find(end).map(|at| at + end.len())
}

// Why: where the policy goes: past the doctype, comments and the opening
// `html` and `head` tags, and ahead of the first thing that is none of
// those, so no element stands before the policy that governs it.
fn policy_slot(html: &str) -> usize {
    let mut at = 0;
    loop {
        let rest = &html[at..];
        let trimmed = rest.trim_start();
        at += rest.len() - trimmed.len();
        let step = if trimmed.starts_with("<!--") {
            after(trimmed, "-->")
        } else if trimmed.starts_with("<!") || opens(trimmed, "<html") {
            after(trimmed, ">")
        } else if opens(trimmed, "<head") {
            return at + after(trimmed, ">").unwrap_or(0);
        } else {
            None
        };
        match step {
            Some(step) => at += step,
            None => return at,
        }
    }
}

#[must_use]
pub fn document(html: &str, policy: Option<&str>) -> String {
    let policy = attribute(policy.unwrap_or(DEFAULT_POLICY));
    let meta = format!(r#"<meta http-equiv="Content-Security-Policy" content="{policy}">"#);
    let (head, body) = html.split_at(policy_slot(html));
    [head, &meta, VIEWPORT, body].concat()
}

#[derive(Debug)]
struct Held {
    html: String,
    policy: Option<String>,
    // Why: a number per page shown, so the shell loads a page once.
    document: u64,
    covered: bool,
}

/// What the shell does with its web pane after a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PaneView {
    Absent,
    // Why: the page is kept loaded while something stands over its slot.
    Hidden {
        document: u64,
    },
    Shown {
        document: u64,
        frame: [f32; 4],
        opacity: f32,
    },
}

/// The page the pane holds, followed from the phone's state each frame.
#[derive(Debug, Default)]
pub struct Pane {
    held: Option<Held>,
    issued: u64,
}

impl Pane {
    pub fn follow(&mut self, page: Option<PagePane<'_>>) {
        let Some(page) = page else {
            self.held = None;
            return;
        };
        let same = |held: &Held| held.html == page.html && held.policy.as_deref() == page.policy;
        if let Some(held) = self.held.as_mut().filter(|held| same(held)) {
            held.covered = page.covered;
            return;
        }
        self.issued += 1;
        self.held = Some(Held {
            html: page.html.to_owned(),
            policy: page.policy.map(str::to_owned),
            document: self.issued,
            covered: page.covered,
        });
    }

    // Why: `slot` is the page slot's drawn rectangle and opacity as of the
    // last frame; a page whose slot is not drawn yet stays hidden.
    #[must_use]
    pub fn view(&self, slot: Option<([f32; 4], f32)>) -> PaneView {
        let Some(held) = &self.held else {
            return PaneView::Absent;
        };
        let document = held.document;
        match slot.filter(|_| !held.covered) {
            Some((frame, opacity)) => PaneView::Shown {
                document,
                frame,
                opacity,
            },
            None => PaneView::Hidden { document },
        }
    }

    #[must_use]
    pub fn document(&self) -> Option<String> {
        self.held
            .as_ref()
            .map(|held| document(&held.html, held.policy.as_deref()))
    }
}
