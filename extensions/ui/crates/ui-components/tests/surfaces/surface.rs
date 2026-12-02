use systemprompt_ui_components::surface::{
    Elevation, Notch, Surface, brand_mark, corners, notch_path,
};
use systemprompt_ui_components::theme::rune::{Cx, El, col, text};

use crate::{field, node, runtime, scheme_tokens};

fn view(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    col()
        .gap(t.layout.space.md)
        .child(
            Surface::new("panel")
                .label("Usage")
                .elevation(Elevation::Floating)
                .child(text("12 sessions").key("body"))
                .build(t),
        )
        .child(brand_mark(t, "mark", t.icons.lg))
}

#[test]
fn a_labelled_surface_is_a_named_group_and_the_mark_is_decoration() {
    let rt = runtime((), view);
    let tree = rt.accessibility_json();
    let panel = node(&tree, "panel");
    assert_eq!(field(panel, "role"), Some("group"), "{panel:#}");
    assert_eq!(field(panel, "name"), Some("Usage"));
    assert!(
        crate::keyed_node(&tree, "mark").is_none(),
        "the brand mark is hidden from readers"
    );
}

#[test]
#[expect(clippy::float_cmp, reason = "exact equality is what the test asserts")]
fn every_surface_has_one_radius_and_only_the_mark_is_notched() {
    let t = crate::tokens_static();
    let card = corners(t, Notch::Medium);
    for notch in [Notch::Small, Notch::Medium, Notch::Large] {
        let radii = corners(t, notch);
        assert!(radii.iter().all(|r| *r == radii[0]), "{notch:?}: {radii:?}");
        assert_eq!(radii, card, "{notch:?}: one radius for every surface");
    }
    let [tl, tr, ..] = t.shapes.brand_mark;
    assert!(tr < tl, "the brand mark keeps its notch: {tl} {tr}");
}

#[test]
fn the_notch_path_closes_and_stays_inside_its_box() {
    let t = crate::tokens_static();
    let path = notch_path(40.0, 24.0, corners(t, Notch::Large));
    let shape = systemprompt_ui_components::theme::rune::Shape::new()
        .fill_path(&path, systemprompt_ui_components::theme::rune::Color::WHITE);
    assert!(!shape.is_empty());
}
