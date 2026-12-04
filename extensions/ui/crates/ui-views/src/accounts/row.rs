//! One instance in the list: its status dot, its name with an Active chip
//! and its host over how it stands, the one action it needs first and its
//! menu (make active, rename, remove). While its name is edited it is a
//! kit field with Save and Cancel; while an action runs on it a spinner
//! stands in place of its action.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::{Chip, ChipSize, ChipTone};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::indicators::{Spinner, SpinnerSize, StatusDot};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::{glyphs, typography};

use super::words::AccountsWords as W;
use super::{
    AccountsIntent, InstanceRow, InstanceStatus, InstancesHost, InstancesPage, send, status,
};
use crate::governance::{icon_hit, icon_size, touch_height, two_line_height};

// Why: what every part of a row reads: the tokens, the size class and the
// language.
#[derive(Clone, Copy)]
pub(super) struct AccountsLook<'a> {
    pub t: &'a Tokens,
    pub size: SizeClass,
    pub l: Locale,
}

pub(super) fn button<S: InstancesHost>(
    look: AccountsLook<'_>,
    key: String,
    (words, kind): (&str, ButtonKind),
    intent: AccountsIntent,
) -> El {
    ButtonProps::new(key, words.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .view(look.t, move |s: &mut S| send(s, intent.clone()))
        .min_h(touch_height(look.t, look.size))
}

fn item<S: InstancesHost>(key: String, words: &str, intent: AccountsIntent) -> MenuItem {
    MenuItem::new(key, words).on_select(move |s: &mut S| send(s, intent.clone()))
}

fn menu<S: InstancesHost>(
    look: AccountsLook<'_>,
    // Why: the row's index and the list's length: the drag list's own move
    // menu is off, so this menu carries Move up and Move down.
    (r, place): (&InstanceRow, (usize, usize)),
    open: bool,
    layer: &mut Vec<El>,
) -> El {
    let (t, l) = (look.t, look.l);
    let key = format!("instance-{}", r.id.as_str());
    let label = W::RowMenu.say(l, &[("label", &r.label)]);
    let id = r.id.clone();
    let trigger = IconButtonProps::new(format!("{key}-more"), &glyphs::MORE, label.clone())
        .kind(IconButtonKind::Ghost)
        .size(icon_size(look.size))
        .expanded(open)
        .view(t, move |s: &mut S| {
            send(s, AccountsIntent::ToggleMenu(id.clone()));
        })
        .min_w(icon_hit(t, look.size))
        .min_h(icon_hit(t, look.size));
    let mut menu = Menu::new(format!("{key}-menu"), label, trigger)
        .open(open)
        .on_close(|s: &mut S| send(s, AccountsIntent::CloseMenu));
    if r.status == InstanceStatus::SignedIn && !r.active {
        menu = menu.item(item::<S>(
            format!("{key}-activate"),
            W::MakeActive.text(l),
            AccountsIntent::Activate(r.id.clone()),
        ));
    }
    let at = (place.0 > 0, place.0 + 1 < place.1);
    if at.0 {
        menu = menu.item(item::<S>(
            format!("{key}-move-up"),
            W::MoveUp.text(l),
            AccountsIntent::MoveUp(r.id.clone()),
        ));
    }
    if at.1 {
        menu = menu.item(item::<S>(
            format!("{key}-move-down"),
            W::MoveDown.text(l),
            AccountsIntent::MoveDown(r.id.clone()),
        ));
    }
    menu.item(item::<S>(
        format!("{key}-rename"),
        W::Rename.text(l),
        AccountsIntent::StartRename(r.id.clone()),
    ))
    .separator(format!("{key}-menu-end"))
    .item(
        item::<S>(
            format!("{key}-remove"),
            W::Remove.text(l),
            AccountsIntent::AskRemove(r.id.clone()),
        )
        .danger(true),
    )
    .build(t, layer)
}

fn copy(look: AccountsLook<'_>, r: &InstanceRow, key: &str) -> El {
    let (t, size, l) = (look.t, look.size, look.l);
    let s = &t.layout.space;
    let title = row()
        .key(format!("{key}-title"))
        .gap(s.xs)
        .center_y()
        .min_w(s.none)
        .child(
            typography::body_strong(t, size, r.label.clone())
                .truncate()
                .shrink()
                .min_w(s.none),
        )
        .children(r.active.then(|| {
            Chip::new(format!("{key}-active"), W::Active.text(l))
                .tone(ChipTone::AccentSubtle)
                .size(ChipSize::Sm)
                .build(t)
        }));
    let meta = W::RowMeta.say(l, &[("host", &r.host), ("status", &status::line(l, r))]);
    col()
        .key(format!("{key}-copy"))
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .gap(s.none)
        .child(title)
        .child(
            typography::meta(t, size, meta)
                .key(format!("{key}-meta"))
                .wrap(),
        )
}

fn renaming<S: InstancesHost>(
    look: AccountsLook<'_>,
    page: &InstancesPage,
    name: &TextEdit,
    key: &str,
) -> El {
    let (t, l) = (look.t, look.l);
    let error = page.rename_problem.map(|p| match p {
        super::RenameProblem::Empty => W::RenameEmpty.text(l).to_owned(),
        super::RenameProblem::Taken => W::RenameTaken.text(l).to_owned(),
    });
    let field = TextFieldProps::new(format!("{key}-name"), W::RenameField.text(l))
        .labelless()
        .autofocus()
        .error(error)
        .view_with(
            t,
            name,
            |s: &mut S| &mut s.instances_edits().name,
            |input| input.on_submit(|s: &mut S, _| send(s, AccountsIntent::SaveRename)),
        )
        .grow(1.0);
    row()
        .key(format!("{key}-rename-row"))
        .grow(1.0)
        .gap(t.layout.space.xs)
        .center_y()
        .child(field)
        .child(button::<S>(
            look,
            format!("{key}-rename-cancel"),
            (W::Cancel.text(l), ButtonKind::Ghost),
            AccountsIntent::CancelRename,
        ))
        .child(button::<S>(
            look,
            format!("{key}-rename-save"),
            (W::Save.text(l), ButtonKind::Primary),
            AccountsIntent::SaveRename,
        ))
}

fn action<S: InstancesHost>(
    look: AccountsLook<'_>,
    r: &InstanceRow,
    busy: bool,
    key: &str,
) -> Option<El> {
    if busy {
        return Some(
            Spinner::new()
                .size(SpinnerSize::Small)
                .label(W::Working.text(look.l))
                .build(look.t),
        );
    }
    status::primary(r).map(|(words, intent)| {
        button::<S>(
            look,
            format!("{key}-action"),
            (words.text(look.l), ButtonKind::Secondary),
            intent,
        )
    })
}

// Why: the body the drag list holds for one instance; the list draws its
// handle and its move menu around it.
pub(super) fn instance_row<S: InstancesHost>(
    look: AccountsLook<'_>,
    page: &InstancesPage,
    (r, name): (&InstanceRow, &TextEdit),
    layer: &mut Vec<El>,
) -> El {
    let t = look.t;
    let s = &t.layout.space;
    let key = format!("instance-{}", r.id.as_str());
    let line = status::line(look.l, r);
    let dot = StatusDot::new(format!("{key}-dot"), status::tone(&r.status), line.clone())
        .pulse(r.status == InstanceStatus::Checking)
        .build(t);
    let base = row()
        .key(key.clone())
        .role("group")
        .label(r.label.clone())
        .description(line)
        .w_full()
        .min_h(if look.size.is_compact() {
            two_line_height(t, look.size)
        } else {
            look.size.row_height(t)
        })
        .gap(s.sm)
        .center_y()
        .child(dot);
    if page.renaming.as_ref() == Some(&r.id) {
        return base.child(renaming::<S>(look, page, name, &key));
    }
    let busy = page.busy.as_ref() == Some(&r.id);
    let index = page.rows.iter().position(|row| row.id == r.id).unwrap_or(0);
    let place = (index, page.rows.len());
    let open = page.menu.as_ref() == Some(&r.id);
    base.child(copy(look, r, &key))
        .children(action::<S>(look, r, busy, &key))
        .child(menu::<S>(look, (r, place), open, layer))
}
