//! The instance pill for the title bar or the sidebar's head: the active
//! instance's status dot and name, with the few words saying how it stands.
//! A press opens the kit's menu, listing the other instances to switch to
//! (each with its own dot) and Manage instances, which opens the page.

use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, HasPopup, row};
use systemprompt_ui_components::typography;

use super::words::AccountsWords as W;
use super::{AccountsIntent, Dispatch, PillInstance, PillModel, status};
use crate::governance::touch_height;

pub const PILL_KEY: &str = "instance-pill";

fn tone_of(model: &PillModel) -> systemprompt_ui_components::feedback::Tone {
    use systemprompt_ui_components::feedback::Tone;
    match &model.current {
        None => Tone::Neutral,
        Some(c) if model.ending_soon && c.status == super::InstanceStatus::SignedIn => {
            Tone::Warning
        },
        Some(c) => status::tone(&c.status),
    }
}

fn trigger<S: 'static>(t: &Tokens, model: &PillModel, size: SizeClass, send: Dispatch<S>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let l = model.locale;
    let (name, short) = model.current.as_ref().map_or_else(
        || (W::PillNone.text(l).to_owned(), W::PillNone.text(l)),
        |c| {
            (
                c.label.clone(),
                status::short(&c.status, model.ending_soon).text(l),
            )
        },
    );
    let label = W::PillLabel.say(l, &[("label", &name), ("status", short)]);
    let pill = row()
        .key(PILL_KEY)
        .role("button")
        .label(label)
        .has_popup(HasPopup::Menu)
        .expanded(model.open)
        .focusable(true)
        .min_h(touch_height(t, size))
        .min_w(s.none)
        .shrink()
        .px(s.sm)
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .hover_fill(k.c.hover)
        .on_press(move |st: &mut S| send(st, AccountsIntent::TogglePill))
        .child(
            StatusDot::new("instance-pill-dot", tone_of(model), short)
                .build(t)
                .a11y_hidden(),
        )
        .child(
            typography::body_strong(t, size, name)
                .truncate()
                .shrink()
                .min_w(s.none)
                .a11y_hidden(),
        );
    // Why: a phone's head has room for the name alone; the dot says the rest.
    let pill = if size.is_compact() {
        pill
    } else {
        pill.child(typography::meta(t, size, short).a11y_hidden())
    };
    k.interactive(pill)
        .focus_ring(s.xxs, s.none, k.c.border_focus)
}

fn switch<S: 'static>(t: &Tokens, other: &PillInstance, l: Locale, send: Dispatch<S>) -> MenuItem {
    let id = other.id.clone();
    let key = format!("instance-pill-switch-{}", other.id.as_str());
    let words = status::short(&other.status, false).text(l);
    MenuItem::new(key.clone(), W::SwitchTo.say(l, &[("label", &other.label)]))
        .lead(StatusDot::new(format!("{key}-dot"), status::tone(&other.status), words).build(t))
        .description(words)
        .on_select(move |st: &mut S| send(st, AccountsIntent::Activate(id.clone())))
}

// Why: the menu mounts in `layer`, the overlay the host places at its
// root.
pub fn instance_pill<S: 'static>(
    t: &Tokens,
    model: &PillModel,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let l = model.locale;
    let mut menu = Menu::new(
        "instance-pill-menu",
        W::PillMenu.text(l),
        trigger(t, model, size, send),
    )
    .open(model.open)
    .row_height(size.is_compact().then(|| touch_height(t, size)))
    .on_close(move |st: &mut S| send(st, AccountsIntent::ClosePill));
    for other in &model.others {
        menu = menu.item(switch(t, other, l, send));
    }
    if !model.others.is_empty() {
        menu = menu.separator("instance-pill-menu-end");
    }
    menu.item(
        MenuItem::new("instance-pill-manage", W::Manage.text(l))
            .on_select(move |st: &mut S| send(st, AccountsIntent::OpenInstances)),
    )
    .build(t, layer)
}
