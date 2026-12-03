//! The phone's colour roles are a projection of the shared roles: every one
//! resolves for every brand, colour theme and scheme, equals the kit role
//! the desktop draws the same thing with, and each text tier and mark reads
//! on the surfaces the phone draws it on (WCAG AA: 4.5 for text, 3 for large
//! text and glyphs).
#![cfg(test)]

use systemprompt_ui_theme::rune::Color;
use systemprompt_ui_theme::{BRAND_COLOURS, Embedded, PhoneColors, Tokens, UiTheme, colour_themes};

const AA_TEXT: f32 = 4.5;
const LARGE_OR_GLYPH: f32 = 3.0;

fn encode(v: f32) -> f32 {
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055f32.mul_add(v.powf(1.0 / 2.4), -0.055)
    }
}

fn decode(v: f32) -> f32 {
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn over(top: Color, bg: Color) -> Color {
    let mix = |t: f32, b: f32| decode(top.a.mul_add(encode(t), (1.0 - top.a) * encode(b)));
    Color {
        r: mix(top.r, bg.r),
        g: mix(top.g, bg.g),
        b: mix(top.b, bg.b),
        a: 1.0,
    }
}

fn luminance(c: Color) -> f32 {
    0.0722f32.mul_add(c.b, 0.2126f32.mul_add(c.r, 0.7152 * c.g))
}

fn ratio(fg: Color, bg: Color) -> f32 {
    let (a, b) = (luminance(fg), luminance(bg));
    let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
    (hi + 0.05) / (lo + 0.05)
}

fn brands(mut check: impl FnMut(&str, &Tokens)) {
    for brand in Embedded::ALL {
        for dark in [false, true] {
            let at = format!("{} {}", brand.id(), if dark { "dark" } else { "light" });
            check(&at, UiTheme::embedded(brand).tokens(dark));
        }
    }
}

fn every_theme(mut check: impl FnMut(&str, &Tokens)) {
    brands(&mut check);
    for brand in Embedded::ALL {
        for colour in colour_themes().iter().filter(|c| c.id != BRAND_COLOURS) {
            let theme = UiTheme::embedded(brand)
                .coloured(colour.id)
                .unwrap_or_else(|e| panic!("{} over {}: {e}", colour.id, brand.id()));
            for dark in [false, true] {
                let scheme = if dark { "dark" } else { "light" };
                let at = format!("{} in {} {scheme}", brand.id(), colour.id);
                check(&at, theme.tokens(dark));
            }
        }
    }
}

fn fields(p: &PhoneColors) -> Vec<(&'static str, Color)> {
    let mut all = vec![
        ("canvas", p.canvas),
        ("grouped_canvas", p.grouped_canvas),
        ("grouped_card", p.grouped_card),
        ("raised", p.raised),
        ("sheet", p.sheet),
        ("hairline", p.hairline),
        ("row_divider", p.row_divider),
        ("user_bubble", p.user_bubble),
        ("code_band", p.code_band),
        ("inline_code", p.inline_code),
        ("selected_row", p.selected_row),
        ("pressed", p.pressed),
        ("text_strong", p.text_strong),
        ("text", p.text),
        ("text_body", p.text_body),
        ("text_secondary", p.text_secondary),
        ("text_tertiary", p.text_tertiary),
        ("signal", p.signal),
        ("focus_ring", p.focus_ring),
        ("send_fill", p.send_fill),
        ("send_fg", p.send_fg),
        ("send_idle", p.send_idle),
        ("scrim", p.scrim),
    ];
    all.extend(p.avatars.iter().map(|tint| ("avatar", *tint)));
    all
}

// Why: what each surface carries on the phone, composed as it is drawn: a
// translucent surface over the page under it, a card over its grouped page.
// The idle send control is left out: WCAG 1.4.3 exempts an inactive control.
fn drawn_pairs(p: &PhoneColors) -> Vec<(&'static str, Color, Color, f32)> {
    let card = over(p.grouped_card, p.grouped_canvas);
    let bubble = over(p.user_bubble, p.canvas);
    let selected = over(p.selected_row, p.canvas);
    let mut pairs = Vec::new();
    for (surface, bg) in [
        ("canvas", p.canvas),
        ("grouped canvas", p.grouped_canvas),
        ("grouped card", card),
        ("raised", over(p.raised, p.canvas)),
        ("sheet", over(p.sheet, p.canvas)),
    ] {
        pairs.extend([
            (surface, p.text_strong, bg, AA_TEXT),
            (surface, p.text, bg, AA_TEXT),
            (surface, p.text_body, bg, AA_TEXT),
            (surface, p.text_secondary, bg, AA_TEXT),
            (surface, p.text_tertiary, bg, LARGE_OR_GLYPH),
        ]);
    }
    pairs.extend([
        ("user bubble", p.text, bubble, AA_TEXT),
        (
            "code band",
            p.text_body,
            over(p.code_band, p.canvas),
            AA_TEXT,
        ),
        ("selected row", p.text, selected, AA_TEXT),
        ("selected row", p.text_secondary, selected, AA_TEXT),
        ("send fill", p.send_fg, p.send_fill, AA_TEXT),
        ("canvas (unread mark)", p.signal, p.canvas, LARGE_OR_GLYPH),
        (
            "canvas (focus ring)",
            p.focus_ring,
            p.canvas,
            LARGE_OR_GLYPH,
        ),
    ]);
    pairs
}

fn shortfalls(at: &str, p: &PhoneColors) -> Vec<String> {
    drawn_pairs(p)
        .into_iter()
        .filter_map(|(surface, fg, bg, floor)| {
            let got = ratio(over(fg, bg), bg);
            (got < floor).then(|| format!("{at}: {fg:?} on {surface} is {got:.2}, needs {floor}"))
        })
        .collect()
}

#[test]
fn every_role_resolves_for_every_brand_colour_theme_and_scheme() {
    let mut seen = 0;
    every_theme(|at, t| {
        seen += 1;
        for (name, colour) in fields(&t.phone) {
            let parts = [colour.r, colour.g, colour.b, colour.a];
            assert!(
                parts
                    .iter()
                    .all(|v| v.is_finite() && (0.0..=1.0).contains(v)),
                "{at}: {name} is not a colour: {colour:?}"
            );
            assert!(colour.a > 0.0, "{at}: {name} is invisible");
        }
    });
    let colours = colour_themes().len();
    assert_eq!(seen, Embedded::ALL.len() * colours * 2);
}

#[test]
fn the_phone_draws_with_the_roles_the_desktop_draws_with() {
    every_theme(|at, t| {
        let (p, c) = (&t.phone, &t.kit.c);
        for (name, phone, shared) in [
            ("canvas", p.canvas, c.page),
            ("grouped card", p.grouped_card, c.layer_01),
            ("raised", p.raised, c.layer_01),
            ("sheet", p.sheet, c.layer_01),
            ("hairline", p.hairline, c.border_base),
            ("row divider", p.row_divider, c.border_muted),
            ("user bubble", p.user_bubble, c.layer_02),
            ("code band", p.code_band, c.bg_deep),
            ("inline code", p.inline_code, c.bg_deep),
            ("selected row", p.selected_row, c.layer_04),
            ("pressed", p.pressed, c.pressed),
            ("strong text", p.text_strong, c.text_base),
            ("text", p.text, c.text_base),
            ("body text", p.text_body, c.text_base),
            ("secondary text", p.text_secondary, c.text_muted),
            ("tertiary text", p.text_tertiary, c.text_weak),
            ("signal", p.signal, c.border_active),
            ("focus ring", p.focus_ring, c.border_focus),
            ("send fill", p.send_fill, c.bg_accent),
            ("send mark", p.send_fg, c.text_contrast),
            ("idle send", p.send_idle, c.surface_disabled),
            ("scrim", p.scrim, c.scrim),
        ] {
            assert_eq!(phone, shared, "{at}: {name} left the shared role");
        }
        for (name, ground) in [("canvas", p.canvas), ("grouped canvas", p.grouped_canvas)] {
            assert!(ground.a >= 1.0, "{at}: the {name} is see-through");
        }
    });
}

#[test]
fn text_and_marks_read_where_a_brand_draws_them() {
    let mut low = Vec::new();
    brands(|at, t| low.extend(shortfalls(at, &t.phone)));
    assert!(low.is_empty(), "{}", low.join("\n"));
}

#[test]
fn text_and_marks_read_under_every_colour_theme() {
    let mut low = Vec::new();
    every_theme(|at, t| low.extend(shortfalls(at, &t.phone)));
    assert!(low.is_empty(), "{}", low.join("\n"));
}

#[test]
fn surfaces_and_tints_stand_apart() {
    brands(|at, t| {
        let p = &t.phone;
        assert_ne!(
            over(p.grouped_card, p.grouped_canvas),
            p.grouped_canvas,
            "{at}: a grouped card is its page"
        );
        let tints: std::collections::BTreeSet<String> =
            p.avatars.iter().map(|c| format!("{c:?}")).collect();
        assert_eq!(
            tints.len(),
            p.avatars.len(),
            "{at}: two avatar tints are equal"
        );
    });
}

#[test]
fn an_avatar_tint_is_stable_for_an_id() {
    brands(|at, t| {
        let p = &t.phone;
        assert_eq!(p.avatar("agent-1"), p.avatar("agent-1"), "{at}");
        let spread: std::collections::BTreeSet<String> = ["a", "b", "c", "d", "e", "f", "g", "h"]
            .iter()
            .map(|id| format!("{:?}", p.avatar(id)))
            .collect();
        assert!(spread.len() > 2, "{at}: ids land on too few tints");
    });
}

#[test]
fn the_build_draws_an_embedded_brand() {
    assert!(Embedded::ALL.contains(&Embedded::BUILD));
    assert_eq!(
        Embedded::from_id(Embedded::BUILD.id()),
        Some(Embedded::BUILD)
    );
}
