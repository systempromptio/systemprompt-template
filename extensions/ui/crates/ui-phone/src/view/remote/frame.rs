//! What every remote page shares: the header with its way back (drawn only
//! for a host with no bar of its own; the phone shell's chrome owns both), the
//! scrolling column, the words, buttons over the remote state, and the
//! loading, offline, refused and failed states of a listing.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs::CHEVRON_LEFT;
use systemprompt_ui_components::locale::{Arg, Catalogue};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography::{TextRole, page_title, role};

use super::super::{Ctx, control, touch};
use super::words::PhoneRemoteWords as W;
use crate::state::remote::{PhoneRemoteHost, PhoneRemoteLoad, PhoneRemoteState, RemoteScreen};

pub(super) fn word(r: &PhoneRemoteState, key: W) -> &'static str {
    key.text(r.locale)
}

pub(super) fn say(r: &PhoneRemoteState, key: W, args: &[Arg<'_>]) -> String {
    key.say(r.locale, args)
}

pub(super) fn title(r: &PhoneRemoteState) -> String {
    match r.screen {
        RemoteScreen::Pair => word(r, W::PairTitle).to_owned(),
        RemoteScreen::Desktops => word(r, W::Title).to_owned(),
        RemoteScreen::Sessions => {
            desktop_name(r).unwrap_or_else(|| word(r, W::Sessions).to_owned())
        },
        RemoteScreen::Session => r
            .session
            .as_ref()
            .map_or_else(|| word(r, W::Opening).to_owned(), |s| s.row.title.clone()),
    }
}

pub(super) fn desktop_name(r: &PhoneRemoteState) -> Option<String> {
    let id = r.desktop.as_ref()?;
    r.desktops
        .iter()
        .find(|d| &d.id == id)
        .map(|d| d.name.clone())
}

pub(super) fn press<S: PhoneRemoteHost>(
    f: impl Fn(&mut PhoneRemoteState) + 'static,
) -> impl Fn(&mut S) + 'static {
    move |s: &mut S| f(s.remote())
}

pub(super) fn button<S: PhoneRemoteHost>(
    c: &Ctx<'_>,
    (key, label): (String, &str),
    kind: ButtonKind,
    f: impl Fn(&mut PhoneRemoteState) + 'static,
) -> El {
    touch(
        ButtonProps::new(key, label)
            .size(control(c.size))
            .kind(kind)
            .view(c.t, press::<S>(f)),
        c,
    )
}

// Why: one muted line in a list's place, said as a status.
pub(super) fn status(c: &Ctx<'_>, key: &str, words: String, busy: bool) -> El {
    role(c.t, c.size, TextRole::Body, words.clone())
        .key(key.to_owned())
        .role("status")
        .label(words)
        .busy(busy)
        .color(c.t.phone.text_tertiary)
        .wrap()
        .w_full()
}

// Why: a listing that is not ready, drawn the same way on every page.
pub(super) fn not_ready<S: PhoneRemoteHost>(
    c: &Ctx<'_>,
    r: &PhoneRemoteState,
    key: &str,
    load: &PhoneRemoteLoad,
) -> Option<El> {
    let notice = |message: String| {
        InlineNotice::new(format!("{key}-notice"), message)
            .size_class(c.size)
            .action(word(r, W::Retry), press::<S>(PhoneRemoteState::reload))
            .build(c.t)
    };
    match load {
        PhoneRemoteLoad::Ready => None,
        PhoneRemoteLoad::Loading => Some(status(
            c,
            &format!("{key}-loading"),
            word(r, W::Loading).to_owned(),
            true,
        )),
        PhoneRemoteLoad::Offline => Some(notice(word(r, W::Offline).to_owned())),
        PhoneRemoteLoad::Refused => Some(notice(word(r, W::Refused).to_owned())),
        PhoneRemoteLoad::Failed(why) => Some(notice(say(r, W::LoadFailed, &[("why", why)]))),
    }
}

fn header<S: PhoneRemoteHost>(c: &Ctx<'_>, r: &PhoneRemoteState, back: bool) -> El {
    let sp = &c.t.layout.space;
    let mut head = row().key("remote-head").w_full().gap(sp.sm).center_y();
    if back {
        head = head.child(touch(
            ButtonProps::new("remote-back", word(r, W::Back))
                .size(control(c.size))
                .kind(ButtonKind::Ghost)
                .glyph(&CHEVRON_LEFT)
                .view(c.t, press::<S>(PhoneRemoteState::back)),
            c,
        ));
    }
    head.child(page_title(c.t, c.size, title(r)).role("heading").shrink())
}

// Why: Compact keeps the page to the edge; Regular and Wide inset it.
pub(super) fn page<S: PhoneRemoteHost>(
    c: &Ctx<'_>,
    r: &PhoneRemoteState,
    (key, back): (&str, bool),
    children: Vec<El>,
    dock: Option<El>,
) -> El {
    let sp = &c.t.layout.space;
    let inset = if c.size.is_compact() { sp.md } else { sp.xl };
    let mut body = col()
        .key("remote-body")
        .w_full()
        .pt(sp.sm)
        .pb(sp.lg)
        .gap(sp.md);
    if !S::CHROME {
        body = body.child(header::<S>(c, r, back));
    }
    let body = body.children(children);
    let mut page = col()
        .key(key.to_owned())
        .w_full()
        .h_full()
        .px(inset)
        .fill(c.t.phone.grouped_canvas)
        .child(
            col()
                .key("remote-scroll-box")
                .w_full()
                .grow(1.0)
                .min_h(sp.none)
                .child(
                    ScrollArea::new(format!("{key}-scroll"))
                        .label(title(r))
                        .child(body)
                        .build(c.t),
                ),
        );
    if let Some(dock) = dock {
        page = page.child(super::super::keyboard_lift(dock, c));
    } else {
        page = page.pb(c.insets.lift());
    }
    page
}
