// The look rules the port keeps from DynWork's look test, read from the
// product's own theme tokens: the user's bubble is the page mixed toward the
// brand accent (it stands apart from the page and its text reads on it, in
// every embedded brand and both schemes), and the settings tab-cards (the
// layout and navigation choices) name themselves in text that reads on the
// surfaces a card stands on.
#![cfg(test)]

use systemprompt_ui_theme::rune::Color;
use systemprompt_ui_theme::source::{
    AA_TEXT, Role, SchemeName, SurfaceRole, TextRole, contrast_ratio,
};
use systemprompt_ui_theme::{Embedded, UiTheme};

// Why: the bubble differs from the page by this much in its most different
// channel, so a tint is seen as a bubble and not as the page.
const STANDS_APART: f32 = 0.02;
// Why: the bubble is a tint of the page, so no channel moves further than
// this from it.
const A_TINT: f32 = 0.2;
const READS: f32 = 4.5;

fn composite(top: Color, under: Color) -> Color {
    let mix = |t: f32, b: f32| top.a.mul_add(t, (1.0 - top.a) * b);
    Color {
        r: mix(top.r, under.r),
        g: mix(top.g, under.g),
        b: mix(top.b, under.b),
        a: 1.0,
    }
}

fn luminance(c: Color) -> f32 {
    0.0722f32.mul_add(c.b, 0.2126f32.mul_add(c.r, 0.7152 * c.g))
}

fn ratio(one: Color, two: Color) -> f32 {
    let (a, b) = (luminance(one), luminance(two));
    let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
    (hi + 0.05) / (lo + 0.05)
}

fn apart(one: Color, two: Color) -> f32 {
    [
        (one.r - two.r).abs(),
        (one.g - two.g).abs(),
        (one.b - two.b).abs(),
    ]
    .into_iter()
    .fold(0.0, f32::max)
}

fn each(mut check: impl FnMut(&str, bool)) {
    for brand in Embedded::ALL {
        for dark in [false, true] {
            let scheme = if dark { "dark" } else { "light" };
            check(&format!("{} {scheme}", brand.id()), dark);
        }
    }
}

fn tokens(at: &str, dark: bool) -> &'static systemprompt_ui_theme::Tokens {
    let id = at.split(' ').next().unwrap_or_default();
    let brand = Embedded::from_id(id).unwrap_or_else(|| panic!("{id} is not embedded"));
    UiTheme::embedded(brand).tokens(dark)
}

#[test]
fn the_user_bubble_stands_apart_from_the_page_in_every_brand_and_scheme() {
    each(|at, dark| {
        let phone = &tokens(at, dark).phone;
        let bubble = composite(phone.user_bubble, phone.canvas);
        let got = apart(bubble, composite(phone.canvas, phone.canvas));
        assert!(got >= STANDS_APART, "{at}: the bubble differs by {got:.3}");
    });
}

#[test]
fn the_user_bubble_text_reads_on_the_bubble_in_every_brand_and_scheme() {
    each(|at, dark| {
        let phone = &tokens(at, dark).phone;
        let bubble = composite(phone.user_bubble, phone.canvas);
        let text = composite(phone.user_bubble_text, bubble);
        let got = ratio(text, bubble);
        assert!(got >= READS, "{at}: the bubble's text is {got:.2}");
    });
}

#[test]
fn the_bubble_is_the_page_tinted_not_a_colour_of_its_own() {
    each(|at, dark| {
        let phone = &tokens(at, dark).phone;
        let bubble = composite(phone.user_bubble, phone.canvas);
        let got = apart(bubble, composite(phone.canvas, phone.canvas));
        assert!(
            got <= A_TINT,
            "{at}: the bubble moves {got:.3} from the page"
        );
    });
}

#[test]
fn a_settings_tab_card_names_itself_in_text_that_reads_on_its_surfaces() {
    for brand in Embedded::ALL {
        let theme = UiTheme::embedded(brand);
        for scheme in [SchemeName::Light, SchemeName::Dark] {
            let roles = theme.resolved().scheme(scheme);
            for surface in [SurfaceRole::Panel, SurfaceRole::Raised] {
                for text in [TextRole::Primary, TextRole::Secondary] {
                    let got = contrast_ratio(
                        roles.get(Role::Text(text)).srgb,
                        roles.get(Role::Surface(surface)).srgb,
                    );
                    assert!(
                        got >= AA_TEXT,
                        "{} {scheme}: {text:?} on {surface:?} is {got:.2}",
                        brand.id()
                    );
                }
            }
        }
    }
}
