//! The visual roles the pictures are judged on, read from the `scheme_tokens`
//! and the element list in every brand and scheme: shapes that read, inks that
//! contrast, and hierarchy on the type scale.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, danger_fill, secondary_fill};
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::contrast::{self, ratio};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::skeleton;
use systemprompt_ui_components::theme::rune::{Cx, El, col};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};
use systemprompt_ui_components::toast::Toast;

use crate::{element, runtime_in, scheme_tokens};

fn every() -> Vec<(&'static str, &'static Tokens)> {
    let mut all = Vec::new();
    for brand in [Embedded::Systemprompt, Embedded::Graphite] {
        for dark in [false, true] {
            all.push((
                if dark { "dark" } else { "light" },
                UiTheme::embedded(brand).tokens(dark),
            ));
        }
    }
    all
}

// Why: a secondary button has no outline (native bar N5), so its fill
// alone separates it from the window ground and from a card.
#[test]
fn a_secondary_button_is_a_fill_off_both_grounds_with_no_outline() {
    for (scheme, t) in every() {
        let c = &t.kit.c;
        for (ground, colour) in [("page", c.page), ("layer-01", c.layer_01)] {
            let r = ratio(secondary_fill(t), colour);
            assert!(r >= 1.1, "{scheme} on {ground}: fill {r}");
        }
    }
    for dark in [false, true] {
        let rt = runtime_in(dark, (), card);
        let open = element(&rt, "open");
        assert!(open.border_color.is_none(), "dark {dark}: {open:?}");
    }
}

#[test]
fn a_danger_button_is_white_on_a_fill_that_reads_at_aa() {
    for (scheme, t) in every() {
        let r = ratio(t.kit.c.white, danger_fill(t));
        assert!(r >= contrast::TEXT, "{scheme}: {r}");
    }
}

#[test]
fn skeleton_bars_stand_off_the_page() {
    for (scheme, t) in every() {
        let r = ratio(skeleton::fill(t), t.kit.c.page);
        assert!(r >= contrast::PLACEHOLDER, "{scheme}: {r}");
    }
}

// Every surface a placeholder sits on: the page, a card, a raised and an
// overlay panel, in every brand and scheme.
#[test]
fn skeleton_bars_stand_off_every_container_they_sit_on() {
    use systemprompt_ui_components::surface::{Elevation, fill};
    for (scheme, t) in every() {
        let c = &t.kit.c;
        let containers = [
            ("page", c.page),
            ("layer-01", c.layer_01),
            ("raised", fill(t, Elevation::Raised)),
            ("floating", fill(t, Elevation::Floating)),
            ("overlay", fill(t, Elevation::Overlay)),
        ];
        for (name, container) in containers {
            let r = ratio(skeleton::fill_on(t, container), container);
            assert!(r >= contrast::PLACEHOLDER, "{scheme} on {name}: {r}");
        }
    }
}

fn card(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    col().child(
        Card::new("usage")
            .title("Usage", None)
            .description("Tokens this week")
            .figure("1,024")
            .tone(Tone::Accent)
            .action(
                ButtonProps::new("open", "Open")
                    .kind(ButtonKind::Secondary)
                    .view(t, |(): &mut ()| {}),
            )
            .build(t),
    )
}

#[test]
fn the_card_figure_is_legible_and_the_largest_type() {
    for dark in [false, true] {
        let rt = runtime_in(dark, (), card);
        let fill = element(&rt, "usage").fill;
        let figure = element(&rt, "figure");
        let ink = figure.text_color.expect("the figure has an ink");
        assert!(
            ratio(ink, fill) >= contrast::TEXT,
            "dark {dark}: figure ink"
        );
        let [title, label, number] =
            ["title", "description", "figure"].map(|k| element(&rt, k).rect[3]);
        assert!(
            number > title && title > label,
            "dark {dark}: {number} {title} {label}"
        );
        let rule = element(&rt, "accent-rule").rect;
        assert!(
            rule[2] <= 3.0 && rule[3] > title,
            "the accent rule is a thin rule: {rule:?}"
        );
    }
}

fn toast(_: &(), cx: &mut Cx<()>) -> El {
    col().child(Toast::new("saved", Tone::Success, "Saved").build(scheme_tokens(cx)))
}

#[test]
fn a_toast_marks_its_status_with_the_status_token() {
    let rt = runtime_in(false, (), toast);
    let t = UiTheme::embedded(Embedded::Systemprompt).tokens(false);
    assert_eq!(element(&rt, "mark").fill, Tone::Success.colors(t).solid);
}
