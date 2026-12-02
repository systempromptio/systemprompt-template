// Where focus lands after the moves the keyboard tour measured: the
// waiting line on a held call takes focus and asks for its request; the
// new-session chord and the first send leave it in the composer; Escape on the
// floating working pane hands it back to its toggle; the pane's chord works
// from inside the composer; a streaming reply opens at its end at Wide in every
// brand; and the phone's small controls and the composer's field are touch
// targets.

use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, Runtime, TextEdit};
use systemprompt_ui_views::composer::INPUT_KEY;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::WorkIntent;
use systemprompt_ui_views::transcript::{Load, RowRef, TRANSCRIPT_KEY, TranscriptIntent};

use crate::conv::{
    BRAND, DESKTOP, PHONE, Run, SessionHost, TOUCH, WIDE, find, fixture, long, run_at,
};

fn settle(rt: &mut Runtime<SessionHost>) {
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
}

fn focused(rt: &Runtime<SessionHost>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|e| e.focused && !e.exiting)
        .map(|e| e.path)
}

fn in_composer(rt: &Runtime<SessionHost>) -> bool {
    focused(rt).is_some_and(|p| p.contains(INPUT_KEY))
}

fn chord(rt: &mut Runtime<SessionHost>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods {
            cmd: true,
            ctrl: !cfg!(target_os = "macos"),
            ..Mods::default()
        },
    });
    rt.frame(1.0 / 60.0);
}

// The waiting line on a held call is a target the keyboard reaches: focus
// lands on it, and Enter asks the host for the request, by its call.
#[test]
fn the_waiting_line_takes_focus_and_enter_asks_for_the_request() {
    let (_, state) = fixture::approval();
    let mut host = SessionHost::sized(BRAND, false, DESKTOP);
    host.transcript = state;
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    rt.update(|_, tx| tx.focus("held-marker-call_4", true));
    rt.frame(0.0);
    assert!(
        focused(&rt).is_some_and(|p| p.ends_with("held-marker-call_4")),
        "focus at {:?}",
        focused(&rt)
    );
    rt.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
    rt.update(|h, _| {
        assert_eq!(
            h.t_intents,
            [TranscriptIntent::FocusHeld(RowRef("call_4".to_owned()))]
        );
    });
}

#[test]
fn the_new_session_chord_lands_in_the_composer() {
    let mut rt = run_at(SessionHost::new(BRAND, false), DESKTOP);
    settle(&mut rt);
    rt.update(|_, tx| tx.focus("toggle-sidebar", true));
    rt.frame(0.0);
    chord(&mut rt, Key::Text("n".to_owned()));
    settle(&mut rt);
    rt.update(|h, _| assert!(h.empty, "the chord opened a new session"));
    assert!(in_composer(&rt), "focus at {:?}", focused(&rt));
}

#[test]
fn the_first_send_keeps_focus_in_the_composer() {
    let mut host = SessionHost::new(BRAND, false);
    host.empty = true;
    host.composer.draft = TextEdit::new("Explain this project");
    let mut rt = run_at(host, DESKTOP);
    settle(&mut rt);
    Run::tap(&mut rt, INPUT_KEY);
    rt.frame(1.0 / 60.0);
    rt.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    settle(&mut rt);
    rt.update(|h, _| assert!(!h.empty, "the send docked the composer"));
    assert!(in_composer(&rt), "focus at {:?}", focused(&rt));
}

// A window too narrow to dock the pane beside the conversation floats it
// over the conversation; Escape hides it and focus returns to its toggle.
#[test]
fn escape_on_the_floating_pane_returns_focus_to_its_toggle() {
    let narrow = (700.0, DESKTOP.1);
    let mut rt = run_at(SessionHost::sized(BRAND, false, narrow), narrow);
    settle(&mut rt);
    Run::tap(&mut rt, "toggle-pane");
    settle(&mut rt);
    rt.update(|h, _| assert!(h.pane));
    assert_eq!(find(&rt, "column-pane").role, "dialog", "the pane floats");
    rt.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    settle(&mut rt);
    rt.update(|h, _| assert!(!h.pane, "Escape hid the pane"));
    assert!(
        focused(&rt).is_some_and(|p| p.ends_with("toggle-pane")),
        "focus at {:?}",
        focused(&rt)
    );
}

#[test]
fn the_pane_chord_works_from_the_composer() {
    let mut rt = run_at(SessionHost::new(BRAND, false), DESKTOP);
    settle(&mut rt);
    Run::tap(&mut rt, INPUT_KEY);
    rt.frame(1.0 / 60.0);
    chord(&mut rt, Key::Text("i".to_owned()));
    settle(&mut rt);
    rt.update(|h, _| {
        assert!(
            h.f_intents
                .contains(&FrameIntent::Work(WorkIntent::TogglePane)),
            "intents {:?}",
            h.f_intents
        );
    });
}

#[test]
fn a_streaming_reply_opens_at_its_end_at_wide_in_every_brand() {
    for brand in Embedded::ALL {
        let mut convo = long(40);
        let (live, _) = fixture::streaming();
        convo.messages.extend(live.messages);
        let mut host = SessionHost::sized(brand, false, WIDE);
        host.transcript = convo.state();
        let mut rt = run_at(host, WIDE);
        settle(&mut rt);
        assert_eq!(
            rt.scroll_at_bottom(TRANSCRIPT_KEY),
            Some(true),
            "{brand:?} opened away from the end"
        );
    }
}

fn assert_touch(rt: &Runtime<SessionHost>, key: &str) {
    let e = find(rt, key);
    assert!(
        e.rect[2] >= TOUCH - 0.5 && e.rect[3] >= TOUCH - 0.5,
        "{key} is {}x{}",
        e.rect[2],
        e.rect[3]
    );
}

#[test]
fn the_phone_controls_and_the_field_are_touch_targets() {
    let mut host = SessionHost::sized(BRAND, false, PHONE);
    let mut convo = fixture::convo();
    convo.earlier = 12;
    host.transcript = convo.state();
    let mut rt = run_at(host, PHONE);
    settle(&mut rt);
    // The field focuses on a press anywhere in its box, so the box is the
    // target; Rune draws the caret's line inside it at the text's height.
    let input = find(&rt, INPUT_KEY);
    assert!(
        input.rect[3] >= TOUCH - 0.5,
        "the field is {} tall",
        input.rect[3]
    );
    assert_touch(&rt, "load-earlier");
    let mut host = SessionHost::sized(BRAND, false, PHONE);
    host.transcript = fixture::ready();
    host.transcript.rows = systemprompt_ui_views::transcript::TranscriptRows::default();
    host.transcript.load = Load::Failed {
        cause: "The instance did not answer".to_owned(),
    };
    let mut rt = run_at(host, PHONE);
    settle(&mut rt);
    assert_touch(&rt, "retry-load");
}

#[test]
fn the_compact_bar_fits_the_phone_with_the_drawer_open() {
    let mut host = SessionHost::sized(BRAND, false, PHONE);
    host.drawer.open();
    let mut rt = run_at(host, PHONE);
    settle(&mut rt);
    let bar = find(&rt, "titlebar");
    assert!(
        bar.rect[0] >= -0.5 && bar.rect[0] + bar.rect[2] <= PHONE.0 + 0.5,
        "the bar spans {} to {}",
        bar.rect[0],
        bar.rect[0] + bar.rect[2]
    );
}

#[test]
fn the_usage_count_is_never_cut() {
    for size in [DESKTOP, WIDE] {
        let mut rt = run_at(SessionHost::sized(BRAND, false, size), size);
        settle(&mut rt);
        let counts: Vec<_> = rt
            .elements()
            .into_iter()
            .filter(|e| e.path.ends_with("usage-count") && !e.exiting)
            .collect();
        assert!(!counts.is_empty(), "no usage line at {size:?}");
        for e in counts {
            let view = rt
                .elements()
                .into_iter()
                .find(|a| {
                    a.clips && a.path.ends_with(TRANSCRIPT_KEY) && e.path.starts_with(&a.path)
                })
                .expect("the transcript viewport");
            assert!(
                e.rect[0] >= view.rect[0] - 0.5
                    && e.rect[0] + e.rect[2] <= view.rect[0] + view.rect[2] + 0.5,
                "{} spans {} to {} in a view from {} to {}",
                e.path,
                e.rect[0],
                e.rect[0] + e.rect[2],
                view.rect[0],
                view.rect[0] + view.rect[2]
            );
        }
    }
}
