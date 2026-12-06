//! What a viewer frame's observer may report (dynwork `drive/watch.ts`):
//! parsed strictly from its JSON, each value bounded, anything else dropped.

use serde::Deserialize;

use super::policy::{
    FARTHEST, LONGEST_FRAME_MESSAGE, LONGEST_REPORT, MAX_BLOCKS, MAX_ID, MAX_MARKS, MAX_QUOTE,
};

/// A mark's id and where it sits from the top of the visible area.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mark {
    pub id: String,
    pub top: i64,
}

/// A rectangle of whole pixels in the frame's visible area.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PickRect {
    pub left: i64,
    pub top: i64,
    pub width: i64,
    pub height: i64,
}

/// One report of a frame.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Report {
    Heading {
        id: String,
    },
    Mark {
        id: String,
    },
    Marks {
        items: Vec<Mark>,
    },
    Scroll {
        x: i64,
        y: i64,
    },
    Press {},
    Escape {},
    Pick {
        block: i64,
        #[serde(default)]
        quote: Option<String>,
        rect: PickRect,
    },
}

fn id_ok(id: &str) -> bool {
    !id.is_empty() && id.chars().count() <= MAX_ID
}

fn px_ok(value: i64) -> bool {
    (-FARTHEST..=FARTHEST).contains(&value)
}

fn size_ok(value: i64) -> bool {
    (0..=FARTHEST).contains(&value)
}

fn valid(report: &Report) -> bool {
    match report {
        Report::Heading { id } | Report::Mark { id } => id_ok(id),
        Report::Marks { items } => {
            items.len() <= MAX_MARKS && items.iter().all(|mark| id_ok(&mark.id) && px_ok(mark.top))
        },
        Report::Scroll { x, y } => px_ok(*x) && px_ok(*y),
        Report::Press {} | Report::Escape {} => true,
        Report::Pick { block, quote, rect } => {
            (0..=MAX_BLOCKS).contains(block)
                && quote
                    .as_deref()
                    .is_none_or(|q| !q.is_empty() && q.encode_utf16().count() <= MAX_QUOTE)
                && px_ok(rect.left)
                && px_ok(rect.top)
                && size_ok(rect.width)
                && size_ok(rect.height)
        },
    }
}

// Why: a live page's own messages (JSON-RPC, or the page runtime's
// governance-live/1) go to the live frame's router as sent; only their
// dialect is read here.
#[derive(Deserialize)]
struct Dialect {
    #[serde(default)]
    jsonrpc: Option<String>,
    #[serde(default)]
    governance: Option<String>,
}

pub fn is_frame_message(payload: &str) -> bool {
    payload.len() <= LONGEST_FRAME_MESSAGE
        && serde_json::from_str::<Dialect>(payload)
            .is_ok_and(|d| d.jsonrpc.is_some() || d.governance.is_some())
}

pub fn parse(payload: &str) -> Option<Report> {
    if payload.len() > LONGEST_REPORT {
        return None;
    }
    serde_json::from_str::<Report>(payload).ok().filter(valid)
}
