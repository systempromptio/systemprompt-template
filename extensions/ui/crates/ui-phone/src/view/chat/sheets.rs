//! What the Conversation section opens over the page, as the phone presents it:
//! a session's menu, the rename field, the agent picker and a message's menu as
//! bottom sheets, and a delete as a confirmation.
//!
//! Each lists only what the phone serves, and each press goes back to the
//! section.

use systemprompt_ui_components::action_sheet::ActionRow;
use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_sections::conversation::model::SessionRow;
use systemprompt_ui_sections::conversation::{
    ComposerSheet, ConversationCapability, ConversationIntent as I, ConversationState,
};
use systemprompt_ui_views::conversation::ConversationWords as W;

use super::super::Ctx;
use super::super::overlay::{Confirm, Sheet};
use super::send;
use crate::state::PhoneState;

pub(crate) const RENAME_FIELD_KEY: &str = "rename-title";

fn press(intent: I) -> impl Fn(&mut PhoneState) + Clone + 'static {
    move |s: &mut PhoneState| send(s, intent.clone())
}

// Why: Rename, Archive (Restore in the archived view) and Delete, each only
// where the phone serves it; the section never opens a menu with none.
fn session_menu(c: &Ctx<'_>, s: &PhoneState, st: &ConversationState, found: &SessionRow) {
    let l = st.locale;
    let id = &found.id;
    let title = found.heading().title;
    let mut sheet = Sheet::new("session-menu", title, press(I::CloseMenu));
    if st.can(ConversationCapability::Rename) {
        let rename = press(I::StartRename(id.clone()));
        let row = ActionRow::new("session-rename", W::Rename.text(l)).glyph(&glyphs::PENCIL);
        sheet = sheet.command(c, row.on_press(rename));
    }
    if st.can(ConversationCapability::Archive) {
        let (words, intent) = if st.sessions.archived {
            (W::Restore, I::Restore(id.clone()))
        } else {
            (W::Archive, I::Archive(id.clone()))
        };
        let row = ActionRow::new("session-archive", words.text(l)).glyph(&glyphs::ARCHIVE);
        sheet = sheet.command(c, row.on_press(press(intent)));
    }
    if st.can(ConversationCapability::Delete) {
        let delete = press(I::AskDelete(id.clone()));
        let row = ActionRow::new("session-delete", W::Delete.text(l))
            .glyph(&glyphs::TRASH)
            .danger(true);
        sheet = sheet.command(c, row.on_press(delete));
    }
    c.overlay.sheet(c, s, sheet);
}

fn rename(c: &Ctx<'_>, s: &PhoneState, st: &ConversationState) {
    let l = st.locale;
    let field = TextFieldProps::new("rename-field", W::TitleField.text(l))
        .input_key(RENAME_FIELD_KEY)
        .view(c.t, &st.rename, |s: &mut PhoneState| {
            &mut s.conversation.rename
        });
    let button = |key: &'static str, words: W, kind: ButtonKind, intent: I| {
        let built = ButtonProps::new(key, words.text(l))
            .size(super::super::control(c.size))
            .kind(kind)
            .view(c.t, press(intent));
        super::super::touch(built, c).grow(1.0)
    };
    let actions = row()
        .key("rename-actions")
        .w_full()
        .gap(c.t.layout.space.xs)
        .child(button(
            "rename-cancel",
            W::Cancel,
            ButtonKind::Secondary,
            I::CancelRename,
        ))
        .child(button(
            "rename-save",
            W::Save,
            ButtonKind::Primary,
            I::CommitRename,
        ));
    let sheet = Sheet::new("rename", W::RenameTitle.text(l), press(I::CancelRename))
        .child(super::super::touch(field, c))
        .child(actions);
    c.overlay.sheet(c, s, sheet);
}

fn delete(c: &Ctx<'_>, st: &ConversationState, found: &SessionRow) {
    let l = st.locale;
    let title = found.heading().title;
    let ask = Confirm {
        key: "delete-conversation",
        title: W::DeleteTitle.text(l).to_owned(),
        body: W::DeleteBody.say(l, &[("title", title.as_str())]),
        cancel: W::Cancel.text(l).to_owned(),
        accept: W::Delete.text(l).to_owned(),
        destructive: true,
    };
    c.overlay
        .confirm(c, ask, press(I::CancelDelete), press(I::ConfirmDelete));
}

// Why: every agent with what it is for; the one a send starts with is
// ticked, and a press picks another.
fn agents(c: &Ctx<'_>, s: &PhoneState, st: &ConversationState) {
    let l = st.locale;
    let chosen = st.starting_agent().map(|agent| agent.name.as_str());
    let mut sheet = Sheet::new("agents", W::ChooseAgent.text(l), press(I::CloseSheet));
    for agent in &st.agents {
        let name = agent.name.as_str();
        let on = chosen == Some(name);
        let label = agent.label();
        let mut item = ListRow::new(format!("pick-{name}"), label.clone())
            .leading(Avatar::new(name, label).build(c.t))
            .selected(on)
            .size_class(c.size)
            .flush()
            .on_press(press(I::PickAgent(agent.name.clone())));
        if !agent.description.trim().is_empty() {
            item = item.subtitle(agent.description.clone());
        }
        if on {
            let tick = icon(&kit_glyphs::CHECK, c.t.icons.md).color(c.t.phone.signal);
            item = item.trailing(tick.a11y_hidden());
        }
        sheet = sheet.child(item.build(c.t));
    }
    c.overlay.sheet(c, s, sheet);
}

fn message_menu(c: &Ctx<'_>, s: &PhoneState, st: &ConversationState, line: usize) {
    let l = st.locale;
    let mut sheet = Sheet::new(
        "message-menu",
        W::MessageMenu.text(l),
        press(I::CloseMessageMenu),
    );
    let offered = [
        (
            ConversationCapability::Copy,
            "message-copy",
            W::Copy,
            &kit_glyphs::COPY,
            I::Copy(line),
        ),
        (
            ConversationCapability::Retry,
            "message-retry",
            W::Retry,
            &glyphs::REFRESH,
            I::Retry(line),
        ),
        (
            ConversationCapability::EditResend,
            "message-edit",
            W::EditResend,
            &glyphs::PENCIL,
            I::EditResend(line),
        ),
        (
            ConversationCapability::Revert,
            "message-revert",
            W::Revert,
            &glyphs::UNDO,
            I::Revert(line),
        ),
    ];
    for (capability, key, words, glyph, intent) in offered {
        if st.can(capability) {
            let row = ActionRow::new(key, words.text(l)).glyph(glyph);
            sheet = sheet.command(c, row.on_press(press(intent)));
        }
    }
    let select = ActionRow::new("message-select", W::SelectText.text(l))
        .glyph(&kit_glyphs::CURSOR_TEXT)
        .on_press(press(I::SelectText(line)));
    sheet = sheet.command(c, select);
    c.overlay.sheet(c, s, sheet);
}

// Why: the message's words alone, selectable, so a part of it can be
// copied with the system's own handles.
fn select(c: &Ctx<'_>, s: &PhoneState, st: &ConversationState, words: &str) {
    let l = st.locale;
    let body = text(words.to_owned())
        .key("select-text")
        .font(c.t.kit.ty.body)
        .color(c.t.phone.text)
        .wrap()
        .selectable(true);
    let sheet = Sheet::new("select", W::SelectText.text(l), press(I::CloseSelect))
        .child(body)
        .action(c, "select-done", W::Done.text(l), press(I::CloseSelect));
    c.overlay.sheet(c, s, sheet);
}

pub(in super::super) fn sheets(c: &Ctx<'_>, s: &PhoneState) {
    let st = &s.conversation;
    if let Some(found) = st.menu_row() {
        session_menu(c, s, st, found);
    }
    if st.renaming.is_some() {
        rename(c, s, st);
    }
    if let Some(found) = st.deleting.as_ref().and_then(|row| st.sessions.row(row)) {
        delete(c, st, found);
    }
    if st.sheet == Some(ComposerSheet::Agents) {
        agents(c, s, st);
    }
    if let Some(line) = st.message_menu {
        message_menu(c, s, st, line);
    }
    if let Some(words) = st.selecting.and_then(|line| st.line_text(line)) {
        select(c, s, st, words);
    }
}
