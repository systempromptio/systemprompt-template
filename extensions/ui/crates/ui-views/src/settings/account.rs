//! The account and instance section (who is signed in where, the live
//! governance line, switching and signing out) and the models section (the
//! models the instance offers, one of them the default, saved as it is
//! picked).

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::typography;

use super::save::{in_flight, refusal};
use super::{ModelChoice, SettingsHost, SettingsIntent, SettingsModel, strings};
use crate::governance::{live_line, touch_height};

pub(super) fn fact(t: &Tokens, key: &str, name: &str, value: &str, size: SizeClass) -> El {
    let s = &t.layout.space;
    row()
        .key(key.to_owned())
        .role("group")
        .label(format!("{name}: {value}"))
        .w_full()
        .min_h(touch_height(t, size))
        .gap(s.md)
        .center_y()
        .child(typography::meta(t, size, name.to_owned()).a11y_hidden())
        .child(row().grow(1.0))
        .child(
            typography::body_strong(t, size, value.to_owned())
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
}

pub(super) fn account<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    let s = &t.layout.space;
    let a = model.account;
    let send = host.send;
    let mut facts = col().key("account-facts").w_full().child(fact(
        t,
        "fact-address",
        strings::ADDRESS,
        &a.host,
        size,
    ));
    if let Some(user) = &a.user {
        facts = facts.child(fact(t, "fact-user", strings::USER, user, size));
    }
    if let Some(org) = &a.organisation {
        facts = facts.child(fact(t, "fact-org", strings::ORGANISATION, org, size));
    }
    let actions = row()
        .key("account-actions")
        .w_full()
        .gap(s.sm)
        .child(
            ButtonProps::new("switch-instance", strings::SWITCH)
                .kind(ButtonKind::Secondary)
                .view(t, move |st: &mut S| {
                    send(st, SettingsIntent::SwitchInstance)
                })
                .min_h(touch_height(t, size)),
        )
        .child(
            ButtonProps::new("sign-out", strings::SIGN_OUT)
                .kind(ButtonKind::Danger)
                .view(t, move |st: &mut S| send(st, SettingsIntent::SignOut))
                .min_h(touch_height(t, size)),
        );
    col()
        .key("account")
        .w_full()
        .gap(s.md)
        .child(live_line(t, &a.line, size, host.governance))
        .child(facts)
        .child(actions)
}

fn model_row<S: 'static>(
    t: &Tokens,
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
        .motion(t.motion.control)
        .a11y_hidden();
    let item = row()
        .key(key.clone())
        .role("radio")
        .label(strings::model(&m.name, &m.provider))
        .checked(selected)
        .focusable(true)
        .w_full()
        .min_h(touch_height(t, size))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .radius(k.radius.md)
        .hover_fill(k.c.hover)
        .on_press(move |st: &mut S| send(st, SettingsIntent::SetDefaultModel(id.clone())))
        .child(dot)
        .child(
            typography::body_strong(t, size, m.name.clone())
                .grow(1.0)
                .a11y_hidden(),
        )
        .child(typography::meta(t, size, m.provider.clone()).a11y_hidden());
    k.interactive(item)
        .focus_ring(s.xxs, s.none, k.c.border_focus)
}

pub(super) fn models<S: 'static>(
    t: &Tokens,
    model: &SettingsModel<'_>,
    size: SizeClass,
    host: SettingsHost<S>,
) -> El {
    if model.models.is_empty() {
        return EmptyState::new("models-empty", strings::NO_MODELS)
            .description(strings::NO_MODELS_NEXT)
            .build(t);
    }
    let state = model.saves.get("default-model");
    col()
        .key("models")
        .role("radiogroup")
        .label(strings::DEFAULT_MODEL)
        .w_full()
        .gap(t.layout.space.xxs)
        .children(model.models.iter().map(|m| {
            let selected = model.default_model.as_ref() == Some(&m.id);
            model_row(t, m, selected, size, host)
        }))
        .children(in_flight(t, model, "default-model", &state, size))
        .children(refusal(t, "default-model", &state, size))
}
