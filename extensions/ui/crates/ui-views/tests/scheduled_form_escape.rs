// Escape in the routine form through the key path the desktop host takes
// (the form's binding table read by frame::page_key): with the agent or
// model list open, Escape shuts only the list and the form stays; the next
// Escape cancels; an untouched form closes at once and a changed one asks
// first.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, TextEdit};
use systemprompt_ui_views::frame::{SizeClass, page_key};
use systemprompt_ui_views::scheduled::form::{
    FormPicker, RoutineFormIntent as I, RoutineFormRequest, dispatch, routine_form_bindings_in,
};

use crate::scheduled_form_support::{FormApp, app, fresh};

fn escape(host: &mut FormApp) -> bool {
    let ev = KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    };
    page_key(
        host,
        &ev,
        &routine_form_bindings_in(Locale::En),
        dispatch::<FormApp>,
    )
}

fn opened() -> FormApp {
    app(fresh(), SizeClass::Regular)
}

#[test]
fn escape_with_the_agent_list_open_shuts_only_the_list() {
    let mut host = opened();
    dispatch(&mut host, I::OpenAgents(true));
    assert_eq!(host.form.picker, Some(FormPicker::Agents));
    assert!(escape(&mut host));
    assert_eq!(host.form.picker, None);
    assert!(host.requests.is_empty(), "the form stays open");
    assert!(!host.form.discard_open);
    assert!(escape(&mut host));
    assert_eq!(host.requests, vec![RoutineFormRequest::Close]);
}

#[test]
fn escape_with_the_model_list_open_shuts_only_the_list() {
    let mut host = opened();
    dispatch(&mut host, I::OpenModels(true));
    assert!(escape(&mut host));
    assert_eq!(host.form.picker, None);
    assert_eq!(host.requests.len(), 0);
}

#[test]
fn a_changed_form_with_a_list_open_shuts_the_list_then_asks_before_closing() {
    let mut host = opened();
    host.form.name = TextEdit::new("Nightly triage");
    dispatch(&mut host, I::OpenAgents(true));
    assert!(escape(&mut host));
    assert_eq!(host.form.picker, None);
    assert!(!host.form.discard_open);
    assert!(escape(&mut host));
    assert!(host.form.discard_open);
    assert_eq!(host.requests.len(), 0);
}

#[test]
fn escape_on_an_untouched_form_closes_it() {
    let mut host = opened();
    assert!(escape(&mut host));
    assert_eq!(host.requests, vec![RoutineFormRequest::Close]);
}
