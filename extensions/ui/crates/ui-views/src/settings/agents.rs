//! The agents and skills section: the agents that can lead a session as a
//! choice of the default (saved as it is picked, the save shown in flight
//! and, refused, the agent it went back to with the cause), the subagents
//! under them, then the skills. Each row names the item, where it comes from
//! and what it is for on one line.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::typography;

use super::save::{in_flight, refusal};
use super::{AgentRow, CatalogSource, SettingsHost, SettingsIntent, SettingsModel, strings};
use crate::governance::{muted_line, touch_height};

const AGENT_KEY: &str = "default-agent";

fn words(
    t: &Tokens,
    key: &str,
    name: &str,
    source: CatalogSource,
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
                    typography::body_strong(t, size, name.to_owned())
                        .grow(1.0)
                        .shrink()
                        .min_w(s.none)
                        .truncate(),
                )
                .child(
                    typography::meta(t, size, strings::source_word(source))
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

fn about(agent: &AgentRow) -> &str {
    agent
        .description
        .as_deref()
        .unwrap_or(strings::NO_DESCRIPTION)
}

fn choice<S: 'static>(
    t: &Tokens,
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
    let dot = el()
        .key(format!("{key}-dot"))
        .size(s.sm, s.sm)
        .radius(t.layout.radius_full)
        .border(
            t.icons.stroke,
            if selected {
                k.c.bg_accent
            } else {
                k.c.border_strong
            },
        )
        .fill(if selected {
            k.c.bg_accent
        } else {
            k.c.layer_01
        })
        .a11y_hidden();
    let item = row()
        .key(key.clone())
        .role("radio")
        .label(strings::listed(&a.name, a.source, about(a)))
        .checked(selected)
        .focusable(true)
        .w_full()
        .min_h(touch_height(t, size))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(k.c.hover)
        .on_press(move |st: &mut S| send(st, SettingsIntent::SetDefaultAgent(id.clone())))
        .child(dot)
        .child(words(t, &key, &a.name, a.source, about(a), size));
    k.interactive(item)
        .focus_ring(s.xxs, s.none, k.c.border_focus)
}

fn plain(
    t: &Tokens,
    key: String,
    name: &str,
    source: CatalogSource,
    what: &str,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    row()
        .key(key.clone())
        .role("listitem")
        .label(strings::listed(name, source, what))
        .w_full()
        .min_h(touch_height(t, size))
        .px(s.sm)
        .center_y()
        .child(words(t, &key, name, source, what, size))
}

fn group(t: &Tokens, key: &str, title: &str, list: El, size: SizeClass) -> El {
    col()
        .key(format!("{key}-group"))
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            typography::body_strong(t, size, title.to_owned())
                .key(format!("{key}-title"))
                .role("heading")
                .level(3)
                .label(title.to_owned()),
        )
        .child(list)
}

fn leading<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let c = model.catalog;
    let state = model.saves.get(AGENT_KEY);
    let primary: Vec<&AgentRow> = c.agents.iter().filter(|a| a.primary).collect();
    let list = if primary.is_empty() {
        muted_line(t, "agents-empty", strings::NO_AGENTS, size)
    } else {
        col()
            .key("agents")
            .role("radiogroup")
            .label(strings::DEFAULT_AGENT)
            .w_full()
            .gap(t.layout.space.xxs)
            .children(primary.into_iter().map(|a| {
                let selected = c.default_agent.as_ref() == Some(&a.id);
                choice(t, a, selected, size, host)
            }))
            .children(in_flight(t, model, AGENT_KEY, &state, size))
            .children(refusal(t, AGENT_KEY, &state, size))
    };
    group(t, "agents", strings::DEFAULT_AGENT, list, size)
}

fn subagents(t: &Tokens, model: &SettingsModel<'_>, size: SizeClass) -> Option<El> {
    let rows: Vec<El> = model
        .catalog
        .agents
        .iter()
        .filter(|a| !a.primary)
        .map(|a| {
            plain(
                t,
                format!("agent-{}", a.id.as_str()),
                &a.name,
                a.source,
                about(a),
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
        .label(strings::SUBAGENTS)
        .w_full()
        .gap(t.layout.space.xxs)
        .children(rows);
    Some(group(t, "subagents", strings::SUBAGENTS, list, size))
}

fn skills(t: &Tokens, model: &SettingsModel<'_>, size: SizeClass) -> El {
    let skills = &model.catalog.skills;
    let list = if skills.is_empty() {
        muted_line(t, "skills-empty", strings::NO_SKILLS, size)
    } else {
        col()
            .key("skills")
            .role("list")
            .label(strings::SKILLS)
            .w_full()
            .gap(t.layout.space.xxs)
            .children(skills.iter().map(|k| {
                plain(
                    t,
                    format!("skill-{}", k.id.as_str()),
                    &k.name,
                    k.source,
                    &k.description,
                    size,
                )
            }))
    };
    group(t, "skills", strings::SKILLS, list, size)
}

pub(super) fn agents<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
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
