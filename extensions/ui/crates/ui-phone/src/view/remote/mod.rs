//! Remote control on the phone, in one column: pairing with a desktop, the
//! paired desktops, and one desktop's sessions driven from the phone.
//!
//! The pages draw a [`PhoneRemoteState`] for any host state that holds one
//! ([`PhoneRemoteHost`]); a press changes the local state and queues a
//! [`crate::state::remote::PhoneRemoteIntent`] for the join to carry out.

mod act;
mod bindings;
mod blocks;
mod desktops;
mod frame;
pub mod model;
mod needs;
mod pair;
mod session;
mod sessions;
mod words;

pub use bindings::{RemoteKeyIntent, remote_bindings};

use systemprompt_ui_components::theme::rune::El;

use super::Ctx;
use crate::state::remote::{PhoneRemoteHost, PhoneRemoteState, RemoteScreen};

// Why: the one entry a host mounts: the page the state's screen names, drawn
// with the tokens of the size class it is given, whatever tokens the host
// passed, so a Compact page is a touch page.
pub fn remote<S: PhoneRemoteHost>(c: &Ctx<'_>, r: &PhoneRemoteState) -> El {
    let c = &Ctx {
        t: c.size.tokens(c.t),
        ..*c
    };
    match r.screen {
        RemoteScreen::Pair => pair::pair::<S>(c, r),
        RemoteScreen::Desktops => desktops::desktops::<S>(c, r),
        RemoteScreen::Sessions => sessions::sessions::<S>(c, r),
        RemoteScreen::Session => session::session::<S>(c, r),
    }
}

// Why: the drawer's entry to the remote pages, in the phone's language.
#[must_use]
pub(crate) fn remote_nav_label(locale: systemprompt_ui_components::locale::Locale) -> &'static str {
    use systemprompt_ui_components::locale::Catalogue;
    words::PhoneRemoteWords::Title.text(locale)
}

// Why: the page's title, for a host that draws its own header.
#[must_use]
pub fn remote_title(r: &PhoneRemoteState) -> String {
    frame::title(r)
}
