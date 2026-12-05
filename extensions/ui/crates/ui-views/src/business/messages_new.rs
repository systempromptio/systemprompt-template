//! The new-group form: its name, public or private, agents only (with the
//! opening message the agents start from), the people and agents to invite,
//! and its create and cancel steps.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::checkbox::CheckboxProps;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, TextEdit, col, row};

use super::common::{action, section};
use super::messages_rail::agent_badge;
use super::messages_thread::problem_word;
use super::strings::{BizWords as W, word};
use super::{GroupProblem, InviteeRow, MessagesHost, MessagesIntent, NewGroupView, PartyKind};
use crate::governance::{muted_line, two_line_height};

fn invitee<S: 'static>(
    t: &Tokens,
    (p, l): (&InviteeRow, Locale),
    send: fn(&mut S, MessagesIntent),
    size: SizeClass,
) -> El {
    let key = format!("invitee-{}", p.id.0);
    let id = p.id.clone();
    let mut check = CheckboxProps::new(format!("{key}-check"), p.name.clone(), p.checked);
    if !p.handle.is_empty() {
        check = check.description(p.handle.clone());
    }
    let badge = (p.kind == PartyKind::Agent).then(|| agent_badge(t, format!("{key}-agent"), l));
    row()
        .key(key)
        .w_full()
        .min_h(two_line_height(t, size))
        .gap(t.layout.space.sm)
        .center_y()
        .child(Avatar::new(p.id.0.as_str(), p.name.clone()).build(t))
        .child(
            check
                .view(t, move |s: &mut S| {
                    send(s, MessagesIntent::ToggleInvite(id.clone()));
                })
                .grow(1.0)
                .shrink()
                .min_w(t.layout.space.none),
        )
        .children(badge)
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(super) fn new_group<S: 'static>(
    t: &Tokens,
    (form, l): (&NewGroupView, Locale),
    ((name, opening), host): ((&TextEdit, &TextEdit), MessagesHost<S>),
    size: SizeClass,
) -> El {
    let send = host.send;
    let s = &t.layout.space;
    let public = form.public;
    let agent_only = form.agent_only;
    let field =
        TextFieldProps::new("new-group-name", word(l, W::GroupName)).view(t, name, host.name);
    let visibility = SwitchProps::new("new-group-public", word(l, W::Public), public).view(
        t,
        move |s: &mut S| {
            send(s, MessagesIntent::SetVisibility(!public));
        },
    );
    let agents = SwitchProps::new("new-group-agent-only", word(l, W::AgentOnly), agent_only).view(
        t,
        move |s: &mut S| {
            send(s, MessagesIntent::SetAgentOnly(!agent_only));
        },
    );
    let prompt = agent_only.then(|| {
        TextFieldProps::new("new-group-opening", word(l, W::OpeningMessage))
            .hint(word(l, W::OpeningHint))
            .view(t, opening, host.opening)
    });
    let problem = form.problem.map(|p| {
        let key = match p {
            GroupProblem::BadName => W::BadGroupName,
            GroupProblem::NeedsAgent => W::AgentOnlyNeedsAgent,
        };
        muted_line(t, "new-group-problem", word(l, key), size)
    });
    let rows = form
        .invitees
        .iter()
        .map(|p| invitee(t, (p, l), send, size))
        .collect();
    let failed = form
        .failed
        .map(|problem| muted_line(t, "new-group-failed", word(l, problem_word(problem)), size));
    let steps = row()
        .key("new-group-steps")
        .w_full()
        .gap(s.xs)
        .child(row().grow(1.0))
        .child(action(
            t,
            ("new-group-cancel", word(l, W::Cancel)),
            (ButtonKind::Ghost, form.busy),
            (send, MessagesIntent::CancelNew),
            size,
        ))
        .child(action(
            t,
            ("new-group-create", word(l, W::Create)),
            (ButtonKind::Primary, form.busy),
            (send, MessagesIntent::CreateGroup),
            size,
        ));
    col()
        .key("new-group")
        .role("form")
        .label(word(l, W::NewGroup))
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .gap(s.md)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(s.lg)
        .child(field)
        .child(visibility)
        .child(agents)
        .children(prompt)
        .child(section(
            t,
            ("new-group-invitees", word(l, W::Invite)),
            rows,
            (size, word(l, W::NoPeople)),
        ))
        .children(problem)
        .children(failed)
        .child(steps)
}
