//! How a control shows its save: a quiet Saving with the kit spinner beside
//! it while the change is in flight, and on a refusal a callout under it that
//! says the value went back, why, and what to do. The control itself already
//! shows the value the host rolled back to.

use systemprompt_ui_components::indicators::{Spinner, SpinnerSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, row};
use systemprompt_ui_components::typography;

use super::strings::Words;
use super::{SaveState, SettingsModel};

pub(super) fn in_flight(
    t: &Tokens,
    (model, l): (&SettingsModel<'_>, Locale),
    key: &str,
    state: &SaveState,
    size: SizeClass,
) -> Option<El> {
    if *state != SaveState::Saving {
        return None;
    }
    Some(
        row()
            .key(format!("{key}-saving"))
            .role("status")
            .label(Words::Saving.text(l))
            .live_region(LiveRegion::Polite)
            .busy(true)
            .gap(t.layout.space.xs)
            .center_y()
            .child(
                Spinner::new()
                    .size(SpinnerSize::Small)
                    .reduced_motion(model.reduced_motion)
                    .build(t)
                    .a11y_hidden(),
            )
            .child(typography::meta(t, size, Words::Saving.text(l)).a11y_hidden()),
    )
}

// Why: a save the instance refused is a refused action: a callout with the
// cause and the next step, the control already showing the value it went
// back to.
pub(super) fn refusal(
    (t, l): (&Tokens, Locale),
    key: &str,
    state: &SaveState,
    size: SizeClass,
) -> Option<El> {
    let SaveState::Refused { cause } = state else {
        return None;
    };
    Some(
        Callout::new(
            format!("{key}-refused"),
            CalloutTone::Warning,
            Words::RolledBack.text(l),
            cause.clone(),
        )
        .next_step(Words::NextSave.text(l))
        .size_class(size)
        .build(t)
        .live_region(LiveRegion::Assertive),
    )
}
