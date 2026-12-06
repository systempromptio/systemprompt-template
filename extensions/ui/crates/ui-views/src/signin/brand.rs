//! The splash's brand panel, the leading part of the window at Regular and
//! Wide: the logo at the top over its still glow, then the Surfaces figure
//! and the pitch, and the build's foot line at the bottom, on a flat
//! ground. Its words are the product's sign-in pitch, adapted to the
//! harness.

use super::strings::SignInWords as W;
use systemprompt_ui_components::effects::Extras;
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::mark_build::opening;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::wordmark;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;
use systemprompt_ui_screens::size_class::COMPACT_BELOW;

use super::{strings, wash};
use crate::frame::title_bar_height;

// Why: the panel's share of the window: the step's column is the subject,
// the brand a quieter leading third.
pub(super) const BRAND_SHARE: f32 = 0.36;
// Why: the logo's width and the pitch's measure in tall rows: the logo
// reads as the brand rather than a control, the pitch keeps short lines.
const LOGO_IN_ROWS: f32 = 7.0;
const PITCH_IN_ROWS: f32 = 13.0;

fn pitch(t: &Tokens, size: SizeClass, locale: Locale) -> El {
    let c = &t.kit.c;
    let lines = strings::PITCH_LINES.iter().enumerate().map(|(i, line)| {
        typography::body(t, size, line.text(locale))
            .key(format!("pitch-line-{i}"))
            .color(c.text_muted)
            .wrap()
            .w_full()
    });
    col()
        .key("pitch")
        .w_full()
        .max_w(t.layout.row_tall * PITCH_IN_ROWS)
        .gap(t.layout.space.sm)
        .child(
            typography::pitch(t, size, W::PitchHead.text(locale))
                .key("pitch-head")
                .wrap()
                .w_full(),
        )
        .children(lines)
}

// Why: the wordmark is drawn at one width, so at Regular it takes the width
// the panel's content has at the narrowest Regular window (the panel's
// share less its insets), where seven rows clipped it at 800 wide; at Wide
// the panel always holds the full seven rows.
fn logo_width(t: &Tokens, size: SizeClass) -> f32 {
    let full = t.layout.row_tall * LOGO_IN_ROWS;
    if size.is_wide() {
        return full;
    }
    let s = &t.layout.space;
    full.min(COMPACT_BELOW.mul_add(BRAND_SHARE, -s.xxl) - s.xxl)
}

fn logo(t: &Tokens, size: SizeClass) -> El {
    let c = &t.kit.c;
    let wide = logo_width(t, size);
    let word = wordmark(
        "signin-mark-word",
        wide,
        c.text_base,
        Tone::Accent.colors(t).solid,
    );
    // Why: the column is the wordmark's width, so the glow pinned to it is
    // centred on the wordmark and not on the panel. It opens with the mark's
    // build played once and the name revealed, on the splash's own ground.
    col()
        .key("signin-logo")
        .w(wide)
        .child(wash::halo(t, wide))
        .child(opening(t, "signin-mark", word, wide, c.bg_base))
}

pub(super) fn panel(t: &Tokens, size: SizeClass, reduced: bool, locale: Locale) -> El {
    let s = &t.layout.space;
    let c = &t.kit.c;
    let foot = typography::caption(
        t,
        size,
        strings::say(locale, W::BrandFoot, "version", env!("CARGO_PKG_VERSION")),
    )
    .key("brand-foot")
    .wrap()
    .w_full();
    // Why: the figure is a fixed size; the panel holds it only at Wide,
    // where the panel's share of the window is wider than the figure.
    let mut middle = col().key("brand-middle").w_full().gap(s.xl);
    if size.is_wide() {
        middle = middle.child(wash::moment(t, reduced, &Extras::default()));
    }
    let middle = middle.child(pitch(t, size, locale));
    let content = col()
        .key("brand-content")
        .w_full()
        .h_full()
        .pt(title_bar_height(t) + s.xl)
        .px(s.xxl)
        .pb(s.xxl)
        .justify_between()
        .child(logo(t, size))
        .child(middle)
        .child(foot);
    col()
        .key("signin-brand")
        .w_frac(BRAND_SHARE)
        .h_full()
        .fill(c.layer_01)
        .border_sides([s.none, t.layout.edge, s.none, s.none], c.border_muted)
        .clip_rounded(t.layout.radius_none)
        .child(content)
}
