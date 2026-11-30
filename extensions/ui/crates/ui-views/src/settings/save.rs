//! How a control shows its save: a quiet Saving beside it while the change
//! is in flight, and on a refusal a banner under it that says the value went
//! back, why, and what to do. The control itself already shows the value the
//! host rolled back to.

use systemprompt_ui_components::feedback::{Banner, Tone};
use systemprompt_ui_components::indicators::Spinner;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, row, text};

use super::{SaveState, strings};
use crate::transcript::explain;

pub(super) fn in_flight(t: &Tokens, key: &str, state: &SaveState) -> Option<El> {
    if *state != SaveState::Saving {
        return None;
    }
    Some(
        row()
            .key(format!("{key}-saving"))
            .role("status")
            .label(strings::SAVING)
            .live_region(LiveRegion::Polite)
            .busy(true)
            .gap(t.layout.space.xxs)
            .center_y()
            .child(Spinner::new().build(t).a11y_hidden())
            .child(
                text(strings::SAVING)
                    .font(t.kit.ty.small)
                    .color(t.kit.c.text_muted)
                    .a11y_hidden(),
            ),
    )
}

pub(super) fn refusal(t: &Tokens, key: &str, state: &SaveState) -> Option<El> {
    let SaveState::Refused { cause } = state else {
        return None;
    };
    Some(
        Banner::new(
            format!("{key}-refused"),
            Tone::Danger,
            explain(cause, strings::NEXT_SAVE),
        )
        .title(strings::ROLLED_BACK)
        .build(t)
        .live_region(LiveRegion::Assertive),
    )
}
