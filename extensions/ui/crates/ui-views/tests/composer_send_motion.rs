// The send motion: Enter with text launches Send, Enter with nothing
// shakes the composer and sends nothing, Shift Enter and a key the input
// method is composing do neither, a repeat restarts the stamp, the stamp
// clears when its motion ends, and under reduced motion the frame is at
// rest with a tint in place of the movement.

use systemprompt_ui_views::components::theme::rune::{Ime, Key, KeyEvent, Mods, Runtime, TextEdit};
use systemprompt_ui_views::composer::{ComposerIntent, SendMotionKind, motion_frame};

use crate::conv::{BRAND, DESKTOP, Run, SessionHost, run_at};

fn press(rt: &mut Runtime<SessionHost>, key: Key, shift: bool) {
    rt.key(KeyEvent {
        key,
        mods: Mods {
            shift,
            ..Mods::default()
        },
    });
    rt.frame(1.0 / 60.0);
}

fn focused(host: SessionHost) -> Runtime<SessionHost> {
    let mut rt = run_at(host, DESKTOP);
    Run::tap(&mut rt, "composer-input");
    rt.frame(1.0 / 60.0);
    rt
}

fn focus_path(rt: &Runtime<SessionHost>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|e| e.focused)
        .map(|e| e.path)
}

fn written(words: &str) -> SessionHost {
    let mut host = SessionHost::new(BRAND, false);
    host.composer.draft = TextEdit::new(words);
    host
}

#[test]
fn enter_with_text_launches_send() {
    let mut rt = focused(written("Add a test"));
    press(&mut rt, Key::Enter, false);
    rt.update(|h, _| {
        assert_eq!(h.c_intents, [ComposerIntent::Send]);
        let m = h.composer.motion.expect("a stamp");
        assert_eq!(m.kind, SendMotionKind::Launch);
    });
}

#[test]
fn enter_with_nothing_shakes_and_sends_nothing() {
    let mut rt = focused(SessionHost::new(BRAND, false));
    let held = focus_path(&rt);
    assert!(held.is_some(), "the field holds focus");
    press(&mut rt, Key::Enter, false);
    rt.update(|h, _| {
        assert!(h.c_intents.is_empty(), "nothing sent");
        let m = h.composer.motion.expect("a stamp");
        assert_eq!(m.kind, SendMotionKind::Shake);
    });
    assert_eq!(focus_path(&rt), held, "the shake keeps focus in the field");
}

#[test]
fn shift_enter_gives_neither() {
    let mut rt = focused(written("Add a test"));
    press(&mut rt, Key::Enter, true);
    rt.update(|h, _| {
        assert_eq!(h.c_intents, []);
        assert!(h.composer.motion.is_none());
    });
}

#[test]
fn a_composing_key_gives_neither() {
    let mut rt = focused(written("Add"));
    rt.ime(Ime::Enabled);
    rt.ime(Ime::Preedit("にほ".into(), Some((6, 6)), Vec::new()));
    rt.frame(1.0 / 60.0);
    rt.update(|h, _| assert!(h.composer.draft.is_composing(), "composing"));
    press(&mut rt, Key::Enter, false);
    rt.update(|h, _| {
        assert!(h.c_intents.is_empty(), "the composition takes Enter");
        assert!(h.composer.motion.is_none());
    });
}

#[test]
fn a_repeat_restarts_the_stamp_and_it_clears_when_it_ends() {
    let host = SessionHost::new(BRAND, false);
    let t = host.tokens();
    let mut c = host.composer;
    c.stamp(SendMotionKind::Shake, 1.0);
    assert!(c.tick(t, 1.05, false));
    assert!(motion_frame(t, &c, false).moves(), "mid shake it moves");
    c.stamp(SendMotionKind::Shake, 1.1);
    assert_eq!(c.motion.map(|m| m.at), Some(1.1), "the repeat restarts");
    assert!(!c.tick(t, 10.0, false), "the stamp clears when it ends");
    assert!(c.motion.is_none());
    assert!(!motion_frame(t, &c, false).moves());
}

#[test]
fn a_launch_lifts_and_rings() {
    let host = SessionHost::new(BRAND, false);
    let t = host.tokens();
    let mut c = host.composer;
    c.stamp(SendMotionKind::Launch, 0.0);
    c.tick(t, f64::from(t.motion.emphasis) / 4.0, false);
    let frame = motion_frame(t, &c, false);
    assert!(frame.offset[1] < 0.0, "Send lifts: {frame:?}");
    assert!(
        frame.ring > 0.0 && frame.reach > 1.0,
        "the ring leaves Send"
    );
}

#[test]
fn under_reduced_motion_the_frame_is_at_rest_with_a_tint() {
    let host = SessionHost::new(BRAND, false);
    let t = host.tokens();
    let mut c = host.composer;
    for kind in [SendMotionKind::Launch, SendMotionKind::Shake] {
        c.stamp(kind, 0.0);
        c.tick(t, f64::from(t.motion.normal) / 4.0, true);
        let frame = motion_frame(t, &c, true);
        assert!(!frame.moves(), "{kind:?} moves nothing: {frame:?}");
        assert!(frame.tint > 0.0, "{kind:?} tints instead");
    }
}
