use systemprompt_ui_tour::probe::{has_state, keyed_node};
use systemprompt_ui_views::components::theme::rune::{ElementInfo, Key, Runtime};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::scheduled::form::{
    FormLoad, ROUTINE_FORM_KEY, ROUTINE_PAGE_KEY, RoutineFormIntent as I, RoutineFormRequest,
    RoutineTrigger,
};

use crate::scheduled_form_support::{FormApp, app, fresh, view};
use crate::views_support::{REGULAR, find, focused, has, press, read, run};

const LAPTOP: (f32, f32) = (1000.0, 700.0);

fn ready() -> FormApp {
    app(fresh(), SizeClass::Regular)
}

fn loaded(load: FormLoad) -> FormApp {
    let mut form = fresh();
    form.load = load;
    app(form, SizeClass::Regular)
}

fn assert_fits<S: 'static>(rt: &Runtime<S>, window: (f32, f32)) {
    let all: Vec<ElementInfo> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.rect[2] > 0.0)
        .collect();
    for e in &all {
        let key = e.key.clone().unwrap_or_default();
        assert!(
            e.rect[0] + e.rect[2] <= window.0 + 0.5,
            "{key} ends at {} past the window",
            e.rect[0] + e.rect[2]
        );
    }
    for card in all
        .iter()
        .filter(|e| e.key.as_deref().is_some_and(|k| k.ends_with("-card")))
    {
        let right = card.rect[0] + card.rect[2];
        for inner in all
            .iter()
            .filter(|e| e.path.len() > card.path.len() && e.path.starts_with(&card.path))
        {
            assert!(
                inner.rect[0] + inner.rect[2] <= right + 0.5,
                "{:?} ends past its card {:?}",
                inner.key,
                card.key
            );
        }
    }
}

fn states<S: 'static>(rt: &Runtime<S>, key: &str, state: &str) -> bool {
    let tree = rt.accessibility_json();
    keyed_node(&tree, key).is_some_and(|n| has_state(n, state))
}

fn tab_to<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    for _ in 0..80 {
        if focused(rt).as_deref() == Some(key) {
            return;
        }
        press(rt, Key::Tab);
    }
    assert_eq!(focused(rt).as_deref(), Some(key));
}

#[test]
fn form_shows_its_page_title_and_form_region() {
    let rt = run(ready(), view, REGULAR, false);
    let title = find(&rt, &format!("{ROUTINE_PAGE_KEY}-title"));
    assert_eq!(title.role, "heading");
    let form = find(&rt, ROUTINE_FORM_KEY);
    assert_eq!(form.role, "form");
    assert_eq!(form.label.as_deref(), Some("New routine"));
    assert!(has(&rt, "routine-footer"));
}

#[test]
fn form_save_is_reached_by_tab_and_pressed_by_space() {
    let mut rt = run(ready(), view, LAPTOP, false);
    tab_to(&mut rt, "routine-save");
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    assert!(read(&mut rt, |s| s.form.attempted));
    assert!(read(&mut rt, |s| s.requests.is_empty()));
    assert!(has(&rt, "routine-attention-problem"));
}

#[test]
fn form_fits_its_cards_and_a_laptop_window() {
    let rt = run(ready(), view, LAPTOP, false);
    assert_fits(&rt, LAPTOP);
    let mut form = fresh();
    form.update(I::SetTrigger(RoutineTrigger::Cron));
    let rt = run(app(form, SizeClass::Regular), view, LAPTOP, false);
    assert_fits(&rt, LAPTOP);
}

#[test]
fn form_trigger_chip_reads_checked_and_keeps_focus_when_pressed() {
    let mut rt = run(ready(), view, LAPTOP, false);
    assert!(states(&rt, "routine-trigger-0", "checked"));
    assert!(states(&rt, "routine-trigger-1", "unchecked"));
    tab_to(&mut rt, "routine-trigger-1");
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    assert_eq!(read(&mut rt, |s| s.form.trigger), RoutineTrigger::Daily);
    assert!(states(&rt, "routine-trigger-1", "checked"));
    assert!(states(&rt, "routine-trigger-0", "unchecked"));
    assert_eq!(focused(&rt).as_deref(), Some("routine-trigger-1"));
    assert!(has(&rt, "routine-time"));
}

#[test]
fn form_failed_load_shows_the_notice_and_retry() {
    let failed = FormLoad::Failed {
        cause: "The instance did not answer".to_owned(),
    };
    let mut rt = run(loaded(failed), view, LAPTOP, false);
    assert!(has(&rt, "routine-failed"));
    assert!(!has(&rt, "routine-name"));
    assert!(!has(&rt, "routine-save"));
    assert_fits(&rt, LAPTOP);
    tab_to(&mut rt, "routine-retry");
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    let asked = read(&mut rt, |s| s.requests.clone());
    assert_eq!(asked, vec![RoutineFormRequest::Retry]);
}

#[test]
fn form_refused_and_loading_render_their_notices() {
    let refused = FormLoad::Refused {
        reason: "Routines are off for your role".to_owned(),
    };
    let rt = run(loaded(refused), view, LAPTOP, false);
    assert!(has(&rt, "routine-refused"));
    assert!(has(&rt, "routine-retry"));
    assert!(!has(&rt, "routine-name"));
    let rt = run(loaded(FormLoad::Loading), view, LAPTOP, false);
    assert!(has(&rt, "routine-loading"));
    let rt = run(loaded(FormLoad::Offline), view, LAPTOP, false);
    assert!(has(&rt, "routine-offline"));
}
