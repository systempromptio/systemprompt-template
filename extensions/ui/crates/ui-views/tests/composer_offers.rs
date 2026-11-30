// The composer's optional controls can each be left out by the host:
// Attach, edit-last on Up, and the home page's suggestions. A left-out
// control is not drawn, is not a tab stop and its key does nothing.

use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods};
use systemprompt_ui_views::composer::{ComposerIntent, ComposerOffers, INPUT_KEY};

use crate::conv::{BRAND, DESKTOP, SessionHost, has, run_at};

#[test]
fn everything_is_drawn_by_default() {
    let mut host = SessionHost::new(BRAND, false);
    host.empty = true;
    let rt = run_at(host, DESKTOP);
    assert!(has(&rt, "attach") && has(&rt, "suggestions"));
}

#[test]
fn attach_can_be_left_out() {
    let mut host = SessionHost::new(BRAND, false);
    host.offers.attach = false;
    let rt = run_at(host, DESKTOP);
    assert!(!has(&rt, "attach"));
    assert!(has(&rt, "model-chip") && has(&rt, "send"), "the rest stays");
    let offers = ComposerOffers {
        attach: false,
        ..ComposerOffers::ALL
    };
    assert!(!offers.admits(&ComposerIntent::Attach));
}

#[test]
fn suggestions_are_left_out_by_passing_none() {
    let mut host = SessionHost::new(BRAND, false);
    host.empty = true;
    host.suggestions.clear();
    let rt = run_at(host, DESKTOP);
    assert!(!has(&rt, "suggestions"));
    assert!(has(&rt, "composer-surface"));
}

fn up() -> KeyEvent {
    KeyEvent {
        key: Key::Up,
        mods: Mods::default(),
    }
}

#[test]
fn edit_last_can_be_left_out() {
    for on in [true, false] {
        let mut host = SessionHost::new(BRAND, false);
        host.offers.edit_last = on;
        let mut rt = run_at(host, DESKTOP);
        rt.update(|_, tx| tx.focus(INPUT_KEY.to_owned(), true));
        rt.frame(0.0);
        rt.key(up());
        rt.frame(0.0);
        rt.update(|host, _| {
            assert_eq!(
                host.c_intents.contains(&ComposerIntent::EditLast),
                on,
                "{:?}",
                host.c_intents
            );
        });
    }
}

#[test]
fn the_model_chip_is_expanded_while_its_picker_is_open() {
    for open in [false, true] {
        let mut host = SessionHost::new(BRAND, false);
        host.composer.picking_model = open;
        let rt = run_at(host, DESKTOP);
        assert_eq!(crate::conv::find(&rt, "model-chip").expanded, Some(open));
    }
}
