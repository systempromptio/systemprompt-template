//! The path from the Drive's root to the open folder as breadcrumbs: each
//! crumb a target that opens its folder, the last marked as the current
//! location. A long path gives way by whole crumbs, never inside a name:
//! the folders between the root and the current one fold into one crumb
//! that opens the parent, and the current folder's name is always whole.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Current, El, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::model::Crumb;
use super::row::height;
use super::strings;
use super::strings::DrivePageWords as W;
use crate::transcript::RowRef;

pub(crate) const CRUMBS_KEY: &str = "drive-path";
pub(crate) const FOLDED_KEY: &str = "crumb-folded";

// Why: the root is a crumb of its own with no id in the model; the host
// reads this one as the Drive's root.
pub(crate) const ROOT_ID: &str = "root";

// Why: how many crumbs show whole before the middle folds: at Compact the
// root and the current folder; elsewhere the root, the first folder, the
// parent and the current one.
const fn shown(size: SizeClass) -> usize {
    if size.is_compact() { 2 } else { 4 }
}

// Why: one place in the visible path: a crumb, or the run of folders folded
// into one.
enum Slot<'a> {
    One(&'a Crumb),
    Folded(&'a [Crumb]),
}

fn slots<'a>(all: &'a [Crumb], size: SizeClass) -> Vec<Slot<'a>> {
    let n = all.len();
    if n <= shown(size) {
        return all.iter().map(Slot::One).collect();
    }
    // Why: the leading crumbs kept whole: the root alone at Compact, the
    // root and the first folder elsewhere; the current folder always.
    let (lead, tail) = if size.is_compact() { (1, 1) } else { (2, 2) };
    let mut out: Vec<Slot<'a>> = all[..lead].iter().map(Slot::One).collect();
    out.push(Slot::Folded(&all[lead..n - tail]));
    out.extend(all[n - tail..].iter().map(Slot::One));
    out
}

pub(super) fn crumbs<S: 'static>(
    t: &Tokens,
    path: &[Crumb],
    (size, locale): (SizeClass, Locale),
    send: impl Fn(&mut S, RowRef) + Copy + 'static,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let root = Crumb {
        id: RowRef(ROOT_ID.to_owned()),
        name: W::Drive.text(locale).to_owned(),
    };
    let all: Vec<Crumb> = std::iter::once(root).chain(path.iter().cloned()).collect();
    let current = all.len() - 1;
    let mut bar = row()
        .key(CRUMBS_KEY)
        .role("navigation")
        .label(W::Path.text(locale))
        .w_full()
        .min_w(s.none)
        .gap(s.xxs)
        .center_y();
    let mut at = 0;
    for (i, slot) in slots(&all, size).into_iter().enumerate() {
        if i > 0 {
            bar = bar.child(
                icon(&glyphs::CARET_RIGHT, t.icons.sm)
                    .color(k.c.icon_muted)
                    .a11y_hidden(),
            );
        }
        bar = bar.child(match slot {
            Slot::One(crumb) => {
                let el = one(t, crumb, at == current, size, send);
                at += 1;
                el
            },
            Slot::Folded(run) => {
                at += run.len();
                folded(t, run, (size, locale), send)
            },
        });
    }
    bar
}

fn target(t: &Tokens, key: String, label: String, size: SizeClass) -> El {
    let s = &t.layout.space;
    row()
        .key(key)
        .role("link")
        .label(label)
        .min_h(height(t, size))
        .min_w(height(t, size))
        .px(s.xxs)
        .center()
        .radius(t.layout.control_radius)
}

fn finish<S: 'static>(
    t: &Tokens,
    item: El,
    id: RowRef,
    send: impl Fn(&mut S, RowRef) + 'static,
) -> El {
    let ring = systemprompt_ui_components::focus::ring(t, item.focusable(true));
    t.kit
        .interactive(ring)
        .on_press(move |state: &mut S| send(state, id.clone()))
}

// Why: the folders between, as one crumb that opens the nearest of them;
// its label names every folder it holds.
fn folded<S: 'static>(
    t: &Tokens,
    run: &[Crumb],
    (size, locale): (SizeClass, Locale),
    send: impl Fn(&mut S, RowRef) + Copy + 'static,
) -> El {
    let names: Vec<&str> = run.iter().map(|c| c.name.as_str()).collect();
    let nearest = run
        .last()
        .map_or_else(|| RowRef(ROOT_ID.to_owned()), |c| c.id.clone());
    let item = target(
        t,
        FOLDED_KEY.to_owned(),
        strings::folded(locale, &names),
        size,
    )
    .child(
        text(strings::FOLDED)
            .font(TextRole::Body.style(t, size))
            .color(t.kit.c.text_muted)
            .a11y_hidden(),
    );
    finish(t, item, nearest, send)
}

// Why: the root is the Drive's own glyph, since the page's heading already
// says Drive. A shown name is never cut: the current folder wraps rather
// than lose a word.
fn one<S: 'static>(
    t: &Tokens,
    crumb: &Crumb,
    current: bool,
    size: SizeClass,
    send: impl Fn(&mut S, RowRef) + Copy + 'static,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let root = crumb.id.as_str() == ROOT_ID;
    let (role, ink) = if current {
        (TextRole::BodyStrong, k.c.text_base)
    } else {
        (TextRole::Body, k.c.text_muted)
    };
    let mut item = target(
        t,
        format!("crumb-{}", crumb.id.as_str()),
        crumb.name.clone(),
        size,
    );
    item = if root {
        item.child(
            icon(&glyphs::FOLDER, t.icons.md)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        )
    } else {
        let words = text(crumb.name.clone())
            .font(role.style(t, size))
            .color(ink)
            .a11y_hidden();
        item.child(if current {
            words.wrap().shrink().min_w(s.none)
        } else {
            words
        })
    };
    // Why: a current folder's name may shrink in a narrow pane; the root is
    // its glyph alone and keeps the whole target.
    item = match (current, root) {
        (true, false) => item.shrink().min_w(s.none).current(Current::Location),
        (true, true) => item.current(Current::Location),
        (false, _) => item,
    };
    finish(t, item, crumb.id.clone(), send)
}
