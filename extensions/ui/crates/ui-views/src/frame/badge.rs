//! The project's badge: its first letter on a quiet tile, or the folder.

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, icon, text};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::SizeClass;

// Why: the project's first letter in a small square on a quiet fill, the
// one mark that tells two projects' sessions apart at a glance; a session
// with no project shows the folder.
pub(crate) fn badge(t: &Tokens, project: Option<&str>, size: SizeClass) -> El {
    let k = &t.kit;
    let extent = t.icons.md + t.layout.space.xxs;
    let tile = el()
        .key("badge")
        .size(extent, extent)
        .center()
        .radius(t.layout.control_radius)
        .fill(k.c.layer_02)
        .a11y_hidden();
    match project.and_then(|p| p.chars().next()) {
        Some(first) => tile.child(
            text(first.to_uppercase().collect::<String>())
                .font(TextRole::Caption.style(t, size))
                .color(k.c.text_muted),
        ),
        None => tile.child(icon(&kit_glyphs::FOLDER, t.icons.sm).color(k.c.icon_muted)),
    }
}
