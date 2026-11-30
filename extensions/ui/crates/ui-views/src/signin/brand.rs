//! The splash's brand panel, the leading part of the window at Regular and
//! Wide: the logo at the top, the pitch in the middle and the build's foot
//! line at the bottom, over the warm wash. Its words are the bridge's
//! sign-in pitch, adapted to the harness.

use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::wordmark;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, text};
use systemprompt_ui_components::typography;

use super::{strings, wash};
use crate::frame::title_bar_height;

// Why: the panel's share of the window, as the bridge's split gives it.
pub(super) const BRAND_SHARE: f32 = 0.44;
// Why: the logo's width and the pitch's measure in tall rows: the logo
// reads as the brand rather than a control, the pitch keeps short lines.
const LOGO_IN_ROWS: f32 = 7.0;
const PITCH_IN_ROWS: f32 = 13.0;

fn pitch(t: &Tokens, size: SizeClass) -> El {
    let c = &t.kit.c;
    let lines = strings::PITCH_LINES.iter().enumerate().map(|(i, line)| {
        typography::body(t, size, *line)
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
            text(strings::PITCH_HEAD)
                .key("pitch-head")
                .font(t.headings.display)
                .color(c.text_base)
                .wrap()
                .w_full(),
        )
        .children(lines)
}

pub(super) fn panel(t: &Tokens, size: SizeClass, reduced: bool) -> El {
    let s = &t.layout.space;
    let c = &t.kit.c;
    let logo = wordmark(
        "signin-mark",
        t.layout.row_tall * LOGO_IN_ROWS,
        c.text_base,
        Tone::Accent.colors(t).solid,
    );
    let foot = typography::caption(t, size, strings::brand_foot(env!("CARGO_PKG_VERSION")))
        .key("brand-foot")
        .wrap()
        .w_full();
    let content = col()
        .key("brand-content")
        .w_full()
        .h_full()
        .pt(title_bar_height(t) + s.xl)
        .px(s.xxxl)
        .pb(s.xxl)
        .justify_between()
        .child(logo)
        .child(pitch(t, size))
        .child(foot);
    col()
        .key("signin-brand")
        .w_frac(BRAND_SHARE)
        .h_full()
        .fill(c.layer_01)
        .border_sides([s.none, t.layout.edge, s.none, s.none], c.border_muted)
        .clip_rounded(t.layout.radius_none)
        .child(wash::wash(t, reduced))
        .child(content)
}
