//! The agents page: every agent the instance offers this account, each a
//! row with its description, the chosen one marked; a press chooses it.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::page::{PageBody, PageWords, page, two_line};
use super::strings::{self, RunWords as W};
use super::{AgentsIntent, AgentsModel};
use crate::transcript::RowRef;

pub fn agents<S: 'static>(
    t: &Tokens,
    model: &AgentsModel,
    size: SizeClass,
    send: fn(&mut S, AgentsIntent),
    retry: fn(&mut S),
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let rows = model
        .agents
        .iter()
        .map(|agent| {
            let chosen = model.chosen.as_deref() == Some(agent.name.as_str());
            let name = RowRef(agent.name.clone());
            let el = two_line(
                t,
                &format!("agent-{}", agent.name),
                agent.name.clone(),
                agent.description.clone(),
                size,
            )
            .role("button")
            .label(strings::agent_label(model.locale, &agent.name, chosen))
            .description(agent.description.clone())
            .focus_selected(chosen)
            .focusable(true)
            .hover_fill(k.c.hover);
            let el = if chosen {
                el.fill(t.colors.interaction_selected)
            } else {
                el
            };
            k.interactive(el)
                .focus_ring(s.xxs, s.none, k.c.border_focus)
                .on_press(move |state: &mut S| send(state, AgentsIntent::Choose(name.clone())))
        })
        .collect();
    let held = PageBody {
        trailing: None,
        retry,
        rows,
    };
    let words = PageWords::of(
        "agents",
        (W::Agents, W::AgentsFailed, W::AgentsEmpty),
        model.locale,
    );
    page(t, &words, &model.load, size, held)
}
