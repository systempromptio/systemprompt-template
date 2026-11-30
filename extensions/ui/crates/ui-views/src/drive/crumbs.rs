//! The path from the Drive's root to the open folder as breadcrumbs: each
//! crumb a target that opens its folder, the last marked as the current
//! location, and a long name cut in the middle so both of its ends read.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Current, El, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;

use super::model::Crumb;
use super::row::height;
use super::{Dispatch, DriveIntent, strings};

pub const CRUMBS_KEY: &str = "drive-path";

// Why: the root is a crumb of its own with no id in the model; the host
// reads this one as the Drive's root.
pub const ROOT_ID: &str = "root";

pub(super) fn crumbs<S: 'static>(
    t: &Tokens,
    path: &[Crumb],
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let root = Crumb {
        id: crate::transcript::RowRef(ROOT_ID.to_owned()),
        name: strings::ROOT.to_owned(),
    };
    let all: Vec<&Crumb> = std::iter::once(&root).chain(path).collect();
    let last = all.len() - 1;
    let mut bar = row()
        .key(CRUMBS_KEY)
        .role("navigation")
        .label(strings::PATH)
        .w_full()
        .min_w(s.none)
        .gap(s.xxs)
        .center_y();
    for (i, crumb) in all.into_iter().enumerate() {
        if i > 0 {
            bar = bar.child(
                icon(&glyphs::CARET_RIGHT, t.icons.sm)
                    .color(k.c.icon_muted)
                    .a11y_hidden(),
            );
        }
        bar = bar.child(one(t, crumb, i == last, size, send));
    }
    bar
}

// Why: the root is the Drive's own glyph, since the page's heading already
// says Drive; only the last crumb gives way when the path is long, the
// rest keep their names whole.
fn one<S: 'static>(
    t: &Tokens,
    crumb: &Crumb,
    current: bool,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let root = crumb.id.as_str() == ROOT_ID;
    let k = &t.kit;
    let s = &t.layout.space;
    let (font, ink) = if current {
        (k.ty.ui_medium, k.c.text_base)
    } else {
        (k.ty.ui, k.c.text_muted)
    };
    let id = crumb.id.clone();
    let mut item = row()
        .key(format!("crumb-{}", crumb.id.as_str()))
        .role("link")
        .label(crumb.name.clone())
        .min_h(height(t, size))
        .min_w(if root { height(t, size) } else { s.none })
        .px(s.xxs)
        .center()
        .radius(k.radius.sm);
    item = if root {
        item.child(
            icon(&glyphs::FOLDER, t.icons.md)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        )
    } else {
        item.child(
            text(crumb.name.clone())
                .font(font)
                .color(ink)
                .min_w(s.none)
                .shrink()
                .truncate_middle()
                .a11y_hidden(),
        )
    };
    if current {
        item = item.shrink();
    }
    if current {
        item = item.current(Current::Location);
    }
    k.interactive(item.focusable(true))
        .focus_ring(s.xxs, s.none, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, DriveIntent::OpenCrumb(id.clone())))
}
