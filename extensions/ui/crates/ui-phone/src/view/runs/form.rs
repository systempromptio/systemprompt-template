//! The start form's agent: the agent to run as a
//! grouped list of choices, each a touch-sized row with a check on the one
//! chosen.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::glyphs as sp_glyphs;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::{El, Haptic, icon};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_sections::conversation::naming::agent_display;

use super::super::Ctx;
use super::super::states::{Empty, empty_line};
use super::words::PhoneRunsWords as W;
use crate::state::PhoneState;

pub(crate) fn agents(
    c: &Ctx<'_>,
    s: &PhoneState,
    prefix: &str,
    chosen: Option<&str>,
    pick: fn(&mut PhoneState, String),
) -> El {
    let t = c.t;
    let agents = s.agent_names();
    if agents.is_empty() {
        let empty = Empty {
            glyph: &sp_glyphs::AGENT,
            what: W::WhatAgents.text(c.locale),
            title: W::NoAgent.text(c.locale),
            next: W::AgentsAppear.text(c.locale),
            leading: None,
        };
        return empty_line(c, &empty).key(format!("{prefix}-no-agents"));
    }
    let rows = agents.iter().map(|agent| {
        let on = chosen == Some(agent.as_str());
        let name = agent.clone();
        let shown = agent_display(agent);
        let mut entry = GroupedRow::new(format!("{prefix}-agent-{agent}"), shown.clone())
            .leading(Avatar::new(agent.clone(), shown.clone()).build(t))
            .selected(on)
            .label(shown);
        if on {
            entry = entry.trailing(
                icon(&kit_glyphs::CHECK, t.icons.md)
                    .color(t.phone.signal)
                    .a11y_hidden(),
            );
        }
        entry
            .on_press_tx(move |s: &mut PhoneState, tx| {
                if !on {
                    tx.haptic(Haptic::Selection);
                }
                pick(s, name.clone());
            })
            .build(t)
            .role("radio")
            .checked(on)
    });
    GroupedCard::new(
        format!("{prefix}-agents"),
        grouped::inset(t, Some(Avatar::default_side(t))),
    )
    .rows(rows)
    .build(t)
    .role("radiogroup")
    .label(W::Agent.text(c.locale))
}
