//! The collab parts drawn: the session's notice, the presence faces, and the
//! remote carets and selections painted over a block's text.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone, ConnectionStrip, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::text::TextHighlight;
use systemprompt_ui_components::theme::rune::{Color, El, col, el, row};
use systemprompt_ui_components::typography;

use super::access::PresenceMode;
use super::marks::CollabMark;
use super::notice::CollabNotice;
use super::presence::CollabFace;
use super::words::CollabWords as W;
use super::{CollabIntent, CollabSend};
use crate::drive::touch_target;
use crate::look;

const NOTICE_KEY: &str = "collab-notice";

// Why: past three faces the bar says how many more, as dynapps does.
const FACES: usize = 3;

const fn callout(notice: CollabNotice) -> Option<(CalloutTone, W)> {
    match notice {
        CollabNotice::Revoked => Some((CalloutTone::Danger, W::RevokedCause)),
        CollabNotice::Refused => Some((CalloutTone::Warning, W::RefusedCause)),
        CollabNotice::AccessChanged => Some((CalloutTone::Warning, W::AccessChangedCause)),
        _ => None,
    }
}

pub fn collab_notice<S: 'static>(
    t: &Tokens,
    locale: Locale,
    notice: CollabNotice,
    (size, send): (SizeClass, CollabSend<S>),
) -> El {
    let said = notice.say(locale);
    let body = if notice == CollabNotice::Unavailable {
        // Why: the instance refused the session to this sign-in, so the way
        // on is the person's own, offered here and not in a browser.
        let sign_in = ButtonProps::new("collab-sign-in", W::SignIn.text(locale))
            .kind(ButtonKind::Secondary)
            .size(ButtonSize::Small)
            .view(t, move |s: &mut S| send(s, CollabIntent::SignIn))
            .min_h(look::control_height(t, size).max(touch_target(t, size)));
        col()
            .w_full()
            .gap(t.layout.space.xs)
            .child(
                Callout::new(
                    "collab-callout",
                    CalloutTone::Info,
                    said,
                    W::UnavailableCause.text(locale),
                )
                .size_class(size)
                .build(t),
            )
            .child(sign_in)
    } else if let Some((tone, cause)) = callout(notice) {
        Callout::new("collab-callout", tone, said, cause.text(locale))
            .size_class(size)
            .build(t)
    } else if matches!(
        notice,
        CollabNotice::Offline { .. } | CollabNotice::Reconnecting
    ) {
        // Why: the retry is a kit button of its own, at the touch height the
        // size class needs; the strip's own action is a small one.
        let retry = ButtonProps::new("collab-retry", W::TryNow.text(locale))
            .kind(ButtonKind::Secondary)
            .size(ButtonSize::Small)
            .view(t, move |s: &mut S| send(s, CollabIntent::RetryNow))
            .min_h(look::control_height(t, size).max(touch_target(t, size)));
        col()
            .w_full()
            .gap(t.layout.space.xs)
            .child(ConnectionStrip::new(said).size_class(size).build(t))
            .child(retry)
    } else {
        InlineNotice::new("collab-status", said)
            .size_class(size)
            .build(t)
    };
    el().key(NOTICE_KEY).w_full().child(body)
}

const fn state_word(mode: PresenceMode) -> W {
    match mode {
        PresenceMode::Editing => W::Editing,
        PresenceMode::Commenting => W::Commenting,
        PresenceMode::Viewing => W::Viewing,
    }
}

fn face_label(locale: Locale, face: &CollabFace) -> String {
    let name = if face.assistant {
        W::Assistant.say(locale, &[("name", &face.name)])
    } else {
        face.name.clone()
    };
    let state = state_word(face.mode).text(locale);
    face.place.as_ref().map_or_else(
        || W::Face.say(locale, &[("name", &name), ("state", state)]),
        |place| {
            W::FacePlace.say(
                locale,
                &[("name", &name), ("state", state), ("place", place)],
            )
        },
    )
}

pub fn presence_faces(
    t: &Tokens,
    locale: Locale,
    faces: &[CollabFace],
    size: SizeClass,
) -> Option<El> {
    if faces.is_empty() {
        return None;
    }
    let names: Vec<String> = faces.iter().map(|f| face_label(locale, f)).collect();
    let label = W::HereNow.say(locale, &[("names", &names.join(", "))]);
    let mut group = row()
        .key("collab-presence")
        .role("group")
        .label(label)
        .gap(t.layout.space.xxs)
        .center_y()
        .children(faces.iter().zip(&names).take(FACES).map(|(face, name)| {
            el().key(format!("collab-face-{}", face.row))
                .label(name.clone())
                .child(Avatar::new(face.user.as_str(), face.name.clone()).build(t))
        }));
    let more = faces.len().saturating_sub(FACES);
    if more > 0 {
        let text = W::MoreHere.say(locale, &[("count", &more.to_string())]);
        group = group.child(typography::meta(t, size, text).a11y_hidden());
    }
    Some(group)
}

fn tint(t: &Tokens, mark: &CollabMark) -> (Color, Color) {
    let id = mark.tint_id();
    (Avatar::tint(t, id), Avatar::ink(t, id))
}

// Why: a remote caret sits between two characters; it is drawn as a ring
// around the character after it, or the one before it at the block's end.
fn caret_range(text: &str, at: usize) -> Option<std::ops::Range<usize>> {
    let at = at.min(text.len());
    let at = (0..=at).rev().find(|i| text.is_char_boundary(*i))?;
    if let Some(c) = text[at..].chars().next() {
        return Some(at..at + c.len_utf8());
    }
    let c = text[..at].chars().next_back()?;
    Some(at - c.len_utf8()..at)
}

pub fn with_remote_marks(t: &Tokens, mut block: El, text: &str, marks: &[CollabMark]) -> El {
    for mark in marks {
        let (fill, ink) = tint(t, mark);
        if let Some(range) = &mark.selection {
            block = block.text_highlight(TextHighlight::new(range.clone(), fill).color(ink));
        }
        if let Some(range) = caret_range(text, mark.caret) {
            block = block.text_highlight(
                TextHighlight::new(range, t.kit.c.bg_base).ring(fill, t.layout.edge),
            );
        }
    }
    block
}

// Why: the names of who is in a block, in their colours, beside it; the
// painted marks alone say nothing to a reader.
pub fn caret_tags(t: &Tokens, locale: Locale, marks: &[CollabMark], size: SizeClass) -> Option<El> {
    if marks.is_empty() {
        return None;
    }
    let tags = marks.iter().map(|mark| {
        let (fill, ink) = tint(t, mark);
        el().key(format!("collab-caret-{}", mark.key.row()))
            .label(W::CaretHere.say(locale, &[("name", &mark.name)]))
            .fill(fill)
            .radius(t.layout.control_radius)
            .px(t.layout.space.xxs)
            .child(typography::meta(t, size, mark.name.clone()).color(ink))
    });
    Some(
        row()
            .key("collab-carets")
            .gap(t.layout.space.xxs)
            .center_y()
            .children(tags),
    )
}
