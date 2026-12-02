//! The composer: a capsule on the raised surface with a hairline outline, a
//! multi-line field that grows with its text, an agent chip that opens the
//! agent picker, and one round send control.
//!
//! The control sends when there is a draft, is idle and disabled when the draft
//! is empty, and stops a reply while one streams. Its name is in its label
//! alone (native bar N3); a press is a tone change (N2).

pub mod glyphs;

use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, TextEdit, Tx, auto_grow, col, el, icon, row, text, text_input};

const MAX_LINES: usize = 6;

/// What the send control can do now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SendState {
    // Why: No draft: idle and disabled.
    #[default]
    Empty,
    Ready,
    Sending,
    Streaming,
    Stopping,
}

impl SendState {
    #[must_use]
    pub fn of(draft: &str, sending: bool, streaming: bool, stopping: bool) -> Self {
        if stopping {
            Self::Stopping
        } else if streaming {
            Self::Streaming
        } else if sending {
            Self::Sending
        } else if draft.trim().is_empty() {
            Self::Empty
        } else {
            Self::Ready
        }
    }

    const fn stops(self) -> bool {
        matches!(self, Self::Streaming | Self::Stopping)
    }

    const fn enabled(self) -> bool {
        matches!(self, Self::Ready | Self::Streaming)
    }
}

pub const SEND_KEY: &str = "send";
pub const STOP_KEY: &str = "stop";
pub const AGENT_KEY: &str = "composer-agent";

/// What the composer's presses do: `agent` opens the picker, `send`
/// sends the draft and `stop` stops the reply.
#[derive(Debug)]
pub struct ComposerActions<A, B, C> {
    pub agent: A,
    pub send: B,
    pub stop: C,
}

/// What the composer shows. The caller owns the draft and the handlers.
#[expect(
    missing_debug_implementations,
    reason = "Rune elements and callbacks have no Debug"
)]
#[derive(Clone)]
pub struct Composer {
    key: String,
    label: String,
    placeholder: String,
    agent: Option<String>,
    state: SendState,
    trailing: Option<El>,
}

impl Composer {
    // Why: `key` names the field; `label` is what a reader hears for it.
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            placeholder: String::new(),
            agent: None,
            state: SendState::Empty,
            trailing: None,
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub fn agent(mut self, agent: impl Into<String>) -> Self {
        self.agent = Some(agent.into());
        self
    }

    #[must_use]
    pub const fn state(mut self, state: SendState) -> Self {
        self.state = state;
        self
    }

    // Why: a control in the send control's place at the capsule's end (a
    // phone's mic while the draft is empty, where iOS and Android put it).
    // Unset, the composer draws the send control as every host always had.
    #[must_use]
    pub fn trailing(mut self, end: El) -> Self {
        self.trailing = Some(end);
        self
    }

    #[expect(
        clippy::redundant_closure_for_method_calls,
        reason = "reads as the clone it is"
    )]
    pub fn view<S: 'static, A, B, C>(
        &self,
        t: &Tokens,
        edit: &TextEdit,
        on_edit: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
        actions: ComposerActions<A, B, C>,
    ) -> El
    where
        A: Fn(&mut S, &mut Tx) + 'static,
        B: Fn(&mut S) + 'static,
        C: Fn(&mut S) + 'static,
    {
        let ComposerActions {
            agent: on_agent,
            send: on_send,
            stop: on_stop,
        } = actions;
        let p = &t.phone;
        let s = &t.layout.space;
        let field = text_input(edit, t.kit.ty.body)
            .key(self.key.clone())
            .label(self.label.clone())
            .placeholder(self.placeholder.clone(), p.text_tertiary)
            .caret(p.focus_ring, t.colors.selection)
            .color(p.text)
            .on_edit(on_edit)
            .w_full();
        let mut controls = row().key("composer-controls").w_full().center_y();
        if let Some(agent) = &self.agent {
            controls = controls.child(agent_chip(t, agent, on_agent));
        }
        let end = self
            .trailing
            .as_ref()
            .map_or_else(|| self.send(t, on_send, on_stop), |end| end.clone());
        controls = controls.child(el().grow(1.0)).child(end);
        let capsule = col()
            .key("composer-capsule")
            .w_full()
            .min_h(SizeClass::Compact.hit_target(t) + s.xxs)
            .fill(p.raised)
            .border(t.layout.hairline, p.hairline)
            .radius(t.kit.radius.xl)
            .pl(s.md)
            .pr(s.xxs)
            .pt(s.sm)
            .pb(s.xxs)
            .child(auto_grow(field, 1, MAX_LINES))
            .child(controls);
        crate::focus::ring_within(t, capsule)
    }

    fn send<S: 'static>(
        &self,
        t: &Tokens,
        on_send: impl Fn(&mut S) + 'static,
        on_stop: impl Fn(&mut S) + 'static,
    ) -> El {
        let p = &t.phone;
        let state = self.state;
        let (key, words, glyph) = if state.stops() {
            (STOP_KEY, "Stop", &glyphs::STOP)
        } else {
            (SEND_KEY, "Send", &glyphs::ARROW_UP)
        };
        let (fill, ink) = if state.enabled() {
            (p.send_fill, p.send_fg)
        } else {
            (p.send_idle, p.text_tertiary)
        };
        let side = t.layout.space.xl;
        let hit = SizeClass::Compact.hit_target(t);
        let circle = el()
            .key("send-circle")
            .size(side, side)
            .radius(t.layout.radius_full)
            .fill(fill)
            .center()
            .a11y_hidden()
            .child(icon(glyph, t.icons.md).color(ink));
        let button = row()
            .key(key)
            .role("button")
            .label(words)
            .min_w(hit)
            .min_h(hit)
            .center()
            .radius(t.layout.radius_full)
            .busy(matches!(state, SendState::Sending | SendState::Stopping))
            .child(circle);
        if !state.enabled() {
            return button.disabled(true);
        }
        let button = crate::motion::pressable(
            t,
            crate::focus::ring(t, button.focusable(true).press_fill(p.pressed)),
        );
        if state.stops() {
            button.on_press(on_stop)
        } else {
            button.on_press(on_send)
        }
    }
}

fn agent_chip<S: 'static>(
    t: &Tokens,
    agent: &str,
    on_agent: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let p = &t.phone;
    let s = &t.layout.space;
    let chip = row()
        .key(AGENT_KEY)
        .role("button")
        .label(format!("Agent: {agent}. Change agent"))
        .min_h(SizeClass::Compact.hit_target(t))
        .px(s.xs)
        .gap(s.xxs)
        .center_y()
        .radius(t.layout.control_radius)
        .focusable(true)
        .press_fill(p.pressed)
        .child(
            text(agent.to_owned())
                .key("agent-name")
                .font(t.kit.ty.text_small_medium)
                .color(p.text_secondary)
                .a11y_hidden(),
        )
        .child(
            icon(t.kit.glyph.chevron_down, t.icons.sm)
                .color(p.text_tertiary)
                .a11y_hidden(),
        );
    crate::motion::pressable(t, crate::focus::ring(t, chip)).on_press_tx(on_agent)
}
