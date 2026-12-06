//! The Sidebar group of the appearance section: every destination with a
//! switch that pins it to the sidebar's foot and, while pinned, a step up or
//! down in its order. Settings closes the list, always shown and locked; a
//! destination not pinned is reached from the foot's More row.

use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::settings::Shift;

use super::SettingsModel;
use super::appearance::{control, group};
use super::prefs::{Pref, PrefsAccess, SidebarPinRow};
use super::strings::LookWords;

pub const SIDEBAR_KEY: &str = "sidebar";

fn step<S: 'static>(
    t: &Tokens,
    (id, shift): (&str, Shift),
    label: &str,
    enabled: bool,
    set: super::prefs::PrefSet<S>,
) -> El {
    let (key, glyph) = match shift {
        Shift::Up => (format!("sidebar-up-{id}"), &kit_glyphs::CHEVRON_UP),
        Shift::Down => (format!("sidebar-down-{id}"), &kit_glyphs::CHEVRON_DOWN),
    };
    let id = id.to_owned();
    IconButtonProps::new(key, glyph, label)
        .kind(IconButtonKind::Ghost)
        .disabled(!enabled)
        .view(t, move |st: &mut S| {
            set(st, Pref::SidebarMove(id.clone(), shift));
        })
}

fn entry<S: 'static>(
    (t, l): (&Tokens, Locale),
    entry: &SidebarPinRow,
    (first, last): (bool, bool),
    size: SizeClass,
    set: super::prefs::PrefSet<S>,
) -> El {
    let s = &t.layout.space;
    let id = entry.id.clone();
    let pinned = entry.pinned;
    let key = format!("sidebar-pin-{}", entry.id);
    let switch =
        SwitchProps::new(key, entry.label.clone(), pinned).row(t, size, move |st: &mut S| {
            set(st, Pref::SidebarPin(id.clone(), !pinned));
        });
    row()
        .key(format!("sidebar-{}", entry.id))
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(col().grow(1.0).shrink().min_w(s.none).child(switch))
        .child(step(
            t,
            (&entry.id, Shift::Up),
            LookWords::SidebarMoveUp.text(l),
            pinned && !first,
            set,
        ))
        .child(step(
            t,
            (&entry.id, Shift::Down),
            LookWords::SidebarMoveDown.text(l),
            pinned && !last,
            set,
        ))
}

fn locked<S: 'static>((t, l): (&Tokens, Locale), size: SizeClass) -> El {
    let s = &t.layout.space;
    let switch = SwitchProps::new(
        "sidebar-pin-settings",
        LookWords::SidebarSettings.text(l),
        true,
    )
    .description(LookWords::SidebarSettingsLocked.text(l))
    .disabled(true)
    .row(t, size, |_: &mut S| {});
    row()
        .key("sidebar-settings")
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(col().grow(1.0).shrink().min_w(s.none).child(switch))
        .child(
            icon(&kit_glyphs::LOCK, t.icons.md)
                .color(t.kit.c.text_faint)
                .a11y_hidden(),
        )
}

pub(super) fn sidebar<S: 'static>(
    t: &Tokens,
    model: (&SettingsModel<'_>, Locale),
    access: &PrefsAccess<'_, S>,
    size: SizeClass,
) -> Option<El> {
    let rows = &access.prefs.sidebar;
    if rows.is_empty() || !access.offers("sidebar-pin") {
        return None;
    }
    let l = model.1;
    let set = access.set;
    let count = rows.iter().filter(|r| r.pinned).count();
    let mut at = 0;
    let mut list = vec![
        typography::meta(t, size, LookWords::SidebarAbout.text(l))
            .key("sidebar-about")
            .wrap(),
    ];
    for r in rows {
        let ends = if r.pinned {
            let ends = (at == 0, at + 1 == count);
            at += 1;
            ends
        } else {
            (true, true)
        };
        list.push(entry((t, l), r, ends, size, set));
    }
    list.push(locked::<S>((t, l), size));
    let body = col()
        .key("sidebar-list")
        .role("list")
        .label(LookWords::GroupSidebar.text(l))
        .w_full()
        .gap(t.layout.space.xxs)
        .children(list);
    Some(group(
        t,
        SIDEBAR_KEY,
        LookWords::GroupSidebar.text(l),
        size,
        vec![control(t, SIDEBAR_KEY, body, model, size)],
    ))
}
