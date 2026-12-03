//! Every instances intent, each to a ledger call or a host action.

use systemprompt_device::protocol::ids::AccountId;
use systemprompt_harness::client::instances::{ListStep, RenameError, instance_name};
use systemprompt_ui_views::accounts::{AccountsIntent, RenameProblem};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp};
use super::model::name_text;
use super::{InstancesEffect, account_of, add, open};

fn url_of(app: &LiveApp, id: &AccountId) -> Option<String> {
    app.accounts.account(id).map(|a| a.url.clone())
}

fn step(app: &mut LiveApp, row: &RowRef, step: ListStep) {
    if let Some(id) = account_of(app, row) {
        let accounts = app.accounts.accounts.clone();
        app.edit_ledger(|l| {
            l.reconcile(&accounts);
            l.step(&id, step)
        });
    }
}

// Why: the drag list reports places in the page's order, which is the
// ledger's once reconciled.
pub(super) fn reorder(app: &mut LiveApp, from: usize, to: usize) {
    let id = app
        .instances
        .ledger
        .ordered(&app.accounts.accounts)
        .get(from)
        .map(|a| a.id.clone());
    if let Some(id) = id {
        let accounts = app.accounts.accounts.clone();
        app.edit_ledger(|l| {
            l.reconcile(&accounts);
            l.move_to(&id, to)
        });
    }
}

fn start_rename(app: &mut LiveApp, row: RowRef) {
    let Some(id) = account_of(app, &row) else {
        return;
    };
    let name = app.accounts.account(&id).map_or_else(String::new, |a| {
        name_text(&instance_name(
            a,
            &app.instances.ledger,
            &app.accounts.accounts,
        ))
    });
    let desk = &mut app.instances;
    desk.edits.name = TextEdit::new(name);
    desk.rename_problem = None;
    desk.menu = None;
    desk.focus = Some(row.clone());
    desk.renaming = Some(row);
}

// Why: a name another instance already shows would read as that one, so it
// is refused as taken; an empty name gives the instance back its own.
fn save_rename(app: &mut LiveApp) {
    let Some(id) = app
        .instances
        .renaming
        .as_ref()
        .and_then(|r| account_of(app, r))
    else {
        return;
    };
    let typed = app.instances.edits.name.text.trim().to_owned();
    let taken = app.accounts.accounts.iter().any(|other| {
        other.id != id
            && name_text(&instance_name(
                other,
                &app.instances.ledger,
                &app.accounts.accounts,
            ))
            .eq_ignore_ascii_case(&typed)
    });
    if taken && !typed.is_empty() {
        app.instances.rename_problem = Some(RenameProblem::Taken);
        return;
    }
    let accounts = app.accounts.accounts.clone();
    match app.edit_ledger(|l| {
        l.reconcile(&accounts);
        l.rename(&id, &typed)
    }) {
        Ok(_) => {
            app.instances.renaming = None;
            app.instances.rename_problem = None;
        },
        Err(RenameError::Unknown { .. }) => app.instances.renaming = None,
        Err(RenameError::TooLong { .. } | RenameError::ControlCharacter) => {
            app.instances.rename_problem = Some(RenameProblem::Empty);
        },
    }
}

fn sign_in_again(app: &mut LiveApp, row: &RowRef) {
    let Some(id) = account_of(app, row) else {
        return;
    };
    if let Some(url) = url_of(app, &id) {
        app.instances.outcome = None;
        app.instances.reconnecting = Some(id.clone());
        app.instances.busy = Some(row.clone());
        app.push(Effect::Instances(InstancesEffect::SignIn {
            account: Some(id),
            url,
        }));
    }
}

fn recheck(app: &mut LiveApp, row: &RowRef) {
    if let Some(id) = account_of(app, row)
        && let Some(url) = url_of(app, &id)
    {
        app.instances.busy = Some(row.clone());
        app.push(Effect::Instances(InstancesEffect::Recheck {
            account: id,
            url,
        }));
    }
}

fn row_intent(app: &mut LiveApp, intent: AccountsIntent) {
    match intent {
        AccountsIntent::Activate(row) => {
            app.instances.pill_open = false;
            if let Some(id) = account_of(app, &row) {
                app.instances.busy = Some(row);
                app.push(Effect::Instances(InstancesEffect::Activate(id)));
            }
        },
        AccountsIntent::SignInAgain(row) => sign_in_again(app, &row),
        AccountsIntent::Recheck(row) => recheck(app, &row),
        AccountsIntent::StartRename(row) => start_rename(app, row),
        AccountsIntent::MoveUp(row) => step(app, &row, ListStep::Up),
        AccountsIntent::MoveDown(row) => step(app, &row, ListStep::Down),
        AccountsIntent::ToggleMenu(row) => {
            let open = app.instances.menu.as_ref() != Some(&row);
            app.instances.focus = Some(row.clone());
            app.instances.menu = open.then_some(row);
        },
        AccountsIntent::AskRemove(row) => {
            app.instances.menu = None;
            app.instances.removing = Some(row);
        },
        _ => {},
    }
}

fn confirm_remove(app: &mut LiveApp) {
    let row = app.instances.removing.take();
    if let Some(id) = row.as_ref().and_then(|r| account_of(app, r)) {
        app.instances.busy = row;
        app.push(Effect::Instances(InstancesEffect::Remove(id)));
    }
}

fn notice_intent(app: &mut LiveApp, intent: &AccountsIntent) {
    match intent {
        AccountsIntent::DismissNotice => app.instances.dismissed = app.accounts.active.clone(),
        AccountsIntent::RenewSession => {
            if let Some(a) = app.accounts.active_account() {
                let (id, url) = (a.id.clone(), a.url.clone());
                app.instances.renewing = true;
                app.instances.outcome = None;
                app.push(Effect::Instances(InstancesEffect::SignIn {
                    account: Some(id),
                    url,
                }));
            }
        },
        AccountsIntent::DismissExpiry => {
            app.instances.warned = super::model::expiry_until(app);
            app.instances.renewing = false;
        },
        AccountsIntent::CancelSignIn => {
            app.instances.reconnecting = None;
            app.instances.renewing = false;
            app.instances.busy = None;
            app.push(Effect::CancelSignIn);
        },
        _ => {},
    }
}

pub fn intent(app: &mut LiveApp, intent: AccountsIntent) {
    match intent {
        AccountsIntent::OpenAdd => add::open_add(app),
        AccountsIntent::CloseAdd => add::close_add(app),
        AccountsIntent::UrlEdited => add::url_edited(app),
        AccountsIntent::Connect => add::connect(app),
        AccountsIntent::SaveRename => save_rename(app),
        AccountsIntent::CancelRename => {
            app.instances.renaming = None;
            app.instances.rename_problem = None;
        },
        AccountsIntent::CloseMenu => app.instances.menu = None,
        AccountsIntent::ConfirmRemove => confirm_remove(app),
        AccountsIntent::CancelRemove => app.instances.removing = None,
        // Why: the last failure is cleared and the ledger read again.
        AccountsIntent::Retry => {
            app.instances.failed = None;
            app.push(Effect::Instances(InstancesEffect::Load));
        },
        // Why: access is granted on the instance, so the instance's own page opens.
        AccountsIntent::AskForAccess => {
            if let Some(url) = app.accounts.active_account().map(|a| a.url.clone()) {
                app.push(Effect::Instances(InstancesEffect::OpenInstance(url)));
            }
        },
        AccountsIntent::TogglePill => app.instances.pill_open = !app.instances.pill_open,
        AccountsIntent::ClosePill => app.instances.pill_open = false,
        AccountsIntent::OpenInstances => open(app),
        intent @ (AccountsIntent::DismissNotice
        | AccountsIntent::RenewSession
        | AccountsIntent::DismissExpiry
        | AccountsIntent::CancelSignIn) => notice_intent(app, &intent),
        row => row_intent(app, row),
    }
}
