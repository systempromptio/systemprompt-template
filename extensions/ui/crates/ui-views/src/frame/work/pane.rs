//! The working pane's frame: the body the caller draws for the subject,
//! on the window's material, with a document's or an artifact's body tinted
//! as content. The pane's controls (Back and Forward through its history,
//! "Ask about this" when the subject binds the conversation, and Close) are
//! built here for the header's pane layer, which places them; the pane has
//! no header row of its own; at Compact, where the header has no pane
//! layer, they sit in a row at the top of the pushed page. An empty pane says
//! what it is for and offers each destination the host admits, each opening it
//! here.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, col, el, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::{glyphs, surface};

use super::super::titlebar::{control_size, sized};
use super::super::{SizeClass, hit_target};
use super::{DestinationView, WorkDispatch, WorkIntent, WorkPane, WorkSubject, strings};

/// The destinations the pane opens, in the order the pane offers them.
pub const PANE_DESTINATIONS: [DestinationView; 4] = [
    DestinationView::Drive,
    DestinationView::Brain,
    DestinationView::Governance,
    DestinationView::Inbox,
];

struct Control {
    key: &'static str,
    glyph: &'static Icon,
    label: &'static str,
    enabled: bool,
    intent: WorkIntent,
}

fn control<S: 'static>(t: &Tokens, c: Control, size: SizeClass, send: WorkDispatch<S>) -> El {
    let intent = c.intent;
    let button = IconButtonProps::new(c.key, c.glyph, c.label)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .disabled(!c.enabled)
        .view(t, move |state: &mut S| send(state, intent.clone()));
    sized(button, t, size)
}

#[must_use]
pub fn back_control<S: 'static>(
    t: &Tokens,
    pane: &WorkPane,
    size: SizeClass,
    send: WorkDispatch<S>,
) -> El {
    let back = Control {
        key: "work-back",
        glyph: &glyphs::CHEVRON_LEFT,
        label: strings::BACK,
        enabled: pane.can_back(),
        intent: WorkIntent::Back,
    };
    control(t, back, size, send)
}

#[must_use]
pub fn forward_control<S: 'static>(
    t: &Tokens,
    pane: &WorkPane,
    size: SizeClass,
    send: WorkDispatch<S>,
) -> El {
    let forward = Control {
        key: "work-forward",
        glyph: &systemprompt_ui_components::grouped::glyphs::CHEVRON_RIGHT,
        label: strings::FORWARD,
        enabled: pane.can_forward(),
        intent: WorkIntent::Forward,
    };
    control(t, forward, size, send)
}

#[must_use]
pub fn close_control<S: 'static>(t: &Tokens, size: SizeClass, send: WorkDispatch<S>) -> El {
    let close = Control {
        key: "work-close",
        glyph: &kit_glyphs::CLOSE,
        label: strings::CLOSE_PANE,
        enabled: true,
        intent: WorkIntent::Close,
    };
    control(t, close, size, send)
}

// Why: offered only while the subject shown binds the conversation.
#[must_use]
pub fn ask_control<S: 'static>(t: &Tokens, pane: &WorkPane, send: WorkDispatch<S>) -> Option<El> {
    pane.current().filter(|subject| subject.binds()).map(|_| {
        ButtonProps::new("work-ask", strings::ASK_ABOUT)
            .kind(ButtonKind::Ghost)
            .size(ButtonSize::Small)
            .view(t, move |state: &mut S| send(state, WorkIntent::AskAbout))
    })
}

const fn action_key(view: DestinationView) -> &'static str {
    match view {
        DestinationView::Drive => "work-empty-drive",
        DestinationView::Brain => "work-empty-brain",
        DestinationView::Governance => "work-empty-governance",
        DestinationView::Inbox => "work-empty-inbox",
    }
}

fn empty<S: 'static>(
    t: &Tokens,
    offered: &[DestinationView],
    size: SizeClass,
    send: WorkDispatch<S>,
) -> El {
    let s = &t.layout.space;
    let actions = offered.iter().copied().map(|view| {
        ButtonProps::new(action_key(view), strings::open_in_pane(view.name()))
            .kind(ButtonKind::Secondary)
            .size(ButtonSize::Small)
            .view(t, move |state: &mut S| {
                send(state, WorkIntent::Open(WorkSubject::Destination(view)));
            })
            .min_h(hit_target(t, size))
    });
    col()
        .key("work-empty-state")
        .w_full()
        .pt(s.md)
        .gap(s.sm)
        .child(EmptyState::new("work-empty", strings::EMPTY).build(t))
        .child(
            col()
                .key("work-empty-actions")
                .role("list")
                .label(strings::OPEN_IN_PANE)
                .w_full()
                .px(s.md)
                .gap(s.xs)
                .focus_group()
                .children(actions),
        )
}

fn compact_controls<S: 'static>(
    t: &Tokens,
    pane: &WorkPane,
    size: SizeClass,
    send: WorkDispatch<S>,
) -> El {
    let s = &t.layout.space;
    row()
        .key("pane-controls")
        .w_full()
        .px(s.xs)
        .gap(s.xs)
        .center_y()
        .child(back_control(t, pane, size, send))
        .child(forward_control(t, pane, size, send))
        .child(el().grow(1.0).a11y_hidden())
        .children(ask_control(t, pane, send).map(|ask| ask.min_h(hit_target(t, size))))
        .child(close_control(t, size, send))
}

// Why: as [`work_pane_offering`], offering every destination when empty.
#[must_use]
pub fn work_pane<S: 'static>(
    t: &Tokens,
    pane: &WorkPane,
    body: El,
    size: SizeClass,
    send: WorkDispatch<S>,
) -> El {
    work_pane_offering(t, pane, body, &PANE_DESTINATIONS, (size, send))
}

// Why: The pane around `body`, the caller's drawing of the current subject.
// The frame has no fill, so the window's material shows; only a document's
// or an artifact's body is tinted as content. With no subject the body is
// not drawn and the pane offers the destinations in `offered`.
#[must_use]
pub fn work_pane_offering<S: 'static>(
    t: &Tokens,
    pane: &WorkPane,
    body: El,
    offered: &[DestinationView],
    (size, send): (SizeClass, WorkDispatch<S>),
) -> El {
    let s = &t.layout.space;
    let shell = col()
        .key("work-pane")
        .role("complementary")
        .label(strings::WORK_PANE)
        .w_full()
        .h_full();
    let Some(subject) = pane.current() else {
        return shell.child(empty(t, offered, size, send));
    };
    // Why: at Compact the header has no pane layer; the pushed page's own
    // controls sit under its bar, so every size reaches every pane control.
    let shell = if size.is_compact() {
        shell.child(compact_controls(t, pane, size, send))
    } else {
        shell
    };
    let frame = col()
        .key("work-body")
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .child(body);
    let frame = match subject {
        WorkSubject::Document { .. } | WorkSubject::Artifact { .. } => surface::content(t, frame),
        _ => frame,
    };
    shell.child(frame)
}
