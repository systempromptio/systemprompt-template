//! The composer's agent chip: who a send goes to, and the way to the agent
//! picker.

use super::AGENT_KEY;
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, Tx, icon, row, text};

pub(super) fn agent_chip<S: 'static>(
    t: &Tokens,
    agent: &str,
    flight: Option<&(String, String)>,
    on_agent: impl Fn(&mut S, &mut Tx) + 'static,
) -> El {
    let p = &t.phone;
    let s = &t.layout.space;
    let name = text(agent.to_owned())
        .key("agent-name")
        .font(t.kit.ty.text_small_medium)
        .color(p.text_secondary)
        .a11y_hidden();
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
        .child(match flight {
            Some((place, id)) => crate::motion::connected(t, name, place, id),
            None => name,
        })
        .child(
            icon(t.kit.glyph.chevron_down, t.icons.sm)
                .color(p.text_tertiary)
                .a11y_hidden(),
        );
    crate::motion::pressable(t, crate::focus::ring(t, chip)).on_press_tx(on_agent)
}
