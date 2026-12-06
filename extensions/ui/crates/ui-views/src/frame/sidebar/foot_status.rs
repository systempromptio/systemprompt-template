//! The sidebar foot's status line under the account row: the release
//! track's tag at its lead and the one status pill at its trail, folded to
//! the column's width. The brand's mark and wordmark sit in the header row,
//! so the foot weighs no wordmark and the tag folds first.

use crate::frame::status_pill::{
    FootWidths, Pill, PillKind, PillTone, fit_foot, pill_button, pill_view,
};
use crate::frame::strings::foot::FootWords;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, row};
use systemprompt_ui_components::typography::TextRole;

use super::super::SizeClass;
use super::channel::ReleaseTrack;

pub const FOOT_STATUS_KEY: &str = "foot-status";
pub const CHANNEL_TAG_KEY: &str = "channel-tag";

// Why: a caption glyph's advance as a share of its size, the measure the
// header and the layers use to fit words before they are laid out.
const ADVANCE: f32 = 0.6;

/// What the foot's status line draws:
///
/// the pill the host chose (or the simulator's step), the build's release
/// track, the column's width the line folds to, and what a press on the pill
/// does; `None` leaves the pill a status with no press.
#[derive(Debug, Clone)]
pub struct FootStatus<S> {
    pub pill: Option<Pill>,
    pub track: ReleaseTrack,
    pub width: f32,
    pub press: Option<fn(&mut S)>,
}

/// Why the account needs the person, as the pill says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountTrouble {
    SignIn,
    Expiring,
    Unreachable,
}

impl AccountTrouble {
    #[must_use]
    pub const fn tone(self) -> PillTone {
        match self {
            Self::SignIn | Self::Unreachable => PillTone::Danger,
            Self::Expiring => PillTone::Warning,
        }
    }

    #[must_use]
    pub fn words(self, locale: Locale) -> &'static str {
        match self {
            Self::SignIn => FootWords::SignInAgain.text(locale),
            Self::Expiring => FootWords::Expiring.text(locale),
            Self::Unreachable => FootWords::Unreachable.text(locale),
        }
    }
}

// Why: only a pill that does something takes a press: the account opens
// its page, a staged update installs; a download in progress is a status.
#[must_use]
pub fn pressable(pill: &Pill) -> bool {
    pill.kind == PillKind::Account || pill.action.is_some()
}

fn chip_width(t: &Tokens, size: SizeClass, words: &str) -> f32 {
    let font = TextRole::Caption.style(t, size);
    let n = u16::try_from(words.chars().count()).map_or_else(|_| f32::from(u16::MAX), f32::from);
    ChipSize::Sm.inset(t).mul_add(2.0, n * font.size * ADVANCE)
}

fn widths(t: &Tokens, size: SizeClass, pill: Option<&Pill>, tag: Option<&str>) -> FootWidths {
    let (full, compact, icon) = pill.map_or((0.0, 0.0, 0.0), |p| {
        let short = p.compact.as_deref().unwrap_or(&p.label);
        (
            chip_width(t, size, &p.label),
            chip_width(t, size, short),
            ChipSize::Sm.height(t),
        )
    });
    FootWidths {
        wordmark: 0.0,
        channel: tag.map_or(0.0, |w| chip_width(t, size, w)),
        pill: full,
        compact,
        icon,
        gap: t.layout.space.xs,
    }
}

pub(super) fn foot_status<S: 'static>(
    t: &Tokens,
    status: &FootStatus<S>,
    size: SizeClass,
    locale: Locale,
) -> Option<El> {
    let tag = status.track.tag(locale);
    if tag.is_none() && status.pill.is_none() {
        return None;
    }
    let s = &t.layout.space;
    let room = s.xs.mul_add(-2.0, status.width);
    let fit = fit_foot(room, &widths(t, size, status.pill.as_ref(), tag));
    let mut line = row()
        .key(FOOT_STATUS_KEY)
        .label(FootWords::StatusPill.text(locale))
        .w_full()
        .px(s.xs)
        .gap(s.xs)
        .center_y();
    if let Some(tag) = tag.filter(|_| fit.channel) {
        let chip = Chip::new(CHANNEL_TAG_KEY.to_owned(), tag)
            .tone(status.track.tone())
            .size_class(size)
            .build(t);
        line = line.child(chip.label(tag.to_owned()));
    }
    line = line.child(el().key("foot-status-gap").grow(1.0).a11y_hidden());
    if let Some(pill) = &status.pill {
        let drawn = match status.press.filter(|_| pressable(pill)) {
            Some(press) => pill_button(t, pill, (fit.pill, size), press),
            None => pill_view(t, pill, fit.pill, size),
        };
        line = line.child(drawn);
    }
    Some(line)
}
