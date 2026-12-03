//! The line above the composer that names what the conversation is bound
//! to: the subject's icon, "Working on" and its title (cut at the end when
//! long), and a button that clears the binding. Pressing the chip brings the
//! subject back to the front of the working pane.

use crate::frame::work::strings::WorkWords;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::super::titlebar::{control_size, sized};
use super::super::{SizeClass, row_height};
use super::{DestinationView, WorkDispatch, WorkIntent, WorkPane, WorkSubject, strings};

// Why: The icon a subject is drawn with, by its kind.
#[must_use]
pub fn subject_icon(subject: &WorkSubject) -> &'static Icon {
    match subject {
        WorkSubject::Destination(DestinationView::Inbox) | WorkSubject::Notice { .. } => {
            &glyphs::INBOX
        },
        WorkSubject::Destination(DestinationView::Drive) => &kit_glyphs::FOLDER,
        WorkSubject::Destination(DestinationView::Brain) | WorkSubject::Fact { .. } => {
            &kit_glyphs::SPARKLE
        },
        WorkSubject::Destination(DestinationView::Governance) | WorkSubject::Decision { .. } => {
            &glyphs::SHIELD_CHECK
        },
        WorkSubject::Document { .. } | WorkSubject::DocumentSide { .. } => &kit_glyphs::FILE_TEXT,
        WorkSubject::Destination(DestinationView::Messages) | WorkSubject::Conversation { .. } => {
            &glyphs::AGENT
        },
        WorkSubject::Destination(DestinationView::Members) => &glyphs::PEOPLE,
        WorkSubject::Artifact { .. } => &kit_glyphs::FILE,
        WorkSubject::Change { .. } => &kit_glyphs::FILE_CODE,
        WorkSubject::SessionDetails { .. } => &glyphs::MONITOR,
    }
}

// Why: The chip for the bound subject, or `None` when the conversation is bound
// to nothing.
#[must_use]
pub fn subject_chip<S: 'static>(
    t: &Tokens,
    pane: &WorkPane,
    size: SizeClass,
    send: WorkDispatch<S>,
) -> Option<El> {
    let subject = pane.bound()?;
    let k = &t.kit;
    let s = &t.layout.space;
    let locale = pane.locale;
    let title = subject.title_in(locale).to_owned();
    let focus = subject.clone();
    let chip = row()
        .key("work-chip")
        .role("button")
        .label(strings::working_on(locale, &title))
        .help(WorkWords::ShowInPane.text(locale))
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .min_h(row_height(t, size))
        .px(s.xs)
        .gap(s.xs)
        .center_y()
        .radius(k.radius.sm)
        .child(
            icon(subject_icon(subject), t.icons.md)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        )
        .child(
            text(WorkWords::WorkingOn.text(locale))
                .key("work-chip-lead")
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .a11y_hidden(),
        )
        .child(
            text(title.clone())
                .key("work-chip-title")
                .font(TextRole::BodyStrong.style(t, size))
                .color(k.c.text_base)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        );
    let chip = k
        .interactive(chip.focusable(true).hover_fill(k.c.hover))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, WorkIntent::Open(focus.clone())));
    let clear = IconButtonProps::new(
        "work-chip-clear",
        &kit_glyphs::CLOSE,
        strings::stop_working_on(locale, &title),
    )
    .kind(IconButtonKind::Ghost)
    .size(control_size(size))
    .view(t, move |state: &mut S| {
        send(state, WorkIntent::ClearBinding);
    });
    Some(
        row()
            .key("work-chip-slot")
            .w_full()
            .gap(s.xxs)
            .center_y()
            .child(chip)
            .child(sized(clear, t, size)),
    )
}
