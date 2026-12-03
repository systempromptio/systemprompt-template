//! The uploads in flight, one row each: the file's name and what became of
//! it, a progress bar while it sends, and cancel, retry or dismiss.

use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::indicators::ProgressBar;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography::{body, caption};

use super::model_edits::{BrowserUpload, UploadState};
use super::strings::BrowserWords as W;
use super::{BrowserIntent, Send};

fn words(upload: &BrowserUpload, locale: Locale) -> String {
    let name = [("name", upload.name.as_str())];
    match &upload.state {
        UploadState::Sending { .. } => W::Uploading.say(locale, &name),
        UploadState::Done => W::Uploaded.say(locale, &name),
        UploadState::Failed { cause } => {
            W::UploadFailed.say(locale, &[("name", &upload.name), ("cause", cause)])
        },
    }
}

fn one<S: 'static>(
    t: &Tokens,
    upload: &BrowserUpload,
    (size, locale): (SizeClass, Locale),
    send: Send<S>,
) -> El {
    let key = format!("browser-upload-{}", upload.id.as_str());
    let name = [("name", upload.name.as_str())];
    let id = upload.id.clone();
    let (glyph, label, intent): (_, String, BrowserIntent) = match upload.state {
        UploadState::Sending { .. } => (
            &kit_glyphs::CLOSE,
            W::CancelUpload.say(locale, &name),
            BrowserIntent::CancelUpload(id),
        ),
        UploadState::Failed { .. } => (
            &glyphs::REFRESH,
            W::RetryUpload.say(locale, &name),
            BrowserIntent::RetryUpload(id),
        ),
        UploadState::Done => (
            &kit_glyphs::CLOSE,
            W::DismissUpload.say(locale, &name),
            BrowserIntent::DismissUpload(id),
        ),
    };
    let act = IconButtonProps::new(format!("{key}-act"), glyph, label)
        .kind(IconButtonKind::Ghost)
        .view(t, move |s: &mut S| send(s, intent.clone()));
    let act = super::items::touch(t, act, size);
    let said = words(upload, locale);
    let mut text = col()
        .grow(1.0)
        .shrink()
        .min_w(t.layout.space.none)
        .gap(t.layout.space.xxs)
        .child(body(t, size, said.clone()).truncate_middle());
    if let UploadState::Sending { fraction } = upload.state {
        text = text.child(
            ProgressBar::new(format!("{key}-progress"))
                .fraction(fraction)
                .label(said.clone())
                .build(t),
        );
    }
    row()
        .key(key)
        .role("listitem")
        .label(said)
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(text)
        .child(act)
}

pub(super) fn uploads<S: 'static>(
    t: &Tokens,
    list: &[BrowserUpload],
    (size, locale): (SizeClass, Locale),
    send: Send<S>,
) -> Option<El> {
    if list.is_empty() {
        return None;
    }
    Some(
        col()
            .key("browser-uploads")
            .role("list")
            .label(W::Uploads.text(locale))
            .live_region(LiveRegion::Polite)
            .w_full()
            .gap(t.layout.space.xs)
            .child(caption(t, size, W::Uploads.text(locale)).a11y_hidden())
            .children(list.iter().map(|u| one(t, u, (size, locale), send))),
    )
}
