//! The page under a conversation: the agents to start one with, each with
//! what it is for, and the past conversations, narrowed to one agent or
//! not, with more of them when the instance has older ones.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::glyphs as sp_glyphs;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_sections::conversation::ConversationIntent as I;
use systemprompt_ui_sections::conversation::model::SessionKind;
use systemprompt_ui_views::conversation::{RowLook, session_row};

use super::super::Ctx;
use super::super::states::{Empty, carded, scroll_page};
use super::super::words::ShellWords as W;
use super::send;
use crate::model::ListPhase;
use crate::route::Screen;
use crate::state::PhoneState;

fn chips(c: &Ctx<'_>, s: &PhoneState) -> El {
    let chosen = s.history_agent.as_deref();
    let touch = |chip: El| super::super::touch(chip, c);
    let all = touch(
        Chip::new("history-all", W::All.text(c.locale))
            .selected(chosen.is_none())
            .size_class(c.size)
            .on_press(|s: &mut PhoneState| s.filter_history(None))
            .build(c.t),
    );
    let agents = s.conversation.agents.iter().map(|agent| {
        let name = agent.name.clone();
        touch(
            Chip::new(format!("history-{name}"), agent.label())
                .selected(chosen == Some(name.as_str()))
                .size_class(c.size)
                .on_press(move |s: &mut PhoneState| s.filter_history(Some(name.clone())))
                .build(c.t),
        )
    });
    row()
        .key("history-filter")
        .role("group")
        .label(W::ShowConversationsWith.text(c.locale))
        .w_full()
        .gap(c.t.layout.space.xs)
        .flex_wrap()
        .child(all)
        .children(agents)
}

fn past(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let list = &s.conversation.sessions;
    let chats = list.rows.iter().flatten();
    let rows: Vec<El> = chats
        .filter(|session| session.kind == SessionKind::Chat)
        .map(|session| {
            let look = RowLook {
                prefix: "past",
                selected: false,
                pulse: false,
                flight: false,
            };
            session_row(c.t, s.locale, session, look, send)
        })
        .collect();
    let mut out = vec![
        grouped::section_label(c.t, "history-heading", W::PastConversations.text(c.locale)),
        chips(c, s),
    ];
    if rows.is_empty() {
        let phase = if list.rows.is_some() {
            ListPhase::Empty
        } else {
            ListPhase::Loading
        };
        let empty = Empty {
            glyph: &sp_glyphs::CHAT,
            what: W::WhatPastConversations.text(c.locale),
            title: W::NoConversations.text(c.locale),
            next: W::StartOneAbove.text(c.locale),
            leading: Some(Avatar::default_side(c.t)),
        };
        out.extend(carded(c, &phase, Vec::new(), &empty, &Screen::Chat));
        return out;
    }
    let inset = grouped::inset(c.t, Some(Avatar::default_side(c.t)));
    out.push(GroupedCard::new("past", inset).rows(rows).build(c.t));
    if list.more {
        out.push(
            GroupedRow::new("more-history", W::ShowMore.text(c.locale))
                .on_press(|s: &mut PhoneState| send(s, I::MoreSessions))
                .build(c.t),
        );
    }
    out
}

pub(super) fn page(c: &Ctx<'_>, s: &PhoneState) -> El {
    let rows = s
        .conversation
        .agents
        .iter()
        .map(|agent| {
            let name = agent.name.clone();
            let mut item = GroupedRow::new(format!("agent-{name}"), agent.label())
                .leading(Avatar::new(name.clone(), agent.label()).build(c.t))
                .chevron()
                .on_press(move |s: &mut PhoneState| send(s, I::StartWith(name.clone())));
            if !agent.description.trim().is_empty() {
                item = item.subtitle(agent.description.clone());
            }
            item.build(c.t)
        })
        .collect::<Vec<_>>();
    let phase = if rows.is_empty() {
        ListPhase::Empty
    } else {
        ListPhase::Content
    };
    let empty = Empty {
        glyph: &sp_glyphs::AGENT,
        what: W::WhatAgents.text(c.locale),
        title: W::NoAgentAvailable.text(c.locale),
        next: W::AgentsAppear.text(c.locale),
        leading: Some(Avatar::default_side(c.t)),
    };
    let mut children = carded(c, &phase, rows, &empty, &Screen::Chat);
    children.extend(past(c, s));
    scroll_page(c, s, "agents", W::Agents.text(c.locale), children)
}
