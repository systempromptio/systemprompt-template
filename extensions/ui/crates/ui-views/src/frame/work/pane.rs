//! The working pane's frame: the body the caller draws for the subject,
//! on the opaque content surface whatever the subject is, so no material
//! shows under the pane's text; the column divider draws the hairline to the
//! conversation. The pane's controls (Back and Forward through its history,
//! "Ask about this" when the subject binds the conversation, and Close) are
//! built here for the header's pane layer, which places them; the pane has
//! no header row of its own; at Compact, where the header has no pane
//! layer, they sit in a row at the top of the pushed page. An empty pane is a
//! designed empty state: a glyph, a title and one line, then each destination
//! the host admits as a list row with its icon, each opening it here.

use crate::frame::work::strings::WorkWords;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::Empty;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, col, el, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::{glyphs, surface, typography};

use super::super::titlebar::{control_size, sized};
use super::super::{SizeClass, hit_target};
use super::{
    DestinationView, WorkDispatch, WorkIntent, WorkPane, WorkSubject, strings, subject_icon,
};

pub const PANE_DESTINATIONS: [DestinationView; 6] = [
    DestinationView::Drive,
    DestinationView::Brain,
    DestinationView::Governance,
    DestinationView::Inbox,
    DestinationView::Members,
    DestinationView::Messages,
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
        label: WorkWords::Back.text(pane.locale),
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
        label: WorkWords::Forward.text(pane.locale),
        enabled: pane.can_forward(),
        intent: WorkIntent::Forward,
    };
    control(t, forward, size, send)
}

#[must_use]
pub fn close_control<S: 'static>(t: &Tokens, size: SizeClass, send: WorkDispatch<S>) -> El {
    close_control_in(t, (size, Locale::En), send)
}

// Why: as [`close_control`], named in the person's language.
#[must_use]
pub fn close_control_in<S: 'static>(
    t: &Tokens,
    (size, locale): (SizeClass, Locale),
    send: WorkDispatch<S>,
) -> El {
    let close = Control {
        key: "work-close",
        glyph: &kit_glyphs::CLOSE,
        label: WorkWords::ClosePane.text(locale),
        enabled: true,
        intent: WorkIntent::Close,
    };
    control(t, close, size, send)
}

// Why: offered only while the subject shown binds the conversation.
#[must_use]
pub fn ask_control<S: 'static>(t: &Tokens, pane: &WorkPane, send: WorkDispatch<S>) -> Option<El> {
    pane.current().filter(|subject| subject.binds()).map(|_| {
        ButtonProps::new("work-ask", WorkWords::AskAbout.text(pane.locale))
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
        DestinationView::Messages => "work-empty-messages",
        DestinationView::Members => "work-empty-members",
    }
}

fn destination_row<S: 'static>(
    t: &Tokens,
    view: DestinationView,
    (size, locale): (SizeClass, Locale),
    send: WorkDispatch<S>,
) -> El {
    let subject = WorkSubject::Destination(view);
    let glyph = icon(subject_icon(&subject), t.icons.md).color(t.kit.c.icon_muted);
    ListRow::new(action_key(view), view.name_in(locale))
        .leading(glyph)
        .size_class(size)
        .on_press(move |state: &mut S| send(state, WorkIntent::Open(subject.clone())))
        .build(t)
        .role("button")
        .label(strings::open_in_pane(locale, view.name_in(locale)))
}

// Why: the status group keeps the sentence as its name, so a reader hears
// what the pane is for, not only that nothing is open.
fn empty<S: 'static>(
    t: &Tokens,
    offered: &[DestinationView],
    (size, locale): (SizeClass, Locale),
    send: WorkDispatch<S>,
) -> El {
    let s = &t.layout.space;
    let intro = Empty::new(
        "work-empty",
        WorkWords::EmptyTitle.text(locale),
        WorkWords::Empty.text(locale),
    )
    .glyph(&kit_glyphs::FILE_TEXT)
    .build(t, size)
    .label(WorkWords::Empty.text(locale));
    let state = col().key("work-empty-state").w_full().pt(s.md).child(intro);
    if offered.is_empty() {
        return state;
    }
    let rows = offered
        .iter()
        .map(|view| destination_row(t, *view, (size, locale), send));
    state
        .child(
            typography::meta(t, size, WorkWords::OpenInPane.text(locale))
                .key("work-empty-caption")
                .a11y_hidden()
                .px(s.md)
                .pb(s.xs),
        )
        .child(
            col()
                .key("work-empty-actions")
                .role("group")
                .label(WorkWords::OpenInPane.text(locale))
                .w_full()
                .px(s.xs)
                .focus_group()
                .children(rows),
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
        .child(close_control_in(t, (size, pane.locale), send))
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

// Why: The pane around `body`, the caller's drawing of the current subject,
// on the opaque content surface for every subject and for the empty state.
// With no subject the body is not drawn and the pane offers the
// destinations in `offered`.
#[must_use]
pub fn work_pane_offering<S: 'static>(
    t: &Tokens,
    pane: &WorkPane,
    body: El,
    offered: &[DestinationView],
    (size, send): (SizeClass, WorkDispatch<S>),
) -> El {
    let s = &t.layout.space;
    let locale = pane.locale;
    let shell = surface::content(
        t,
        col()
            .key("work-pane")
            .role("complementary")
            .label(WorkWords::WorkPane.text(locale))
            .w_full()
            .h_full(),
    );
    if pane.current().is_none() {
        return shell.child(empty(t, offered, (size, locale), send));
    }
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
    shell.child(frame)
}
