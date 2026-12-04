//! The Instances page on the page scaffold: its title and one line with
//! Add instance as the page's one primary action, then the instances in the
//! person's order on the kit's drag list inside a section card, each with
//! its status and its actions. Loading is skeleton rows in a row's own shape
//! inside the same section card, and Add instance stays enabled while the
//! list loads, since adding needs nothing the list holds;
//! empty is the scaffold's empty state; offline and stale keep the rows
//! under a line saying so; failed and a refusal by policy say why and what
//! to do. A failed action is one line over the list. Removing asks first;
//! adding opens the address dialog.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::drag_list::{DragItem, DragList, DragState};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::page::{Empty, Page, loading, section_card};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::RowKind;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::add::add_dialog;
use super::row::{AccountsLook, button, instance_row};
use super::words::AccountsWords as W;
use super::{AccountsIntent, InstancesEdits, InstancesHost, InstancesPage, send};
use crate::governance::{
    Failure, PageLoad, failed_in, muted_line, refused_in, stale_line_in, touch_height,
};

pub const INSTANCES_KEY: &str = "instances";
pub const ADD_KEY: &str = "instances-add";
pub const REMOVE_KEY: &str = "instances-remove";

// Why: the placeholder count a person with a few instances sees.
const SKELETON_ROWS: usize = 3;

fn drag<S: InstancesHost>(state: &mut S) -> &mut DragState {
    &mut state.instances_edits().drag
}

fn moved<S: InstancesHost>(state: &mut S, from: usize, to: usize) {
    state.instances_reorder(from, to);
}

fn add_action<S: InstancesHost>(look: AccountsLook<'_>, page: &InstancesPage) -> El {
    let (t, size, l) = (look.t, look.size, look.l);
    ButtonProps::new("instances-add-open", W::Add.text(l))
        .kind(ButtonKind::Primary)
        .disabled(matches!(page.load, PageLoad::Refused(_)))
        .view(t, |st: &mut S| send(st, AccountsIntent::OpenAdd))
        .min_h(touch_height(t, size))
}

fn empty(look: AccountsLook<'_>) -> El {
    Empty::new(
        "instances-empty",
        W::EmptyTitle.text(look.l),
        W::Empty.text(look.l),
    )
    .build(look.t, look.size)
}

fn list<S: InstancesHost>(
    look: AccountsLook<'_>,
    page: &InstancesPage,
    (edits, reduced): (&InstancesEdits, bool),
    layer: &mut Vec<El>,
) -> El {
    let l = look.l;
    let mut list = DragList::new("instances-list", W::List.text(l), drag::<S>, moved::<S>)
        .locale(l)
        .size_class(look.size)
        .reduced_motion(reduced)
        .move_menu(false)
        .disabled(page.renaming.is_some());
    for r in &page.rows {
        list = list.item(DragItem {
            id: r.id.as_str().to_owned(),
            label: r.label.clone(),
            body: instance_row::<S>(look, page, (r, &edits.name), layer),
        });
    }
    let list = list.build(look.t, &edits.drag, layer);
    section_card(look.t, "instances", (None, None), vec![list])
}

fn rows<S: InstancesHost>(
    look: AccountsLook<'_>,
    page: &InstancesPage,
    parts: (&InstancesEdits, bool),
    layer: &mut Vec<El>,
) -> Vec<El> {
    if page.rows.is_empty() {
        return vec![empty(look)];
    }
    vec![list::<S>(look, page, parts, layer)]
}

fn state<S: InstancesHost>(
    look: AccountsLook<'_>,
    page: &InstancesPage,
    parts: (&InstancesEdits, bool),
    layer: &mut Vec<El>,
) -> Vec<El> {
    let (t, size, l) = (look.t, look.size, look.l);
    match &page.load {
        PageLoad::Loading => vec![section_card(
            t,
            "instances",
            (None, None),
            vec![loading(
                t,
                "instances-loading",
                (RowKind::Subtitled, SKELETON_ROWS),
                l,
            )],
        )],
        PageLoad::Failed { cause } => {
            let retry = button::<S>(
                look,
                "instances-retry".to_owned(),
                (W::Retry.text(l), ButtonKind::Secondary),
                AccountsIntent::Retry,
            );
            let failure = Failure {
                key: "instances-failed",
                title: W::Unavailable.text(l),
                cause,
            };
            vec![failed_in(t, &failure, size, retry, l)]
        },
        PageLoad::Refused(refusal) => {
            let ask = button::<S>(
                look,
                "instances-ask".to_owned(),
                (crate::governance::ask_access(l), ButtonKind::Secondary),
                AccountsIntent::AskForAccess,
            );
            vec![refused_in(t, ("instances-refused", refusal), size, ask, l)]
        },
        PageLoad::Empty => vec![empty(look)],
        PageLoad::Ready => rows::<S>(look, page, parts, layer),
        PageLoad::Offline => {
            let mut out = vec![muted_line(t, "instances-offline", W::Offline.text(l), size)];
            out.extend(rows::<S>(look, page, parts, layer));
            out
        },
        PageLoad::Stale { since, cause } => {
            let mut out = vec![stale_line_in(
                t,
                "instances-stale",
                (*since, cause),
                size,
                l,
            )];
            out.extend(rows::<S>(look, page, parts, layer));
            out
        },
    }
}

// Why: Cancel stands first and takes focus, as a destructive confirm's
// does, so a stray Enter keeps the instance.
fn remove_dialog<S: InstancesHost>(t: &Tokens, page: &InstancesPage, layer: &mut Vec<El>) {
    let l = page.locale;
    let Some(r) = page.removing.as_ref().and_then(|id| page.row(id)) else {
        return;
    };
    Dialog::new(REMOVE_KEY, W::RemoveTitle.say(l, &[("label", &r.label)]))
        .open(true)
        .description(W::RemoveBody.text(l))
        .on_close(|s: &mut S| send(s, AccountsIntent::CancelRemove))
        .action(
            DialogAction::new("instances-remove-cancel", W::Cancel.text(l))
                .on_press(|s: &mut S| send(s, AccountsIntent::CancelRemove)),
        )
        .action(
            DialogAction::new("instances-remove-confirm", W::Remove.text(l))
                .kind(ActionKind::Danger)
                .on_press(|s: &mut S| send(s, AccountsIntent::ConfirmRemove)),
        )
        .build(t, layer);
}

// Why: overlays (the add and remove dialogs, the row menus) mount in
// `layer`, the overlay the host places at its root. `reduced` is
// `Cx::is_reduced_motion`, so a moved instance lands at once.
pub fn instances_page<S: InstancesHost>(
    t: &Tokens,
    page: &InstancesPage,
    edits: &InstancesEdits,
    (size, reduced): (SizeClass, bool),
    layer: &mut Vec<El>,
) -> El {
    let l = page.locale;
    let look = AccountsLook { t, size, l };
    let failed = page.failed.as_deref().map(|cause| {
        InlineNotice::new(
            "instances-action-failed",
            W::ActionFailed.say(l, &[("cause", cause)]),
        )
        .size_class(size)
        .build(t)
    });
    let built = Page::new(INSTANCES_KEY, W::Title.text(l))
        .description(W::Description.text(l))
        .action(add_action::<S>(look, page))
        .focusable_title(true)
        .size_class(size)
        .locale(l)
        .children(failed)
        .children(state::<S>(look, page, (edits, reduced), layer))
        .build(t);
    add_dialog::<S>(look, (page.adding.as_ref(), &edits.url), layer);
    remove_dialog::<S>(t, page, layer);
    built
}
