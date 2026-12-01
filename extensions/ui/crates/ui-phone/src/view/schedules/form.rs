//! The create form, opened in place under the schedules: a name and a
//! prompt, the agent and the cadence as choices with a check on the chosen
//! one, and Create, held in flight until the instance saves it. Before it
//! opens it is one New schedule row.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow, glyphs};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, Haptic, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;

use super::super::Ctx;
use super::super::nav::glyph_box;
use crate::clock::cadence;
use crate::model::Cadence;
use crate::state::PhoneState;

fn choice(
    c: &Ctx<'_>,
    (key, words): (String, String),
    chosen: bool,
    choose: impl Fn(&mut PhoneState) + 'static,
) -> El {
    let t = c.t;
    let mut item = GroupedRow::new(key, words.clone()).label(words);
    if chosen {
        item = item.trailing(
            icon(&kit_glyphs::CHECK, t.icons.md)
                .color(t.phone.signal)
                .a11y_hidden(),
        );
    }
    item.on_press_tx(move |s: &mut PhoneState, tx| {
        if !chosen {
            tx.haptic(Haptic::Selection);
        }
        choose(s);
    })
    .build(t)
    .role("radio")
    .checked(chosen)
}

fn agents(c: &Ctx<'_>, s: &PhoneState) -> El {
    let t = c.t;
    let chosen = s.schedule_agent();
    if s.chat.agents.is_empty() {
        return text("No agent is available to run a schedule yet.")
            .key("schedule-no-agents")
            .font(t.kit.ty.ui)
            .color(t.phone.text_tertiary)
            .wrap()
            .px(t.layout.space.md);
    }
    let rows = s.chat.agents.iter().map(|agent| {
        let picked = agent.clone();
        choice(
            c,
            (format!("schedule-agent-{agent}"), agent.clone()),
            chosen.as_deref() == Some(agent.as_str()),
            move |s: &mut PhoneState| s.choose_schedule_agent(picked.clone()),
        )
    });
    GroupedCard::new("schedule-agents", grouped::inset(t, None))
        .rows(rows)
        .build(t)
        .role("radiogroup")
        .label("Agent")
}

fn cadences(c: &Ctx<'_>, s: &PhoneState) -> El {
    let rows = Cadence::ALL.into_iter().map(|each| {
        choice(
            c,
            (each.key().to_owned(), cadence(each.cron())),
            s.schedule_form.cadence == each,
            move |s: &mut PhoneState| s.choose_cadence(each),
        )
    });
    GroupedCard::new("schedule-cadences", grouped::inset(c.t, None))
        .rows(rows)
        .build(c.t)
        .role("radiogroup")
        .label("When it runs")
}

fn buttons(c: &Ctx<'_>, s: &PhoneState) -> El {
    let t = c.t;
    let creating = s.schedules.creating;
    row()
        .key("schedule-form-actions")
        .w_full()
        .gap(t.layout.space.sm)
        .center_y()
        .child(super::super::touch(
            ButtonProps::new("schedule-create", "Create")
                .size(super::super::control(c.size))
                .kind(ButtonKind::Primary)
                .busy(creating)
                .disabled(creating || !s.schedule_ready())
                .view(t, PhoneState::create_schedule),
            c,
        ))
        .child(super::super::touch(
            ButtonProps::new("schedule-cancel", "Cancel")
                .size(super::super::control(c.size))
                .kind(ButtonKind::Ghost)
                .view(t, PhoneState::close_schedule_form),
            c,
        ))
}

/// The New schedule row, or the open form.
pub fn section(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let t = c.t;
    let form = &s.schedule_form;
    if !form.open {
        return vec![
            GroupedCard::new(
                "schedule-new-card",
                grouped::inset(t, Some(Avatar::default_side(t))),
            )
            .rows([GroupedRow::new("schedule-new", "New schedule")
                .leading(glyph_box(c, &glyphs::COMPOSE))
                .label("New schedule")
                .on_press(PhoneState::open_schedule_form)
                .build(t)])
            .build(t),
        ];
    }
    vec![
        grouped::section_label(t, "schedule-form-heading", "New schedule"),
        TextFieldProps::new("schedule-name", "Name")
            .placeholder("Morning triage")
            .view(t, &form.name, |s: &mut PhoneState| {
                &mut s.schedule_form.name
            }),
        TextFieldProps::new("schedule-prompt", "Prompt")
            .placeholder("What the agent does each time it runs")
            .view(t, &form.prompt, |s: &mut PhoneState| {
                &mut s.schedule_form.prompt
            }),
        grouped::section_label(t, "schedule-agent-heading", "Agent"),
        agents(c, s),
        grouped::section_label(t, "schedule-cadence-heading", "When it runs"),
        cadences(c, s),
        buttons(c, s),
    ]
}
