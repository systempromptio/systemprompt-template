//! The bar's icon actions: inline ghost buttons, the toggled ones pressed,
//! or folded into one More menu below Regular.

use super::PageHeadWords;
use crate::icon_button::{IconButtonKind, IconButtonProps};
use crate::locale::{Catalogue, Locale};
use crate::menu::{Menu, MenuItem};
use crate::shortcut::{Platform, format};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::El;
use crate::toolbar::Tool;

pub(super) fn action_button<S: 'static, I: Clone + 'static>(
    t: &Tokens,
    tool: &Tool<I>,
    on_intent: impl Fn(&mut S, I) + 'static,
) -> El {
    let intent = tool.intent.clone();
    let button = IconButtonProps::new(tool.key.clone(), tool.icon, tool.label.clone())
        .kind(IconButtonKind::Ghost)
        .disabled(tool.disabled)
        .pressed(tool.toggled.unwrap_or(false))
        .view(t, move |st: &mut S| on_intent(st, intent.clone()));
    crate::toolbar::badged(t, tool, SizeClass::Regular, button)
}

pub(super) fn more_menu<S: 'static, I: Clone + 'static>(
    t: &Tokens,
    layer: &mut Vec<El>,
    (locale, size, open): (Locale, SizeClass, bool),
    actions: &[Tool<I>],
    (on_intent, on_more): (
        impl Fn(&mut S, I) + Clone + 'static,
        impl Fn(&mut S, bool) + Clone + 'static,
    ),
) -> El {
    let label = PageHeadWords::MoreActions.text(locale);
    let toggle = on_more.clone();
    let trigger = IconButtonProps::new("more", &crate::glyphs::MORE, label)
        .kind(IconButtonKind::Ghost)
        .expanded(open)
        .view(t, move |st: &mut S| toggle(st, !open))
        .min_h(size.hit_target(t))
        .min_w(size.hit_target(t));
    let mut menu = Menu::new("more-menu", label, trigger)
        .open(open)
        .row_height(size.is_compact().then(|| size.hit_target(t)))
        .on_close(move |st: &mut S| on_more(st, false));
    for tool in actions {
        let mut item = MenuItem::new(tool.key.clone(), crate::toolbar::labelled(tool))
            .icon(tool.icon)
            .disabled(tool.disabled);
        if let Some(on) = tool.toggled {
            item = item.checked(on);
        }
        if let Some(binding) = &tool.shortcut {
            item = item.shortcut(format(binding, Platform::current()));
        }
        let intent = tool.intent.clone();
        let send = on_intent.clone();
        menu = menu.item(item.on_select(move |st: &mut S| send(st, intent.clone())));
    }
    menu.build(t, layer)
}
