// The routine form drawn at every size and in every state: labelled, in
// reading order, with touch targets at Compact; the schedule editor's
// parts for each trigger, the live cron problem, the preview, the discard
// confirm, and every intent reachable from the keyboard or the palette.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::scheduled::form::{
    FormLoad, ROUTINE_FORM_KEY, ROUTINE_PAGE_KEY, RoutineFormIntent as I, RoutineFormRequest,
    RoutineTrigger, dispatch, routine_form_bindings_in,
};

use crate::scheduled_form_support::{FormApp, app, fresh, view};
use crate::views_support::{
    COMPACT, REGULAR, TOUCH, WIDE, assert_focus_in_visual_order, assert_labelled, assert_state,
    find, has, matrix, read, run, sizes,
};

// Why: the kit's row editor draws its add and remove buttons under a touch
// target at Compact (a ui-components finding, outside this view); every
// other stop of the form is held to the touch size.
fn assert_form_state(
    rt: &systemprompt_ui_views::components::theme::rune::Runtime<FormApp>,
    size: SizeClass,
) {
    assert_labelled(rt);
    assert_focus_in_visual_order(rt);
    if !size.is_compact() {
        return;
    }
    for e in rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting && !e.inert)
    {
        let key = e.key.clone().unwrap_or_default();
        let kit_rows = key.starts_with("routine-inputs") || key.starts_with("routine-outputs");
        if kit_rows || e.role == "textbox" || e.role == "heading" || e.rect[3] == 0.0 {
            continue;
        }
        assert!(
            e.rect[3] + 0.5 >= TOUCH,
            "{key} ({}) is {} tall",
            e.role,
            e.rect[3]
        );
    }
}

fn loads() -> Vec<FormLoad> {
    vec![
        FormLoad::Loading,
        FormLoad::Ready,
        FormLoad::Offline,
        FormLoad::Refused {
            reason: "Routines are off for your role".to_owned(),
        },
        FormLoad::Failed {
            cause: "The instance did not answer".to_owned(),
        },
    ]
}

#[test]
fn every_state_draws_at_every_size() {
    for (size, window) in sizes() {
        for load in loads() {
            let mut form = fresh();
            form.load = load.clone();
            let rt = run(app(form, size), view, window, false);
            assert_form_state(&rt, size);
            assert_eq!(find(&rt, ROUTINE_FORM_KEY).role, "form");
            match load {
                FormLoad::Loading => assert!(has(&rt, "routine-loading")),
                FormLoad::Offline => assert!(has(&rt, "routine-offline")),
                FormLoad::Refused { .. } => assert!(!has(&rt, "routine-name")),
                FormLoad::Failed { .. } => assert!(has(&rt, "routine-failed")),
                FormLoad::Ready => assert!(has(&rt, "routine-name")),
            }
        }
    }
}

#[test]
fn each_trigger_draws_its_fields_in_both_schemes() {
    for (_, dark) in matrix() {
        for trigger in RoutineTrigger::ALL {
            let mut form = fresh();
            form.update(I::SetTrigger(trigger));
            let mut host = app(form, SizeClass::Regular);
            host.dark = dark;
            let rt = run(host, view, REGULAR, dark);
            assert_state(&rt, SizeClass::Regular);
            assert_eq!(has(&rt, "routine-time"), trigger.at_a_time());
            assert_eq!(has(&rt, "routine-cron"), trigger == RoutineTrigger::Cron);
            assert_eq!(
                has(&rt, "routine-once-segments"),
                trigger == RoutineTrigger::Once
            );
            assert_eq!(has(&rt, "routine-next-list"), trigger.repeats());
        }
    }
}

#[test]
fn a_cron_is_checked_as_it_is_typed_and_previewed() {
    let mut form = fresh();
    form.update(I::SetTrigger(RoutineTrigger::Cron));
    form.cron = TextEdit::new("0 9 * * 1-5");
    let rt = run(app(form.clone(), SizeClass::Wide), view, WIDE, false);
    for i in 0..5 {
        assert!(has(&rt, &format!("routine-next-{i}")));
    }
    assert!(has(&rt, "routine-late"));
    form.cron = TextEdit::new("0 9 * * 9");
    let rt = run(app(form, SizeClass::Wide), view, WIDE, false);
    assert_eq!(find(&rt, "routine-schedule-problem").role, "alert");
    assert!(has(&rt, "routine-next-none"));
}

#[test]
fn a_save_with_problems_marks_the_fields_and_a_changed_form_asks_to_discard() {
    let mut host = app(fresh(), SizeClass::Compact);
    dispatch(&mut host, I::Save);
    assert_eq!(host.requests.len(), 0);
    let mut rt = run(host, view, COMPACT, false);
    assert!(has(&rt, "routine-attention-problem"));
    assert!(has(&rt, "routine-prompt-problem"));
    rt.update(|s, _| {
        s.form.name = TextEdit::new("Changed");
        dispatch(s, I::Cancel);
    });
    rt.frame(0.0);
    assert!(has(&rt, "routine-discard-dialog"));
    rt.update(|s, _| dispatch(s, I::ConfirmDiscard));
    let asked = read(&mut rt, |s| s.requests.clone());
    assert_eq!(asked, vec![RoutineFormRequest::Close]);
}

#[test]
fn every_intent_is_bound_in_every_language() {
    let names = |bindings: Vec<_>| bindings.len();
    let en = names(routine_form_bindings_in(Locale::En));
    for locale in [Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(names(routine_form_bindings_in(locale)), en);
    }
    let mut host: FormApp = app(fresh(), SizeClass::Regular);
    for binding in routine_form_bindings_in(Locale::En) {
        if let Some(intent) = binding.intent(None) {
            dispatch(&mut host, intent);
        }
    }
    assert!(
        host.requests
            .contains(&RoutineFormRequest::ManageCredentials)
    );
}

#[test]
fn the_form_speaks_the_persons_language() {
    let mut form = fresh();
    form.locale = Locale::Fr;
    let rt = run(app(form, SizeClass::Regular), view, REGULAR, false);
    assert_eq!(
        find(&rt, ROUTINE_FORM_KEY).label.as_deref(),
        Some("Nouvelle routine")
    );
}

// Why: the form is its own page: the title at the page step behind the
// gutter, "Where it runs" said once, its section actions at their own
// width, the switch as a row, and Save in view at a laptop's window.
#[test]
fn the_form_is_a_page_with_its_footer_in_view() {
    let laptop = (1000.0, 700.0);
    let rt = run(app(fresh(), SizeClass::Regular), view, laptop, false);
    assert_eq!(
        find(&rt, &format!("{ROUTINE_PAGE_KEY}-title")).role,
        "heading"
    );
    assert!(has(&rt, &format!("{ROUTINE_PAGE_KEY}-description")));
    assert!(!has(&rt, "routine-where-title"));
    assert!(has(&rt, "routine-active-row"));
    let form = find(&rt, ROUTINE_FORM_KEY).rect;
    assert!(form[0] > 0.0, "the form starts behind a gutter");
    for key in [
        "routine-manage-credentials",
        "routine-inputs-add",
        "routine-outputs-add",
    ] {
        let button = find(&rt, key).rect;
        assert!(
            button[2] * 2.0 < form[2],
            "{key} spans {} of {}",
            button[2],
            form[2]
        );
    }
    let save = find(&rt, "routine-save").rect;
    assert!(
        save[1] + save[3] <= laptop.1 + 0.5,
        "Save ends at {}",
        save[1] + save[3]
    );
}

// Why: the fields scroll above the footer, never under it: the footer sits
// outside the scroll, the scroll ends at the footer's top edge, and the
// step under the last field is the content's own, so it scrolls clear.
#[test]
fn the_fields_scroll_end_at_the_footers_top_edge() {
    let laptop = (1000.0, 700.0);
    let rt = run(app(fresh(), SizeClass::Regular), view, laptop, false);
    let scroll = find(&rt, "routine-form-scroll");
    let bar = find(&rt, "routine-footer-bar");
    assert!(scroll.scroll_axes[1], "the fields scroll");
    assert!(
        !bar.path.contains("routine-form-scroll"),
        "the footer is outside the scroll: {}",
        bar.path
    );
    assert!(
        scroll.rect[1] + scroll.rect[3] <= bar.rect[1] + 0.5,
        "the scroll runs under the footer"
    );
    let content = find(&rt, "routine-form-scroll-content");
    assert!(content.path.contains("routine-form-scroll"));
}
