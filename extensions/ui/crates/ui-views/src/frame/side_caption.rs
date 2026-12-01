//! The title bar over side tabs: the top strip's caption with the tabs,
//! Home and New session moved to the side strip. The drag region, the
//! window controls' space, the app menu (with the menu bar's titles at
//! Wide), the trailing tools and the sync status stay.

use systemprompt_ui_components::surface::{self, Material};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, row};

use super::app_menu::menus;
use super::status::{retry, status_button};
use super::tab_tools::tab_tools;
use super::{Dispatch, SizeClass, TabStrip, strings, title_bar_height};

pub fn side_caption<S: 'static>(
    t: &Tokens,
    strip: &TabStrip<'_, S>,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let s = &t.layout.space;
    let lead = if strip.status.window_controls > s.none {
        strip.status.window_controls
    } else {
        s.xs
    };
    let mut bar = row()
        .key("titlebar")
        .role("banner")
        .label(strings::TITLE_BAR)
        .w_full()
        .h(title_bar_height(t))
        .pr(s.xs)
        .gap(s.xxs)
        .center_y()
        .window_drag()
        .child(
            el().key("window-controls")
                .role("group")
                .label(strings::WINDOW_CONTROLS)
                .w(lead)
                .a11y_hidden(),
        )
        .children(menus(t, strip, size, send, layer))
        .child(el().key("spacer").grow(1.0))
        .children(tab_tools(t, &strip.status, size, send));
    if let Some(sync) = strip.status.sync
        && strip.signed_in
    {
        bar = bar
            .child(status_button(
                t,
                sync,
                strip.status.status_open,
                false,
                size,
                send,
            ))
            .children(retry(t, sync, strip.status.key_review, size, send));
    }
    surface::material(t, bar, Material::Chrome)
}
