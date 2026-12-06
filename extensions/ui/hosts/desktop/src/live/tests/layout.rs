//! The person's layout: the conversation's width and which parts of a
//! message show, chosen from the host's methods and from Settings >
//! Appearance, reach the frame, are written to the window file (and put
//! back when the write fails) and come back on a relaunch; the
//! conversation's own text size, which only the transcript and the composer
//! draw with.

use systemprompt_device::view::AccountStatus;
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::frame::TimelineWidth;
use systemprompt_ui_views::settings::{ChatSize, Pref, SaveState};

use super::super::effect::Listed;
use super::super::layout::{SavedLayout, SavedWidth, set_pref};
use super::super::{Effect, Event, LiveApp, Start};
use super::sessions::row;
use super::{account, failed, signed_in};

fn on_a_session() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(1, 10), row(2, 20)],
        children: Vec::new(),
    })));
    app.on(Event::Started(Ok(row(3, 30))));
    app.take_effects();
    app
}

#[test]
fn a_width_is_written_and_comes_back_on_a_relaunch() {
    let mut app = on_a_session();
    set_pref(&mut app, Pref::Timeline(TimelineWidth::Wide));
    assert_eq!(app.layout().timeline, TimelineWidth::Wide);
    assert_eq!(app.settings.saves.get("timeline"), SaveState::Saving);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::SavePrefs(p)] if p.layout.timeline == SavedWidth::Wide
    ));
    app.on(Event::PrefsSaved(Ok(())));
    assert_eq!(app.settings.saves.get("timeline"), SaveState::Saved);
    let again = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        prefs: app.prefs(),
        ..Start::default()
    });
    assert_eq!(again.layout().timeline, TimelineWidth::Wide);
}

#[test]
fn the_same_choice_writes_nothing_and_a_failed_write_is_put_back() {
    let mut app = on_a_session();
    set_pref(&mut app, Pref::Timeline(TimelineWidth::Comfortable));
    assert_eq!(app.take_effects().len(), 0);
    set_pref(&mut app, Pref::Timeline(TimelineWidth::Focused));
    app.take_effects();
    app.on(Event::PrefsSaved(Err(failed("the disk is full"))));
    assert_eq!(app.layout().timeline, TimelineWidth::Comfortable);
    assert!(matches!(
        app.settings.saves.get("timeline"),
        SaveState::Refused { cause } if cause.contains("full")
    ));
}

#[test]
fn a_settings_change_reaches_the_frame_and_the_reading() {
    let mut app = on_a_session();
    set_pref(&mut app, Pref::Timeline(TimelineWidth::Wide));
    set_pref(&mut app, Pref::WrapCode(false));
    assert_eq!(app.frame_layout().timeline, TimelineWidth::Wide);
    assert!(!app.frame_layout().wrap_code);
    assert_eq!(app.prefs().layout.timeline, SavedWidth::Wide);
    assert!(!app.prefs().layout.wrap_code);
}

#[test]
fn a_choice_this_window_does_not_apply_is_refused_not_saved() {
    let mut app = on_a_session();
    set_pref(&mut app, Pref::FontSize(2));
    assert_eq!(app.take_effects().len(), 0);
    assert!(matches!(
        app.settings.saves.get("font-size"),
        SaveState::Refused { .. }
    ));
}

#[test]
fn a_larger_chat_size_grows_the_conversation_and_leaves_the_rest_alone() {
    let mut app = on_a_session();
    let t = current().tokens(false);
    assert!(std::ptr::eq(app.chat_tokens(t), t));
    set_pref(&mut app, Pref::ChatSize(ChatSize::Large));
    assert_eq!(app.settings.saves.get("chat-size"), SaveState::Saving);
    let chat = app.chat_tokens(t);
    assert!(chat.kit.ty.body.size > t.kit.ty.body.size);
    assert!(chat.kit.ty.ui.size > t.kit.ty.ui.size);
    assert_eq!(chat.kit.ty.body.size, t.headings.title.size);
    assert_eq!(current().tokens(false).kit.ty.body.size, t.kit.ty.body.size);
    assert!(std::ptr::eq(app.chat_tokens(t), chat));
    set_pref(&mut app, Pref::ChatSize(ChatSize::VeryLarge));
    assert!(app.chat_tokens(t).kit.ty.ui.size > chat.kit.ty.ui.size);
}

#[test]
fn a_chat_size_is_written_and_comes_back_on_a_relaunch() {
    let mut app = on_a_session();
    set_pref(&mut app, Pref::ChatSize(ChatSize::Large));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::SavePrefs(p)] if p.layout.chat_size() == ChatSize::Large
    ));
    app.on(Event::PrefsSaved(Ok(())));
    assert_eq!(app.settings.saves.get("chat-size"), SaveState::Saved);
    let again = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        prefs: app.prefs(),
        ..Start::default()
    });
    assert_eq!(again.chat_size(), ChatSize::Large);
}

#[test]
fn normal_leaves_no_key_and_an_unknown_size_reads_normal() {
    let written = serde_json::to_value(SavedLayout::default()).unwrap_or_default();
    assert!(written.get("chat_size").is_none());
    let large = SavedLayout::default().with_chat_size(ChatSize::VeryLarge);
    let written = serde_json::to_value(large).unwrap_or_default();
    assert_eq!(written["chat_size"], "xlarge");
    let read: Option<SavedLayout> =
        serde_json::from_str(r#"{"chat_size":"huge","wrap_code":false}"#).ok();
    assert_eq!(
        read.map(|l| (l.chat_size(), l.wrap_code)),
        Some((ChatSize::Normal, false))
    );
}

#[test]
fn a_failed_chat_size_write_puts_the_last_one_back() {
    let mut app = on_a_session();
    set_pref(&mut app, Pref::ChatSize(ChatSize::Large));
    app.take_effects();
    app.on(Event::PrefsSaved(Err(failed("the disk is full"))));
    assert_eq!(app.chat_size(), ChatSize::Normal);
    assert!(matches!(
        app.settings.saves.get("chat-size"),
        SaveState::Refused { .. }
    ));
}
