//! The past conversations under the agents: one filter chip per agent (and
//! one for all of them), the conversations the filter keeps, and more of
//! them when the instance has older ones.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::grouped::{self, GroupedRow};
use systemprompt_ui_components::theme::rune::{El, row};

use super::super::Ctx;
use super::super::states::{Empty, carded};
use crate::clock::{absolute, relative};
use crate::model::ListPhase;
use crate::route::Screen;
use crate::state::PhoneState;

fn chips(c: &Ctx<'_>, s: &PhoneState) -> El {
    let chosen = s.history.agent.as_deref();
    let touch = |chip: El| super::super::touch(chip, c);
    let all = touch(
        Chip::new("history-all", "All")
            .selected(chosen.is_none())
            .size_class(c.size)
            .on_press(|s: &mut PhoneState| s.filter_history(None))
            .build(c.t),
    );
    let agents = s.chat.agents.iter().map(|agent| {
        let name = agent.clone();
        touch(
            Chip::new(format!("history-{agent}"), agent.clone())
                .selected(chosen == Some(agent.as_str()))
                .size_class(c.size)
                .on_press(move |s: &mut PhoneState| s.filter_history(Some(name.clone())))
                .build(c.t),
        )
    });
    row()
        .key("history-filter")
        .role("group")
        .label("Show conversations with")
        .w_full()
        .gap(c.t.layout.space.xs)
        .flex_wrap()
        .child(all)
        .children(agents)
}

pub(super) fn past(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let rows: Vec<El> = s
        .sessions
        .iter()
        .filter(|session| !session.run)
        .map(|session| {
            let open = session.clone();
            let (title, agent) = session.heading();
            let words = match agent {
                Some(agent) => format!(
                    "{title}, {agent}, updated {}",
                    absolute(session.updated_at)
                ),
                None => format!("{title}, updated {}", absolute(session.updated_at)),
            };
            let mut item = GroupedRow::new(format!("past-{}", session.id), title)
                .meta(relative(c.now, session.updated_at))
                .label(words)
                .chevron();
            if let Some(agent) = agent {
                item = item.subtitle(agent);
            }
            item.on_press(move |s: &mut PhoneState| s.open_session(&open))
                .build(c.t)
        })
        .collect();
    let phase = if rows.is_empty() && s.history.phase.shows_rows() {
        ListPhase::Empty
    } else {
        s.history.phase.clone()
    };
    let empty = Empty {
        what: "past conversations",
        title: "No conversations yet.",
        next: "Start one with an agent above.",
        leading: Some(Avatar::default_side(c.t)),
    };
    let mut out = vec![
        grouped::section_label(c.t, "history-heading", "Past conversations"),
        chips(c, s),
    ];
    out.extend(carded(c, &phase, rows, &empty, &Screen::Chat));
    if s.history.more && phase.shows_rows() {
        out.push(super::super::touch(
            ButtonProps::new("more-history", "Show more")
                .size(super::super::control(c.size))
                .kind(ButtonKind::Secondary)
                .busy(phase == ListPhase::Waiting)
                .view(c.t, PhoneState::more_history),
            c,
        ));
    }
    out
}
