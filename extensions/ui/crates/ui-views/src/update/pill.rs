//! The title bar's update pill: one press whose words and tone follow the
//! update's phase, and nothing while the update is quiet or held back.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion};

use super::words::UpdateFlowWords as W;
use super::{UpdateFlowIntent, UpdatePillModel, UpdatePillPhase};
use crate::governance::touch_height;
use crate::remote::clock;

pub const UPDATE_PILL_KEY: &str = "update-pill";

fn says(model: &UpdatePillModel) -> Option<(String, ButtonKind, bool, UpdateFlowIntent)> {
    let l = model.locale;
    let one = |w: W, version: &str| w.say(l, &[("version", version)]);
    Some(match &model.phase {
        UpdatePillPhase::Quiet | UpdatePillPhase::Held { .. } => return None,
        UpdatePillPhase::Available { version } => (
            one(W::PillNew, version),
            ButtonKind::Secondary,
            false,
            UpdateFlowIntent::Open,
        ),
        UpdatePillPhase::Downloading { version, percent } => {
            let words = percent.map_or_else(
                || one(W::PillDownloadingSoon, version),
                |p| {
                    W::PillDownloading.say(
                        l,
                        &[("version", version.as_str()), ("percent", &p.to_string())],
                    )
                },
            );
            (words, ButtonKind::Secondary, false, UpdateFlowIntent::Open)
        },
        UpdatePillPhase::Ready { .. } => (
            W::PillReady.text(l).to_owned(),
            ButtonKind::Primary,
            false,
            UpdateFlowIntent::Open,
        ),
        UpdatePillPhase::Required { seconds_left, .. } => (
            W::PillRequired.say(l, &[("time", &clock(*seconds_left))]),
            ButtonKind::Primary,
            false,
            UpdateFlowIntent::Open,
        ),
        UpdatePillPhase::Installing { .. } => (
            W::PillInstalling.text(l).to_owned(),
            ButtonKind::Secondary,
            true,
            UpdateFlowIntent::Open,
        ),
        UpdatePillPhase::Failed { .. } => (
            W::PillFailed.text(l).to_owned(),
            ButtonKind::Danger,
            false,
            UpdateFlowIntent::Retry,
        ),
    })
}

#[must_use]
pub fn update_pill<S: 'static>(
    t: &Tokens,
    model: &UpdatePillModel,
    send: fn(&mut S, UpdateFlowIntent),
    size: SizeClass,
) -> Option<El> {
    let (label, kind, busy, intent) = says(model)?;
    let pill = ButtonProps::new(UPDATE_PILL_KEY, label)
        .kind(kind)
        .size(ButtonSize::Small)
        .busy(busy)
        .view(t, move |s: &mut S| send(s, intent))
        .min_h(touch_height(t, size))
        .live_region(LiveRegion::Polite);
    Some(pill)
}
