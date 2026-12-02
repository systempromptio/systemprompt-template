//! The dock frame: a request in the composer's place, alone, in a queue
//! with its body expanded, and with its answer in flight.

use systemprompt_ui_components::dock_frame::{
    DockFrame, FrameAction, FrameActionKind, FrameExpand, FrameQueue, KeyHint,
};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, text};

use crate::story::{Gallery, Story, page};

const fn ignore(_: &mut Gallery) {}

fn body(t: &Tokens) -> El {
    text("Read .env in the project root".to_owned())
        .key("frame-copy")
        .font(t.kit.ty.ui)
        .color(t.kit.c.text_base)
        .wrap()
        .w_full()
}

fn frame(t: &Tokens, queued: bool, busy: bool) -> El {
    let actions = [
        FrameAction::new("once", "Allow once")
            .kind(FrameActionKind::Primary)
            .keys("Enter")
            .busy(busy)
            .on_press(ignore),
        FrameAction::new("always", "Always allow")
            .keys("A")
            .disabled(busy)
            .on_press(ignore),
        FrameAction::new("deny", "Deny")
            .kind(FrameActionKind::Quiet)
            .keys("D")
            .disabled(busy)
            .on_press(ignore),
    ];
    let hints = [
        KeyHint {
            keys: "Enter",
            does: "Allow once".to_owned(),
        },
        KeyHint {
            keys: "D",
            does: "Deny".to_owned(),
        },
    ];
    let mut f = DockFrame::new("frame-request", "Permission required")
        .announce("Approval needed: Read .env", LiveRegion::Assertive)
        .child(body(t))
        .actions(actions)
        .hints(hints)
        .size_class(SizeClass::Regular)
        .busy(busy)
        .cap(t.layout.row_tall * 6.0);
    if queued {
        f = f
            .queue(FrameQueue {
                at: 1,
                of: 3,
                words: "1 of 3".to_owned(),
                previous: FrameAction::new("previous", "Previous")
                    .kind(FrameActionKind::Quiet)
                    .on_press(ignore),
                next: FrameAction::new("next", "Next")
                    .kind(FrameActionKind::Quiet)
                    .on_press(ignore),
            })
            .expand(FrameExpand {
                expanded: true,
                toggle: FrameAction::new("expand", "Show less")
                    .kind(FrameActionKind::Quiet)
                    .on_press(ignore),
            });
    }
    page(t, f.build(t))
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "dock-frame/default",
        "Dock frame",
        "dock-frame",
        "A request in the composer's place with one primary action.",
        |t, _| frame(t, false, false)
    ),
    story!(
        "dock-frame/queue",
        "Dock frame, queued and expanded",
        "dock-frame",
        "The first of three requests, its body expanded past the cap.",
        |t, _| frame(t, true, false)
    ),
    story!(
        "dock-frame/busy",
        "Dock frame, in flight",
        "dock-frame",
        "An answer in flight: the primary is busy and the rest wait.",
        |t, _| frame(t, false, true)
    ),
];
