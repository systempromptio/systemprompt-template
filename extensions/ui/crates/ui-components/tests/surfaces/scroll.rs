use systemprompt_ui_components::scroll::ScrollArea;
use systemprompt_ui_components::theme::rune::{Cx, El, col, text};

use crate::{field, node, runtime, scheme_tokens};

fn view(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    let rows = (0..80).map(|i| text(format!("row {i}")).key(format!("row-{i}")));
    col().h(t.layout.row_tall * 4.0).child(
        ScrollArea::new("rows")
            .label("Sessions")
            .children(rows)
            .build(t),
    )
}

#[test]
fn a_scroll_area_is_a_named_scrolling_viewport() {
    let rt = runtime((), view);
    let tree = rt.accessibility_json();
    let area = node(&tree, "rows");
    assert_eq!(field(area, "name"), Some("Sessions"), "{area:#}");
    assert!(
        area.get("scroll").is_some(),
        "the viewport reports its scroll range: {area:#}"
    );
}
