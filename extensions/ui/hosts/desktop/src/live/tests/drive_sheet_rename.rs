//! A sheet renamed from the palette: the command opens the tab's field and
//! takes focus to it, the typed name lands, Return gives the tab back under
//! its own key with the new name, and the name leaves for the document with
//! that Return. The sheet's tabs are drawn inside the window.

use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::frame::FrameIntent;

use super::super::{Effect, LiveApp, intents, view};
use super::drive_desks::{SHEET_MIME, Server, opened, pump};

fn press(rt: &mut Runtime<LiveApp>, key: Key) {
    capture::press(
        rt,
        KeyEvent {
            key,
            mods: Mods::default(),
        },
    );
}

fn typed(rt: &mut Runtime<LiveApp>, words: &str) {
    for c in words.chars() {
        press(rt, Key::Text(c.to_string()));
    }
}

// Why: the runner's answer to a focus effect, as the window gives it.
fn focus_asked(rt: &mut Runtime<LiveApp>) -> Vec<String> {
    let mut asked = Vec::new();
    rt.update(|app, tx| {
        for effect in app.take_effects() {
            if let Effect::FocusReason(key) = effect {
                asked.push(key.clone());
                tx.focus_when_shown(key, true);
            }
        }
    });
    capture::settle(rt);
    asked
}

#[test]
fn a_sheet_renamed_from_the_palette_gives_its_tab_back_with_the_new_name() {
    let mut server = Server::sheet();
    let app = opened("xlsx", SHEET_MIME, &mut server);
    let mut rt = capture::start(app, view::view, BRAND_SCHEME[0], (1200.0, 800.0));
    rt.update(|app, _| intents::frame(app, FrameIntent::OpenPalette));
    capture::settle(&mut rt);
    typed(&mut rt, "Rename the sheet");
    press(&mut rt, Key::Enter);
    let renaming = rt
        .state
        .drive
        .ui
        .desks
        .sheet
        .as_ref()
        .and_then(|d| d.state().renaming_tab());
    assert_eq!(renaming, Some(0), "the command opens the first tab's field");
    let asked = focus_asked(&mut rt);
    assert_eq!(asked, ["sheet-rename-0-input"]);
    let held = rt
        .elements()
        .into_iter()
        .find(|e| e.focused && !e.exiting)
        .map(|e| e.path);
    assert!(
        held.as_deref()
            .is_some_and(|p| p.contains("/sheet-rename-0-input/")),
        "focus is in the field: {held:?}"
    );
    for _ in 0..32 {
        press(&mut rt, Key::Backspace);
    }
    typed(&mut rt, "Plan");
    press(&mut rt, Key::Enter);
    let elements = rt.elements();
    let tab = elements
        .iter()
        .find(|e| e.key.as_deref() == Some("sheet-tab-0") && !e.exiting);
    assert_eq!(tab.and_then(|e| e.label.as_deref()), Some("Plan"));
    assert!(
        !elements
            .iter()
            .any(|e| e.key.as_deref() == Some("sheet-rename-0") && !e.exiting),
        "the field is gone"
    );
    // Why: the name is an edit the tab queued; it leaves with the Return
    // that ended the rename, not with whatever the person does next.
    let mut pushed = 0;
    rt.update(|app, _| pushed = pump(app, &mut server, &mut []));
    assert!(pushed >= 1, "the rename is pushed");
    let held = format!("{:?}", server.doc.read_sheets()[0].name);
    assert!(held.contains("Plan"), "the document holds the name: {held}");
}

const WINDOW: (f32, f32) = (1200.0, 800.0);

#[test]
fn the_sheet_tabs_are_drawn_inside_the_window() {
    let mut server = Server::sheet();
    let app = opened("xlsx", SHEET_MIME, &mut server);
    let mut rt = capture::start(app, view::view, BRAND_SCHEME[0], WINDOW);
    capture::settle(&mut rt);
    let strip = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("sheet-tab-strip") && !e.exiting)
        .map(|e| e.rect);
    let Some(strip) = strip else {
        panic!("the tab strip is drawn");
    };
    assert!(
        strip[1] > 0.0 && strip[1] + 24.0 <= WINDOW.1,
        "the tab strip sits inside the window: {strip:?}"
    );
}
