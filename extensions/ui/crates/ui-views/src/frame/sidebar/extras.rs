//! What a session list shows beyond core's rows: the approvals each
//! session waits on (drawn on its row), a list kept after a failed refresh
//! (one quiet line over it, saying when and why), and a last row that loads
//! the next page, busy while it loads, the account menu on the foot's
//! instance control, the open sessions at the list's head with their menus,
//! and whether Home is the page. The default shows none of them, so a host that
//! passes it draws the list it always did.

use crate::frame::strings::FrameWords;
use std::collections::BTreeMap;

use systemprompt_ui_components::locale::{Catalogue, Locale};

use systemprompt_models::session::SessionId;
use systemprompt_models::session::time::Ago;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::super::account_menu::AccountMenu;
use super::super::app_menu::AppMenu;
use super::super::{SizeClass, row_height};
use super::foot::MoreDestinations;
use super::open::{OpenMenu, OpenSession};
use super::{leaf_inset, nav};
use crate::governance::stale_line;

/// Whether more of the list can be read, and whether it is being read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoreRows {
    Ready,
    Loading,
}

/// What the list shows beyond core's rows; see the module.
///
/// `load_more` is what the last row's press asks of the host. `account_menu`
/// turns the foot's instance control into the account menu's trigger, and
/// `open_menu` gives each open session its session menu; both are drawn by
/// [`sidebar_layered`](super::sidebar_layered), which has the overlay layer.
/// `open` is the open sessions in the order the host walks them, `home` draws
/// Home selected while it is the page, and `app_menu` puts the app menu in the
/// head, drawn by `sidebar_layered` too. `more_destinations` puts the
/// destinations not pinned behind one More row in the foot.
#[derive(Debug)]
pub struct ListExtras<S> {
    pub pending: BTreeMap<SessionId, u32>,
    pub stale: Option<(Ago, String)>,
    pub more: Option<MoreRows>,
    pub load_more: Option<fn(&mut S)>,
    pub account_menu: Option<AccountMenu<S>>,
    pub open: Vec<OpenSession>,
    pub open_menu: Option<OpenMenu<S>>,
    pub home: bool,
    pub app_menu: Option<AppMenu<S>>,
    pub more_destinations: Option<MoreDestinations<S>>,
}

impl<S> Default for ListExtras<S> {
    fn default() -> Self {
        Self {
            pending: BTreeMap::new(),
            stale: None,
            more: None,
            load_more: None,
            account_menu: None,
            open: Vec::new(),
            open_menu: None,
            home: false,
            app_menu: None,
            more_destinations: None,
        }
    }
}

impl<S> ListExtras<S> {
    #[must_use]
    pub fn pending_for(&self, id: &SessionId) -> u32 {
        self.pending.get(id).copied().unwrap_or(0)
    }
}

pub(super) fn stale(t: &Tokens, at: Ago, cause: &str, size: SizeClass) -> El {
    stale_line(t, "sessions-stale", at, cause, size).px(leaf_inset(t) + t.layout.space.xs)
}

// Why: the last row of the list, a plain row in the list's own anatomy,
// so the page after it lands under it with nothing moving.
pub(super) fn more<S: 'static>(
    t: &Tokens,
    more: MoreRows,
    load: Option<fn(&mut S)>,
    size: SizeClass,
    locale: Locale,
) -> El {
    let k = &t.kit;
    let loading = more == MoreRows::Loading;
    let words = if loading {
        FrameWords::LoadingMore.text(locale)
    } else {
        FrameWords::LoadMore.text(locale)
    };
    let el = row()
        .key("sessions-more")
        .role("button")
        .label(words)
        .busy(loading)
        .w_full()
        .min_h(row_height(t, size))
        .pl(leaf_inset(t))
        .center_y()
        .radius(t.layout.control_radius)
        .child(
            text(words)
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_muted)
                .a11y_hidden(),
        );
    match load.filter(|_| !loading) {
        Some(load) => nav::live(t, el).on_press(move |state: &mut S| load(state)),
        None => el.disabled(loading),
    }
}
