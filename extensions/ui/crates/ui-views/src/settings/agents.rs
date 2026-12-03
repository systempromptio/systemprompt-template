//! The agents and skills section: the agents that can lead a session as a
//! choice of the default (saved as it is picked, the save shown in flight
//! and, refused, the agent it went back to with the cause), the subagents
//! under them, then the skills. Each row names the item, where it comes from
//! and what it is for on one line.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::choice::dot;
use super::layout::{divided, row_height};
use super::save::{in_flight, refusal};
use super::strings::{self, Words};
use super::{AgentRow, CatalogSource, SettingsHost, SettingsIntent, SettingsModel};
use crate::governance::muted_line;

const AGENT_KEY: &str = "default-agent";

fn words(
    (t, l): (&Tokens, Locale),
    key: &str,
    (name, source): (&str, CatalogSource),
    about: &str,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    col()
        .key(format!("{key}-words"))
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .a11y_hidden()
        .child(
            row()
                .w_full()
                .gap(s.sm)
                .center_y()
                .child(
                    typography::body(t, size, name.to_owned())
                        .grow(1.0)
                        .shrink()
                        .min_w(s.none)
                        .truncate(),
                )
                .child(
                    typography::meta(t, size, strings::source_word(l, source))
                        .key(format!("{key}-source")),
                ),
        )
        .child(
            typography::meta(t, size, about.to_owned())
                .key(format!("{key}-about"))
                .w_full()
                .truncate(),
        )
}

fn about(agent: &AgentRow, l: Locale) -> &str {
    agent
        .description
        .as_deref()
        .unwrap_or_else(|| Words::NoDescription.text(l))
}

fn choice<S: 'static>(
    (t, lang): (&Tokens, Locale),
    a: &AgentRow,
    selected: bool,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let send = host.send;
    let id = a.id.clone();
    let key = format!("agent-{}", a.id.as_str());
    let dot = dot(t, format!("{key}-dot"), selected);
    let mut item = row()
        .key(key.clone())
        .role("radio")
        .label(strings::listed(lang, &a.name, a.source, about(a, lang)))
        .checked(selected)
        .focusable(true)
        .w_full()
        .min_h(row_height(t, size))
        .px(s.sm)
        .py(s.xs)
        .gap(s.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(k.c.hover)
        .on_press(move |st: &mut S| send(st, SettingsIntent::SetDefaultAgent(id.clone())))
        .child(dot)
        .child(words(
            (t, lang),
            &key,
            (&a.name, a.source),
            about(a, lang),
            size,
        ));
    if selected {
        item = item
            .fill(t.colors.interaction_selected)
            .focus_selected(true);
    }
    k.interactive(item)
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
}

fn plain(
    (t, l): (&Tokens, Locale),
    key: &str,
    (name, source): (&str, CatalogSource),
    what: &str,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    row()
        .key(key.to_owned())
        .role("listitem")
        .label(strings::listed(l, name, source, what))
        .w_full()
        .min_h(row_height(t, size))
        .px(s.sm)
        .py(s.xs)
        .center_y()
        .child(words((t, l), key, (name, source), what, size))
}

fn group(t: &Tokens, key: &str, title: &str, list: El, _size: SizeClass) -> El {
    super::layout::card(t, key, Some(title), vec![list])
}

fn leading<S: 'static>(
    t: &Tokens,
    (model, l): (&SettingsModel<'_>, Locale),
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let c = model.catalog;
    let state = model.saves.get(AGENT_KEY);
    let primary: Vec<&AgentRow> = c.agents.iter().filter(|a| a.primary).collect();
    let list = if primary.is_empty() {
        muted_line(t, "agents-empty", Words::NoAgents.text(l), size)
    } else {
        col()
            .key("agents")
            .role("radiogroup")
            .label(Words::DefaultAgent.text(l))
            .w_full()
            .children(divided(
                t,
                "agents",
                primary
                    .into_iter()
                    .map(|a| {
                        let selected = c.default_agent.as_ref() == Some(&a.id);
                        choice((t, l), a, selected, size, host)
                    })
                    .collect(),
            ))
            .children(in_flight(t, (model, l), AGENT_KEY, &state, size))
            .children(refusal((t, l), AGENT_KEY, &state, size))
    };
    group(t, "agents", Words::DefaultAgent.text(l), list, size)
}

fn subagents(t: &Tokens, (model, l): (&SettingsModel<'_>, Locale), size: SizeClass) -> Option<El> {
    let rows: Vec<El> = model
        .catalog
        .agents
        .iter()
        .filter(|a| !a.primary)
        .map(|a| {
            plain(
                (t, l),
                &format!("agent-{}", a.id.as_str()),
                (&a.name, a.source),
                about(a, l),
                size,
            )
        })
        .collect();
    if rows.is_empty() {
        return None;
    }
    let list = col()
        .key("subagents")
        .role("list")
        .label(Words::Subagents.text(l))
        .w_full()
        .children(divided(t, "subagents", rows));
    Some(group(t, "subagents", Words::Subagents.text(l), list, size))
}

fn skills(t: &Tokens, (model, l): (&SettingsModel<'_>, Locale), size: SizeClass) -> El {
    let skills = &model.catalog.skills;
    let list = if skills.is_empty() {
        muted_line(t, "skills-empty", Words::NoSkills.text(l), size)
    } else {
        col()
            .key("skills")
            .role("list")
            .label(Words::Skills.text(l))
            .w_full()
            .children(divided(
                t,
                "skills",
                skills
                    .iter()
                    .map(|k| {
                        plain(
                            (t, l),
                            &format!("skill-{}", k.id.as_str()),
                            (&k.name, k.source),
                            &k.description,
                            size,
                        )
                    })
                    .collect(),
            ))
    };
    group(t, "skills", Words::Skills.text(l), list, size)
}

pub(super) fn agents<S: 'static>(
    t: &Tokens,
    model: (&SettingsModel<'_>, Locale),
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    col()
        .key("agents-and-skills")
        .w_full()
        .gap(t.layout.space.lg)
        .child(leading(t, model, size, host))
        .children(subagents(t, model, size))
        .child(skills(t, model, size))
}
