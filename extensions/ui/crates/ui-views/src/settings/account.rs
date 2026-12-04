//! The account and instance section (who is signed in where, the live
//! governance line, switching and signing out) and the models section (the
//! models the instance offers, one of them the default, saved as it is
//! picked).

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::acting::ActingAs;
use super::choice::dot;
use super::layout::{card, divided, row_height};
use super::save::{in_flight, refusal};
use super::strings::{self, Words};
use super::{ModelChoice, SettingsHost, SettingsIntent, SettingsModel};
use crate::governance::{live_line, muted_line, touch_height};

// Why: a fact's name holds a column of its own so the value starts beside
// it at the form measure, not at the card's far edge.
const FACT_NAME_WIDTH: f32 = 160.0;

pub(super) fn fact(
    (t, l): (&Tokens, Locale),
    key: &str,
    name: &str,
    value: &str,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    row()
        .key(key.to_owned())
        .role("group")
        .label(strings::fact(l, name, value))
        .w_full()
        .min_h(row_height(t, size))
        .gap(s.md)
        .center_y()
        .child(
            typography::meta(t, size, name.to_owned())
                .w(FACT_NAME_WIDTH)
                .shrink()
                .truncate()
                .a11y_hidden(),
        )
        .child(
            typography::body(t, size, value.to_owned())
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
}

pub(super) fn account<S: 'static>(
    t: &Tokens,
    (model, l): (&SettingsModel<'_>, Locale),
    size: SizeClass,
    host: SettingsHost<S>,
    acting: Option<&ActingAs>,
) -> El {
    let s = &t.layout.space;
    let a = model.account;
    let send = host.send;
    let tl = (t, l);
    let mut rows = vec![fact(
        tl,
        "fact-address",
        Words::Address.text(l),
        &a.host,
        size,
    )];
    if let Some(user) = &a.user {
        rows.push(fact(tl, "fact-user", Words::User.text(l), user, size));
    }
    if let Some(org) = &a.organisation {
        rows.push(fact(tl, "fact-org", Words::Organisation.text(l), org, size));
    }
    let facts = col()
        .key("account-facts")
        .w_full()
        .children(divided(t, "account-facts", rows));
    let touch = |button: El| button.min_h(touch_height(t, size));
    // Why: Sign out stands apart at the trailing edge and quiet, so the
    // destructive action never carries a primary's weight beside Switch.
    let actions = row()
        .key("account-actions")
        .w_full()
        .pt(s.sm)
        .gap(s.sm)
        .center_y()
        .child(touch(
            ButtonProps::new("switch-instance", Words::Switch.text(l))
                .kind(ButtonKind::Secondary)
                .view(t, move |st: &mut S| {
                    send(st, SettingsIntent::SwitchInstance);
                }),
        ))
        .child(row().grow(1.0).a11y_hidden())
        .child(touch(
            ButtonProps::new("sign-out", Words::SignOut.text(l))
                .kind(ButtonKind::DangerQuiet)
                .view(t, move |st: &mut S| send(st, SettingsIntent::SignOut)),
        ));
    col()
        .key("account")
        .w_full()
        .gap(s.md)
        .child(card(
            t,
            "account",
            None,
            vec![live_line(t, &a.line, size, host.governance), facts, actions],
        ))
        .children(acting.map(|row| super::acting::acting(t, (row, l), size, host)))
}

fn model_row<S: 'static>(
    (t, lang): (&Tokens, Locale),
    m: &ModelChoice,
    selected: bool,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let send = host.send;
    let id = m.id.clone();
    let key = format!("model-{}", m.id.as_str());
    let dot = dot(t, format!("{key}-dot"), selected);
    let mut item = row()
        .key(key)
        .role("radio")
        .label(strings::model(lang, &m.name, &m.provider))
        .checked(selected)
        .focusable(true)
        .w_full()
        .min_h(row_height(t, size))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(k.c.hover)
        .on_press(move |st: &mut S| send(st, SettingsIntent::SetDefaultModel(id.clone())))
        .child(dot)
        .child(
            typography::body(t, size, m.name.clone())
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
        .child(typography::meta(t, size, m.provider.clone()).a11y_hidden());
    // Why: the list's one selection style: the selection fill behind the
    // picked row as well as its filled dot.
    if selected {
        item = item
            .fill(t.colors.interaction_selected)
            .focus_selected(true);
    }
    k.interactive(item)
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
}

pub(super) fn models<S: 'static>(
    t: &Tokens,
    (model, l): (&SettingsModel<'_>, Locale),
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    if model.models.is_empty() {
        return muted_line(t, "models-empty", Words::NoModels.text(l), size);
    }
    let state = model.saves.get("default-model");
    let rows = model
        .models
        .iter()
        .map(|m| {
            let selected = model.default_model.as_ref() == Some(&m.id);
            model_row((t, l), m, selected, size, host)
        })
        .collect();
    let list = col()
        .key("models")
        .role("radiogroup")
        .label(Words::DefaultModel.text(l))
        .w_full()
        .children(divided(t, "models", rows))
        .children(in_flight(t, (model, l), "default-model", &state, size))
        .children(refusal((t, l), "default-model", &state, size));
    card(t, "models", Some(Words::DefaultModel.text(l)), vec![list])
}
