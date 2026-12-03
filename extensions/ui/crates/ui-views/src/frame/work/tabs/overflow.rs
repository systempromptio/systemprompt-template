//! The one menu at the strip's end that lists the tabs it has no room for.

use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_components::glyphs;

use super::words::TabWords;
use super::{DocTabs, TabIntent};
use crate::transcript::RowRef;

pub(super) fn overflow<S: 'static>(
    t: &Tokens,
    tabs: &DocTabs,
    rest: &[usize],
    send: fn(&mut S, TabIntent),
    layer: &mut Vec<El>,
) -> El {
    let l = tabs.locale;
    let count = rest.len().to_string();
    let label = TabWords::More.say(l, &[("count", count.as_str())]);
    let trigger = IconButtonProps::new("doc-tab-more", &glyphs::MORE, label.clone())
        .kind(IconButtonKind::Ghost)
        .expanded(tabs.overflow)
        .view(t, move |s: &mut S| send(s, TabIntent::ToggleOverflow));
    let mut menu = Menu::new("doc-tab-overflow", label, trigger)
        .open(tabs.overflow)
        .on_close(move |s: &mut S| send(s, TabIntent::ToggleOverflow));
    for i in rest {
        let doc = &tabs.tabs[*i];
        let row = RowRef(doc.id.as_str().to_owned());
        menu = menu.item(
            MenuItem::new(
                format!("doc-tab-more-{}", doc.id.as_str()),
                doc.title.clone(),
            )
            .on_select(move |s: &mut S| send(s, TabIntent::Select(row.clone()))),
        );
    }
    menu.build(t, layer)
}
