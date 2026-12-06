//! The live line while a paired phone drives a session: which phone, which
//! session, a press to open it and one to stop sharing it.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography;

use super::log::indicator_text;
use super::words::RemoteWords as W;
use super::{LiveShare, RemoteIntent as I, RemotePageModel};
use crate::governance::touch_height;

pub const REMOTE_LIVE_KEY: &str = "remote-live";
pub const REMOTE_INDICATOR_KEY: &str = "remote-indicator";

// Why: with no session driven, the header still says a phone is connected,
// and says nothing once none is.
fn connected(t: &Tokens, model: &RemotePageModel, size: SizeClass) -> Option<El> {
    let words = indicator_text(model)?;
    Some(
        row()
            .key(REMOTE_INDICATOR_KEY)
            .gap(t.layout.space.sm)
            .items_center()
            .live_region(LiveRegion::Polite)
            .child(StatusDot::new("remote-indicator-dot", Tone::Success, words.clone()).build(t))
            .child(typography::body(t, size, words).key("remote-indicator-words")),
    )
}

fn share<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    (i, live): (usize, &LiveShare),
    send: fn(&mut S, I),
    size: SizeClass,
) -> El {
    let l = model.locale;
    let words = W::LiveOne.say(
        l,
        &[
            ("name", live.phone.as_str()),
            ("session", live.title.as_str()),
        ],
    );
    let open = live.session.clone();
    let stop = live.session.clone();
    let press = |key: String, label: &str, kind: ButtonKind| {
        ButtonProps::new(key, label)
            .kind(kind)
            .size(ButtonSize::Small)
    };
    row()
        .key(format!("remote-live-{i}"))
        .w_full()
        .gap(t.layout.space.sm)
        .items_center()
        .child(
            StatusDot::new(format!("remote-live-dot-{i}"), Tone::Accent, words.clone())
                .pulse(true)
                .build(t),
        )
        .child(
            typography::body(t, size, words)
                .key(format!("remote-live-words-{i}"))
                .wrap(),
        )
        .child(
            press(
                format!("remote-live-open-{i}"),
                W::LiveOpen.text(l),
                ButtonKind::Ghost,
            )
            .view(t, move |s: &mut S| send(s, I::OpenShared(open.clone())))
            .min_h(touch_height(t, size)),
        )
        .child(
            press(
                format!("remote-live-stop-{i}"),
                W::StopSharing.text(l),
                ButtonKind::Danger,
            )
            .view(t, move |s: &mut S| send(s, I::StopSharing(stop.clone())))
            .min_h(touch_height(t, size)),
        )
}

#[must_use]
pub fn remote_live<S: 'static>(
    t: &Tokens,
    model: &RemotePageModel,
    send: fn(&mut S, I),
    size: SizeClass,
) -> Option<El> {
    if model.live.is_empty() {
        return connected(t, model, size);
    }
    let shares = model
        .live
        .iter()
        .enumerate()
        .map(|entry| share(t, model, entry, send, size));
    Some(
        col()
            .key(REMOTE_LIVE_KEY)
            .role("group")
            .label(W::LiveTitle.text(model.locale))
            .w_full()
            .gap(t.layout.space.xs)
            .live_region(LiveRegion::Polite)
            .children(shares),
    )
}
