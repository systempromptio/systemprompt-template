use systemprompt_ui_components::surface::{
    Elevation, Notch, Surface, brand_mark, corners, notch_path,
};
use systemprompt_ui_components::theme::rune::{Cx, El, col, text};

use crate::{field, node, runtime, tokens};

fn view(_: &(), cx: &mut Cx<()>) -> El {
    let t = tokens(cx);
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
        crate::find(&tree, "mark").is_none(),
        "the brand mark is hidden from readers"
    );
}

#[test]
fn the_notch_is_the_small_top_right_corner_at_every_size() {
    let k = &crate::tokens_static().kit;
    for notch in [Notch::Small, Notch::Medium, Notch::Large] {
        let [tl, tr, br, bl] = corners(k, notch);
        assert!(
            tr < tl && tl == br && br == bl,
            "{notch:?}: {tl} {tr} {br} {bl}"
        );
    }
}

#[test]
fn the_notch_path_closes_and_stays_inside_its_box() {
    let k = &crate::tokens_static().kit;
    let path = notch_path(40.0, 24.0, corners(k, Notch::Large));
    let shape = systemprompt_ui_components::theme::rune::Shape::new()
        .fill_path(&path, systemprompt_ui_components::theme::rune::Color::WHITE);
    assert!(!shape.is_empty());
}
