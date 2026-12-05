// The pickers by keyboard alone, counted against the U6 budgets: switching
// model in at most three actions, finding a session by the palette and
// typing; focus held inside an open picker and given back to its opener.

use std::mem::discriminant;

use systemprompt_models::session::{IdClock, SessionId};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_screens::sidebar::{DayBucket, SessionEntry, SidebarModel, SidebarRow};
use systemprompt_ui_views::components::theme::rune::{Key, Runtime};
use systemprompt_ui_views::composer::ComposerIntent;
use systemprompt_ui_views::pickers::{
    PickerIntent, PickerKind, PickerList, picker_bindings_in, session_items,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::dp::{
    BRAND, DESKTOP, DpHost, MODEL_CHIP, PHONE, focus_path, focused, press, run_at, settle,
};

pub(crate) fn type_text(rt: &mut Runtime<DpHost>, words: &str) {
    press(rt, Key::Text(words.to_owned()));
}

// One action: the host's keymap turns the composer's model binding into
// opening the model picker.
fn open_model(rt: &mut Runtime<DpHost>) {
    rt.update(|h, _| {
        h.c_intents.push(ComposerIntent::PickModel);
        h.picker.open(PickerKind::Model, MODEL_CHIP);
    });
    settle(rt);
}

#[test]
fn switching_model_takes_at_most_three_actions() {
    for size in [PHONE, DESKTOP] {
        let mut rt = run_at(DpHost::new(BRAND, false, size), size);
        settle(&mut rt);
        let mut actions = 1;
        open_model(&mut rt);
        assert!(
            focus_path(&rt).contains("picker-search"),
            "the search field has focus"
        );
        type_text(&mut rt, "haiku");
        press(&mut rt, Key::Enter);
        actions += 2;
        assert!(actions <= 3);
        rt.update(|h, _| {
            assert!(!h.picker.is_open());
            assert!(matches!(h.p_intents.last(), Some(PickerIntent::Choose(_))));
            assert_eq!(
                h.composer.model.as_deref(),
                Some("claude-haiku"),
                "the model changed"
            );
        });
        settle(&mut rt);
        assert_eq!(
            focused(&rt).as_deref(),
            Some(MODEL_CHIP),
            "focus back on the opener"
        );
    }
}

fn sessions() -> (SidebarModel, Vec<SessionId>) {
    let clock = IdClock::new();
    let ids: Vec<SessionId> = (0..4).map(|_| SessionId::mint(&clock)).collect();
    let titles = [
        "Fix the login flow",
        "Write the release notes",
        "Review the open pull request",
        "Rename the crate",
    ];
    let mut rows = vec![SidebarRow::Header(DayBucket::Today)];
    for (i, id) in ids.iter().enumerate() {
        if i == 2 {
            rows.push(SidebarRow::Header(DayBucket::Yesterday));
        }
        rows.push(SidebarRow::Session(SessionEntry {
            id: id.clone(),
            title: Some(titles[i].to_owned()),
            depth: 0,
            has_children: false,
            expanded: false,
            selected: i == 0,
            busy: i == 1,
            last_activity: None,
            notice: None,
            mode: None,
        }));
    }
    (SidebarModel::Rows(rows), ids)
}

#[test]
fn a_session_is_found_by_the_palette_and_typing() {
    let (model, ids) = sessions();
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.list = PickerList::Ready(session_items(&model));
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    rt.update(|h, _| h.picker.open(PickerKind::Session, MODEL_CHIP));
    settle(&mut rt);
    type_text(&mut rt, "release");
    press(&mut rt, Key::Enter);
    let want = ids[1].as_str().to_owned();
    rt.update(move |h, _| assert_eq!(h.p_intents, [PickerIntent::Choose(RowRef(want))]));
}

#[test]
fn focus_stays_inside_an_open_picker() {
    let mut rt = run_at(DpHost::new(BRAND, false, DESKTOP), DESKTOP);
    settle(&mut rt);
    open_model(&mut rt);
    for _ in 0..6 {
        press(&mut rt, Key::Tab);
        let path = focus_path(&rt);
        assert!(
            path.contains("picker-panel"),
            "focus left the picker for {path}"
        );
    }
}

#[test]
fn escape_closes_and_gives_focus_back() {
    let mut rt = run_at(DpHost::new(BRAND, true, DESKTOP), DESKTOP);
    settle(&mut rt);
    open_model(&mut rt);
    press(&mut rt, Key::Escape);
    settle(&mut rt);
    rt.update(|h, _| {
        assert!(!h.picker.is_open());
        assert_eq!(h.p_intents, [PickerIntent::Close]);
    });
    assert_eq!(focused(&rt).as_deref(), Some(MODEL_CHIP));
}

#[test]
fn every_intent_has_a_key_or_a_palette_entry() {
    let row = || RowRef("item".to_owned());
    let all = [
        PickerIntent::Open(PickerKind::Model),
        PickerIntent::Choose(row()),
        PickerIntent::Close,
        PickerIntent::Retry,
    ];
    let bound: Vec<_> = picker_bindings_in(Locale::En)
        .iter()
        .filter_map(|b| b.intent(Some(row())))
        .map(|i| discriminant(&i))
        .collect();
    for intent in &all {
        assert!(
            bound.contains(&discriminant(intent)),
            "{intent:?} is unbound"
        );
    }
    let kinds: Vec<PickerKind> = picker_bindings_in(Locale::En)
        .iter()
        .filter_map(|b| match b.intent(None) {
            Some(PickerIntent::Open(kind)) => Some(kind),
            _ => None,
        })
        .collect();
    for kind in [
        PickerKind::Model,
        PickerKind::Mode,
        PickerKind::Agent,
        PickerKind::Project,
        PickerKind::Session,
        PickerKind::File,
        PickerKind::Command,
    ] {
        assert!(kinds.contains(&kind), "{kind:?} cannot be opened");
    }
}

fn click(rt: &mut Runtime<DpHost>, key: &str) {
    let e = crate::dp::find(rt, key);
    let (x, y) = (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

// A model chosen with the pointer hands focus back to the chip without a
// ring: nothing in the composer shows a focus ring at rest (N2, NF-29).
#[test]
fn a_pointer_choice_leaves_no_ring_at_rest() {
    let mut rt = run_at(DpHost::new(BRAND, false, DESKTOP), DESKTOP);
    settle(&mut rt);
    click(&mut rt, MODEL_CHIP);
    rt.update(|h, _| h.picker.open(PickerKind::Model, MODEL_CHIP));
    settle(&mut rt);
    click(&mut rt, "picker-option-claude-haiku");
    settle(&mut rt);
    rt.update(|h, _| assert!(!h.picker.is_open(), "the choice closed the picker"));
    let ringed: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| e.focus_visible && !e.exiting)
        .map(|e| e.path)
        .collect();
    assert!(ringed.is_empty(), "a ring at rest on {ringed:?}");
}
