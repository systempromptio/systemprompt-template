//! The kit's Fluent motion and materials, one story each, so each can be
//! seen and gated: `motion::{flyout, dialog, entrance, staggered,
//! connected}` at rest after their motion, and `surface::material` for a
//! flyout, a dialog and the sidebar's chrome, over a translucent
//! environment and an opaque one.

use systemprompt_ui_components::environment::{self, Environment};
use systemprompt_ui_components::motion;
use systemprompt_ui_components::surface::{Material, material};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, text};

use crate::story::{Story, page};

// Why: a surface wide and tall enough to read as one, in the layout's rows.
const SURFACE_ROWS_WIDE: f32 = 8.0;
const SURFACE_ROWS_TALL: f32 = 3.0;
const ROWS: usize = 5;

// Why: a translucent environment over a live material, as a focused
// Windows 11 window on the GPU renderer has, and the opaque one the CPU
// renderer and reduced transparency fall back to.
const TRANSLUCENT: Environment = Environment {
    material: true,
    translucent: true,
    effects: false,
    reduced_motion: false,
};

fn line(t: &Tokens, copy: &str, key: &str) -> El {
    text(copy.to_owned())
        .key(key.to_owned())
        .font(t.kit.ty.ui)
        .color(t.kit.c.text_base)
}

fn surface(t: &Tokens, key: &str) -> El {
    col()
        .key(key.to_owned())
        .w(t.layout.row_tall * SURFACE_ROWS_WIDE)
        .h(t.layout.row_tall * SURFACE_ROWS_TALL)
        .padding(t.layout.space.md)
        .child(line(t, "Session details", &format!("{key}-title")))
}

fn on_material(t: &Tokens, kind: Material, env: Environment) -> El {
    environment::set(env);
    page(t, material(t, surface(t, "surface"), kind))
}

fn rows(t: &Tokens) -> El {
    col().key("list").gap(t.layout.space.xs).children(
        (0..ROWS).map(|i| motion::staggered(t, line(t, "Release notes", &format!("row-{i}")), i)),
    )
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "motion/flyout",
        "Motion, flyout",
        "surface",
        "A flyout at rest after its 8 pt rise and fade on `normal`.",
        |t, _| page(t, motion::flyout(t, surface(t, "surface")))
    ),
    story!(
        "motion/dialog",
        "Motion, dialog",
        "surface",
        "A dialog at rest after its fade and growth from 0.98 on `slow`.",
        |t, _| page(t, motion::dialog(t, surface(t, "surface")))
    ),
    story!(
        "motion/entrance",
        "Motion, entrance",
        "message",
        "A new message at rest after its 4 pt rise and fade on `normal`.",
        |t, _| page(
            t,
            motion::entrance(t, line(t, "Fixed the failing test", "message"))
        )
    ),
    story!(
        "motion/staggered",
        "Motion, staggered",
        "list",
        "A list's rows at rest after entering 20 ms apart.",
        |t, _| page(t, rows(t))
    ),
    story!(
        "motion/connected",
        "Motion, connected",
        "session:row:s1",
        "A session title wrapped for its connected flight, keyed by the session.",
        |t, _| page(
            t,
            motion::connected(t, line(t, "Fix the build", "title"), "row", "s1")
        )
    ),
    story!(
        "material/flyout",
        "Material, flyout",
        "surface",
        "A flyout frosts what lies behind it over a translucent window.",
        |t, _| on_material(t, Material::Flyout, TRANSLUCENT)
    ),
    story!(
        "material/flyout-opaque",
        "Material, flyout, opaque",
        "surface",
        "A flyout on the opaque overlay fill under reduced transparency.",
        |t, _| on_material(t, Material::Flyout, Environment::default())
    ),
    story!(
        "material/dialog",
        "Material, dialog",
        "surface",
        "A dialog frosts what lies behind it over a translucent window.",
        |t, _| on_material(t, Material::Dialog, TRANSLUCENT)
    ),
    story!(
        "material/dialog-opaque",
        "Material, dialog, opaque",
        "surface",
        "A dialog on the opaque overlay fill under reduced transparency.",
        |t, _| on_material(t, Material::Dialog, Environment::default())
    ),
    story!(
        "material/sidebar",
        "Material, sidebar",
        "surface",
        "The sidebar's chrome sits on the window's material, drawing nothing of its own.",
        |t, _| on_material(t, Material::Chrome, TRANSLUCENT)
    ),
    story!(
        "material/sidebar-opaque",
        "Material, sidebar, opaque",
        "surface",
        "The sidebar's chrome on the flat fill where no material is drawn.",
        |t, _| on_material(t, Material::Chrome, Environment::default())
    ),
];
