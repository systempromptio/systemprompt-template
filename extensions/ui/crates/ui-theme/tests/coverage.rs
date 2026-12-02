//! Gate G8: every token the declaration declares is read by the mapping, and
//! no kit field is left at `Kit::neutral`'s value.

use systemprompt_ui_theme::rune_kit::Kit;
use systemprompt_ui_theme::{Embedded, UiTheme};

fn fields(pretty: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in pretty.lines().skip(1) {
        let depth = line.len() - line.trim_start().len();
        let text = line.trim();
        if depth == 4
            && !text.starts_with('}')
            && let Some((name, rest)) = text.split_once(": ")
        {
            out.push((name.to_owned(), rest.to_owned()));
            continue;
        }
        if let Some(last) = out.last_mut() {
            last.1.push('\n');
            last.1.push_str(text);
        }
    }
    out
}

const NO_TOKEN: &[(&str, &str)] = &[
    (
        "kit.dark",
        "the scheme flag; the neutral kit of the same scheme has it by definition",
    ),
    (
        "kit.glyph",
        "no icon set yet: glyphs.set names one that arrives with the components",
    ),
    (
        "kit.ring",
        "the elevations carry no zero-blur ring layer to recolour",
    ),
    (
        "kit.invalid_text",
        "a look one other theme chose, not a token of the declaration",
    ),
    (
        "kit.forced",
        "the system's forced-colours highlight, not a theme value",
    ),
    (
        "c.white",
        "opaque white, the base sheens are mixed from, not a brand colour",
    ),
    (
        "c.black",
        "opaque black, the base shades are mixed from, not a brand colour",
    ),
    (
        "metrics.switch",
        "switch track and knob geometry has no token",
    ),
    (
        "metrics.switch_look",
        "switch sheen and knob depth have no token",
    ),
    (
        "metrics.standard_switch",
        "switch track and thumb geometry has no token",
    ),
    (
        "metrics.text_area_min_height",
        "no token for a text area's resting height",
    ),
    ("metrics.divider_thickness", "no token for a rule's width"),
    ("metrics.popover", "no token for popover width limits"),
    (
        "metrics.popup_backdrop",
        "no token for overlay backdrop blur",
    ),
];

const SAME_BY_VALUE: &[(&str, &str)] = &[(
    "c.depth_top",
    "set from surface.raised, which is pure white in the systemprompt light scheme, as the neutral value is",
)];

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn left_at_neutral(brand: Embedded, dark: bool) -> Vec<String> {
    let ours = &UiTheme::embedded(brand).tokens(dark).kit;
    let neutral = Kit::neutral(dark);
    let mut same = Vec::new();
    let mut whole = |name: &str, a: String, b: String| {
        if a == b {
            same.push(name.to_owned());
        }
    };
    whole(
        "kit.dark",
        format!("{:?}", ours.dark),
        format!("{:?}", neutral.dark),
    );
    whole(
        "kit.glyph",
        format!("{:?}", ours.glyph),
        format!("{:?}", neutral.glyph),
    );
    whole(
        "kit.ty",
        format!("{:?}", ours.ty),
        format!("{:?}", neutral.ty),
    );
    whole(
        "kit.radius",
        format!("{:?}", ours.radius),
        format!("{:?}", neutral.radius),
    );
    whole(
        "kit.motion",
        format!("{:?}", ours.motion),
        format!("{:?}", neutral.motion),
    );
    whole(
        "kit.blend_over",
        format!("{:?}", ours.blend_over),
        format!("{:?}", neutral.blend_over),
    );
    whole(
        "kit.ring",
        format!("{:?}", ours.ring.is_some()),
        format!("{:?}", neutral.ring.is_some()),
    );
    whole(
        "kit.invalid_text",
        format!("{:?}", ours.invalid_text),
        format!("{:?}", neutral.invalid_text),
    );
    whole(
        "kit.forced",
        format!("{:?}", ours.forced),
        format!("{:?}", neutral.forced),
    );
    let groups = [
        ("c", format!("{:#?}", ours.c), format!("{:#?}", neutral.c)),
        (
            "elevation",
            format!("{:#?}", ours.elevation),
            format!("{:#?}", neutral.elevation),
        ),
        (
            "metrics",
            format!("{:#?}", ours.metrics),
            format!("{:#?}", neutral.metrics),
        ),
    ];
    for (group, a, b) in groups {
        let (a, b) = (fields(&a), fields(&b));
        assert_eq!(a.len(), b.len(), "{group}: field lists differ");
        for ((name, x), (_, y)) in a.iter().zip(&b) {
            if x == y {
                same.push(format!("{group}.{name}"));
            }
        }
    }
    same
}

#[test]
fn every_declared_token_is_read() {
    for brand in Embedded::ALL {
        let coverage = UiTheme::embedded(brand).coverage();
        assert!(
            coverage.unused().is_empty(),
            "{}: unused tokens {:?}",
            brand.id(),
            coverage.unused()
        );
        assert!(
            coverage.undeclared().is_empty(),
            "{}: read tokens the declaration does not declare {:?}",
            brand.id(),
            coverage.undeclared()
        );
    }
}

#[test]
fn no_kit_field_is_left_at_the_neutral_default() {
    let allowed: Vec<&str> = NO_TOKEN
        .iter()
        .chain(SAME_BY_VALUE)
        .map(|(name, _)| *name)
        .collect();
    let mut seen = Vec::new();
    for brand in Embedded::ALL {
        for dark in [false, true] {
            let same = left_at_neutral(brand, dark);
            let stray: Vec<&String> = same
                .iter()
                .filter(|n| !allowed.contains(&n.as_str()))
                .collect();
            assert!(
                stray.is_empty(),
                "{} dark={dark}: still neutral {stray:?}",
                brand.id()
            );
            seen.extend(same);
        }
    }
    let stale: Vec<&&str> = allowed
        .iter()
        .filter(|name| !seen.iter().any(|s| s == *name))
        .collect();
    assert!(
        stale.is_empty(),
        "allowlist entries that now differ from neutral; delete them: {stale:?}"
    );
}
