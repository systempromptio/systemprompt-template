//! What a Settings sheet holds: the instances to switch between, the
//! address of one to add, or the question before signing out. The host
//! lays it over its frame its own way; this is the sheet's content.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, text};
use systemprompt_ui_sections::settings::{SettingsIntent, SettingsState, Sheet};

use super::GroupedHost;
use super::parts::{Choice, Group, action, choice, footnote, press, said};
use super::words::PageWords;

fn title(t: &Tokens, words: String) -> El {
    text(words.clone())
        .key("sheet-title")
        .role("heading")
        .label(words)
        .font(t.kit.ty.ui_medium)
        .color(t.kit.c.text_base)
        .wrap()
        .w_full()
        .px(t.layout.space.md)
}

fn problem(t: &Tokens, state: &SettingsState) -> Option<El> {
    let problem = state.sheet_problem?;
    let row = said(t, "sheet-problem", "alert", state.problem_text(problem));
    Some(Group::new("sheet-problem", vec![row]).draw(t))
}

fn cancel<S: 'static>(t: &Tokens, state: &SettingsState, host: GroupedHost<S>) -> El {
    let row = action(
        t,
        "sheet-cancel",
        PageWords::Cancel.text(state.locale),
        t.kit.c.text_accent,
        press(host.send, SettingsIntent::CloseSheet),
    );
    Group::new("sheet-cancel", vec![row]).draw(t)
}

fn instances<S: 'static>(t: &Tokens, state: &SettingsState, host: GroupedHost<S>) -> Vec<El> {
    let l = state.locale;
    let mut rows: Vec<El> = state
        .instances
        .iter()
        .map(|instance| {
            let row = Choice {
                key: format!("instance-{}", instance.id),
                title: &instance.name,
                about: Some(&instance.address),
                chosen: instance.active,
            };
            let to = SettingsIntent::SwitchTo(instance.id.clone());
            choice(t, l, &row, press(host.send, to))
        })
        .collect();
    rows.push(action(
        t,
        "add-instance",
        PageWords::AddInstance.text(l),
        t.kit.c.text_accent,
        press(host.send, SettingsIntent::AddInstance),
    ));
    vec![
        title(t, PageWords::Instances.text(l).to_owned()),
        Group::new("instances", rows).draw(t),
    ]
}

fn add<S: 'static>(t: &Tokens, state: &SettingsState, host: GroupedHost<S>) -> Vec<El> {
    let l = state.locale;
    let field = TextFieldProps::new("instance-address", PageWords::AddressLabel.text(l))
        .placeholder(PageWords::AddressHint.text(l))
        .view(t, &state.address, host.address);
    let submit = action(
        t,
        "submit-instance",
        PageWords::Continue.text(l),
        t.kit.c.text_accent,
        press(host.send, SettingsIntent::SubmitInstance),
    );
    vec![
        title(t, PageWords::AddInstance.text(l).to_owned()),
        col()
            .key("address")
            .w_full()
            .px(t.layout.space.md)
            .child(field),
        Group::new("submit", vec![submit.busy(state.busy)]).draw(t),
    ]
}

fn sign_out<S: 'static>(t: &Tokens, state: &SettingsState, host: GroupedHost<S>) -> Vec<El> {
    let l = state.locale;
    let instance = state
        .account
        .ready()
        .map_or("", |account| account.instance.as_str());
    let words = if state.busy {
        PageWords::SigningOut
    } else {
        PageWords::SignOut
    };
    let confirm = action(
        t,
        "confirm-sign-out",
        words.text(l),
        t.kit.c.danger.fg,
        press(host.send, SettingsIntent::ConfirmSignOut),
    );
    let body = PageWords::SignOutBody.say(l, &[("device", state.device.name(l))]);
    vec![
        title(t, PageWords::SignOutAsk.say(l, &[("instance", instance)])),
        footnote(t, "sheet-body".to_owned(), body),
        Group::new("confirm", vec![confirm.busy(state.busy)]).draw(t),
    ]
}

// Why: the host owns the scrim, the edge the sheet rises from and its safe
// area; None means no sheet is up.
pub fn settings_sheet<S: 'static>(
    t: &Tokens,
    state: &SettingsState,
    host: GroupedHost<S>,
) -> Option<El> {
    let content = match state.sheet? {
        Sheet::Instances => instances(t, state, host),
        Sheet::AddInstance => add(t, state, host),
        Sheet::SignOut => sign_out(t, state, host),
    };
    Some(
        col()
            .key("settings-sheet")
            .role("dialog")
            .w_full()
            .gap(t.layout.space.md)
            .children(content)
            .children(problem(t, state))
            .child(cancel(t, state, host)),
    )
}
