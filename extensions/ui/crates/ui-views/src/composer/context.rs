//! The quiet row under the empty session's composer: the project (a letter
//! badge, its name and a chevron that opens the project switcher), the git
//! branch or `No Git`, and the agent when one is known. Each is drawn only
//! when the host knows it.

use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, el, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::empty::EmptyParts;
use super::strings::ComposerWords as W;
use crate::look;
use systemprompt_ui_components::locale::{Catalogue, Locale};

// Why: the badge carries the project's first letter, upper case, or nothing
// for a name with no letter to show.
fn initial(name: &str) -> String {
    name.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default()
}

fn label(t: &Tokens, words: &str, size: SizeClass) -> El {
    text(words.to_owned())
        .font(TextRole::Meta.style(t, size))
        .color(t.kit.c.text_muted)
        .truncate()
        .shrink()
        .a11y_hidden()
}

fn badge(t: &Tokens, name: &str, size: SizeClass) -> El {
    let k = &t.kit;
    let extent = t.icons.md;
    el().key("project-badge")
        .size(extent, extent)
        .center()
        .radius(t.layout.control_radius)
        .fill(k.c.bg_inverse)
        .a11y_hidden()
        .child(
            text(initial(name))
                .font(TextRole::Caption.style(t, size))
                .color(k.c.text_inverse),
        )
}

fn project<S: 'static>(
    t: &Tokens,
    (l, name): (Locale, &str),
    size: SizeClass,
    open: Option<fn(&mut S)>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let chip = row()
        .key("empty-project")
        .label(W::Project.say(l, &[("name", name)]))
        .min_h(look::control_height(t, size))
        .px(s.xs)
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .child(badge(t, name, size))
        .child(label(t, name, size));
    let Some(open) = open else {
        return chip.role("text");
    };
    let chip = chip
        .role("button")
        .focusable(true)
        .hover_fill(k.c.hover)
        .on_press(move |state: &mut S| open(state))
        .child(
            icon(&kit_glyphs::CHEVRON_DOWN, t.icons.sm)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        );
    k.interactive(chip)
        .focus_ring(s.xxs, s.none, k.c.border_focus)
}

// Why: a fact rather than a control: a quiet fill at the control radius
// with its glyph, so it reads as context beside the pressable project.
fn fact(
    t: &Tokens,
    (key, glyph): (&str, &'static Icon),
    words: &str,
    said: String,
    size: SizeClass,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    row()
        .key(key.to_owned())
        .role("text")
        .label(said)
        .min_h(look::control_height(t, size))
        .px(s.sm)
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .fill(k.c.layer_02)
        .child(icon(glyph, t.icons.sm).color(k.c.icon_muted).a11y_hidden())
        .child(label(t, words, size))
}

#[must_use]
pub(crate) fn context<S: 'static>(
    t: &Tokens,
    parts: &EmptyParts<S>,
    size: SizeClass,
) -> Option<El> {
    let project_name = parts.project.as_deref()?;
    let l = parts.locale;
    let branch = parts.branch.as_deref().map_or_else(
        || {
            fact(
                t,
                ("empty-branch", &glyphs::MONITOR),
                W::NoGit.text(l),
                W::NoGitLabel.text(l).to_owned(),
                size,
            )
        },
        |name| {
            fact(
                t,
                ("empty-branch", &glyphs::GIT_BRANCH),
                name,
                W::Branch.say(l, &[("name", name)]),
                size,
            )
        },
    );
    let agent = parts.agent.as_deref().map(|name| {
        fact(
            t,
            ("empty-agent", &glyphs::AGENT),
            name,
            W::Agent.say(l, &[("name", name)]),
            size,
        )
    });
    Some(
        row()
            .key("empty-context")
            .role("list")
            .label(W::Context.text(l))
            .gap(t.layout.space.sm)
            .center_y()
            .flex_wrap()
            .justify_center()
            .child(project(t, (l, project_name), size, parts.switch_project))
            .child(branch)
            .children(agent),
    )
}
