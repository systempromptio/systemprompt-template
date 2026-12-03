//! The update part of About: the version, its channel and rollout group,
//! the update button whose words follow the status, the sentence under it,
//! and Support, as `DynWork`'s About draws them.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography;

use super::words::UpdateFlowWords as W;
use super::{UpdateAboutModel, UpdateAboutStatus as St, UpdateFlowIntent as I};
use crate::governance::touch_height;

pub const UPDATE_ABOUT_KEY: &str = "update-about";

fn fact(t: &Tokens, size: SizeClass, key: &str, (name, value): (&str, &str)) -> El {
    row()
        .key(key.to_owned())
        .role("group")
        .label(format!("{name}: {value}"))
        .w_full()
        .gap(t.layout.space.sm)
        .child(
            typography::meta(t, size, name.to_owned())
                .key("name")
                .a11y_hidden(),
        )
        .child(
            typography::body(t, size, value.to_owned())
                .key("value")
                .a11y_hidden(),
        )
}

const fn button(status: &St) -> (W, Option<I>, bool) {
    match status {
        St::Checking | St::Downloading { .. } => (W::AboutChecking, None, true),
        St::Available { install: true, .. } => (W::AboutInstall, Some(I::RestartNow), false),
        St::Available { install: false, .. } => (W::AboutDownload, Some(I::DownloadPage), false),
        St::Hidden | St::Idle | St::Current | St::Failed => (W::AboutCheck, Some(I::Check), false),
    }
}

fn sentence(model: &UpdateAboutModel, l: Locale) -> Option<String> {
    let app = model.app.as_str();
    Some(match &model.status {
        St::Current => W::AboutCurrent.say(l, &[("app", app)]),
        St::Failed => W::AboutFailed.say(l, &[("app", app)]),
        St::Downloading { version } => {
            W::AboutDownloadingVersion.say(l, &[("version", version.as_str())])
        },
        St::Available { version, .. } => W::AboutAvailable.say(l, &[("version", version.as_str())]),
        St::Hidden | St::Idle | St::Checking => return None,
    })
}

fn update_row<S: 'static>(
    t: &Tokens,
    model: &UpdateAboutModel,
    send: fn(&mut S, I),
    size: SizeClass,
) -> Option<El> {
    if model.status == St::Hidden {
        return None;
    }
    let l = model.locale;
    let (word, intent, busy) = button(&model.status);
    let kind = if matches!(model.status, St::Available { .. }) {
        ButtonKind::Primary
    } else {
        ButtonKind::Secondary
    };
    let press = ButtonProps::new("update-about-action", word.text(l))
        .kind(kind)
        .busy(busy)
        .view(t, move |s: &mut S| {
            if let Some(intent) = intent {
                send(s, intent);
            }
        })
        .min_h(touch_height(t, size));
    let said = sentence(model, l).map(|words| {
        typography::meta(t, size, words)
            .key("update-about-sentence")
            .wrap()
            .live_region(LiveRegion::Polite)
    });
    Some(
        col()
            .key("update-about-update")
            .w_full()
            .gap(t.layout.space.xs)
            .child(press)
            .children(said),
    )
}

#[must_use]
pub fn update_about<S: 'static>(
    t: &Tokens,
    model: &UpdateAboutModel,
    send: fn(&mut S, I),
    size: SizeClass,
) -> El {
    let l = model.locale;
    let mut facts = col()
        .key("update-about-facts")
        .role("group")
        .label(W::AboutFacts.text(l))
        .w_full()
        .gap(t.layout.space.xs)
        .child(fact(
            t,
            size,
            "update-about-version",
            (W::AboutVersion.text(l), &model.version),
        ))
        .child(fact(
            t,
            size,
            "update-about-channel",
            (W::AboutChannel.text(l), &model.channel),
        ));
    if let Some(cohort) = &model.cohort {
        facts = facts.child(fact(
            t,
            size,
            "update-about-cohort",
            (W::AboutCohort.text(l), cohort),
        ));
    }
    col()
        .key(UPDATE_ABOUT_KEY)
        .w_full()
        .gap(t.layout.space.md)
        .child(facts)
        .children(update_row(t, model, send, size))
        .child(
            ButtonProps::new("update-about-support", W::AboutSupport.text(l))
                .kind(ButtonKind::Ghost)
                .view(t, move |s: &mut S| send(s, I::Support))
                .min_h(touch_height(t, size)),
        )
}
