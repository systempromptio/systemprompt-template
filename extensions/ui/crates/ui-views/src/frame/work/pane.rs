//! The working pane's chrome: a header with Back and Forward through the
//! pane's history, the subject's title, "Ask about this" when the subject
//! binds the conversation, and Close; under it the body the caller draws for
//! the subject. An empty pane says what it is for in one muted line.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, col, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::super::titlebar::{control_size, sized};
use super::super::{SizeClass, hit_target};
use super::{WorkDispatch, WorkIntent, WorkPane, WorkSubject, strings};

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

fn header<S: 'static>(
    t: &Tokens,
    pane: &WorkPane,
    subject: &WorkSubject,
    size: SizeClass,
    send: WorkDispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let back = Control {
        key: "work-back",
        glyph: &glyphs::CHEVRON_LEFT,
        label: strings::BACK,
        enabled: pane.can_back(),
        intent: WorkIntent::Back,
    };
    let forward = Control {
        key: "work-forward",
        glyph: &systemprompt_ui_components::grouped::glyphs::CHEVRON_RIGHT,
        label: strings::FORWARD,
        enabled: pane.can_forward(),
        intent: WorkIntent::Forward,
    };
    let close = Control {
        key: "work-close",
        glyph: &kit_glyphs::CLOSE,
        label: strings::CLOSE_PANE,
        enabled: true,
        intent: WorkIntent::Close,
    };
    let mut bar = row()
        .key("work-bar")
        .w_full()
        .min_h(size.bar_height(t).max(hit_target(t, size)))
        .px(s.xs)
        .gap(s.xs)
        .center_y()
        .border_sides(
            [s.none, s.none, t.layout.hairline, s.none],
            k.c.border_muted,
        )
        .child(control(t, back, size, send))
        .child(control(t, forward, size, send))
        .child(
            text(subject.title().to_owned())
                .key("work-title")
                .role("heading")
                .level(2)
                .font(TextRole::BodyStrong.style(t, size))
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate(),
        );
    if subject.binds() {
        bar = bar.child(
            ButtonProps::new("work-ask", strings::ASK_ABOUT)
                .kind(ButtonKind::Ghost)
                .size(ButtonSize::Small)
                .view(t, move |state: &mut S| send(state, WorkIntent::AskAbout)),
        );
    }
    bar.child(control(t, close, size, send))
}

// Why: The pane around `body`, the caller's drawing of the current subject.
// With no subject the body is not drawn and the pane says what it holds.
#[must_use]
pub fn work_pane<S: 'static>(
    t: &Tokens,
    pane: &WorkPane,
    body: El,
    size: SizeClass,
    send: WorkDispatch<S>,
) -> El {
    let s = &t.layout.space;
    let shell = col()
        .key("work-pane")
        .role("complementary")
        .label(strings::WORK_PANE)
        .w_full()
        .h_full()
        .fill(t.kit.c.surface_raised);
    let Some(subject) = pane.current() else {
        return shell.child(
            EmptyState::new("work-empty", strings::EMPTY)
                .build(t)
                .pt(s.md),
        );
    };
    shell.child(header(t, pane, subject, size, send)).child(
        col()
            .key("work-body")
            .w_full()
            .grow(1.0)
            .min_h(s.none)
            .child(body),
    )
}
