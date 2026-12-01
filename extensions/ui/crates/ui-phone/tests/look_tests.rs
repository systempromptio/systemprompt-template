// The look: no text under its contrast floor on its surface on any screen
// in either scheme, phone rows at least the touch target with their
// avatar, the composer's send idle with no draft, my bubble trailing, a
// run of tools folded into one row, and the haptics a press plays.

use systemprompt_ui_phone::components::contrast::{NON_TEXT, TEXT, ratio};
use systemprompt_ui_phone::components::theme::current;
use systemprompt_ui_phone::components::theme::rune::{Color, ElementInfo, Haptic, TextEdit};
use systemprompt_ui_phone::{HapticKind, Intent, Screen};

use crate::scenes;
use crate::support::{COMPACT, TOUCH, find, has, run, settle, signed_in, tap, words};

// Text this many points and up is large text, whose floor is the
// non-text ratio (WCAG 1.4.3).
const LARGE: f32 = 18.0;

fn opaque(c: Color) -> Color {
    Color { a: 1.0, ..c }
}

fn ground(all: &[ElementInfo], at: usize, page: Color) -> Color {
    let mut fills = Vec::new();
    let mut next = Some(at);
    while let Some(i) = next {
        fills.push(all[i].fill);
        next = all[i].parent;
    }
    fills
        .into_iter()
        .rev()
        .filter(|fill| fill.a > 0.0)
        .fold(page, |under, fill| under.mix(opaque(fill), fill.a))
}

fn floor(e: &ElementInfo) -> f32 {
    let size = e.text_style.as_ref().map_or(0.0, |style| style.size);
    if size >= LARGE { NON_TEXT } else { TEXT }
}

fn faint(
    rt: &systemprompt_ui_phone::components::theme::rune::Runtime<systemprompt_ui_phone::PhoneState>,
    dark: bool,
) -> Vec<String> {
    let page = current().tokens(dark).phone.canvas;
    let all = rt.elements();
    let mut out = Vec::new();
    for (i, e) in all.iter().enumerate() {
        let Some(ink) = e.text_color else { continue };
        let shown = e.text.as_deref().is_some_and(|t| !t.trim().is_empty());
        let drawn = e.rect[2] > 0.0 && e.rect[3] > 0.0 && e.visible[2] > 0.0 && e.visible[3] > 0.0;
        if !shown || !drawn || e.exiting || e.opacity < 0.99 || e.layer_opacity < 0.99 {
            continue;
        }
        let under = ground(&all, i, page);
        let ink = if ink.a < 1.0 {
            under.mix(opaque(ink), ink.a)
        } else {
            ink
        };
        let got = ratio(ink, under);
        if got + 0.01 < floor(e) {
            out.push(format!(
                "{:?} {:?} {got:.2} under {:.1}",
                e.key,
                e.text.as_deref().unwrap_or_default(),
                floor(e)
            ));
        }
    }
    out
}

#[test]
fn no_screen_has_text_under_its_contrast_floor_in_either_scheme() {
    let mut failures = Vec::new();
    for dark in [false, true] {
        for (name, scene) in scenes::ALL {
            let mut rt = run(scene(), COMPACT, dark);
            settle(&mut rt);
            for line in faint(&rt, dark) {
                failures.push(format!("{name} dark={dark}: {line}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_avatar_row_is_at_least_the_touch_target() {
    for (name, scene) in scenes::ALL {
        let rt = run(scene(), COMPACT, true);
        let all = rt.elements();
        for e in all
            .iter()
            .filter(|e| e.key.as_deref() == Some("avatar") && !e.exiting)
        {
            let Some(parent) = e.parent else { continue };
            let row = &all[parent];
            assert!(
                row.rect[3] + 0.5 >= TOUCH,
                "{name}: {:?} is {} tall",
                row.key,
                row.rect[3]
            );
        }
    }
}

#[test]
fn the_send_control_is_idle_and_disabled_with_an_empty_draft() {
    let (mut state, platform) = signed_in(COMPACT);
    state.chat.agents = vec!["builder".to_owned()];
    let mut rt = run(state, COMPACT, true);
    let tokens = current().tokens(true);
    assert!(
        !find(&rt, "send").focusable,
        "an empty draft cannot be sent"
    );
    assert_eq!(find(&rt, "send-circle").fill, tokens.phone.send_idle);
    tap(&mut rt, "send");
    assert!(rt.state.sent.is_empty());
    assert!(platform.haptics().is_empty());
    rt.update(|s, _| s.composer = TextEdit::new("Fix the build"));
    rt.frame(1.0 / 60.0);
    assert!(find(&rt, "send").focusable);
    assert_eq!(find(&rt, "send-circle").fill, tokens.phone.send_fill);
    tap(&mut rt, "send");
    assert!(
        rt.state
            .sent
            .contains(&Intent::ChatSend("Fix the build".to_owned()))
    );
    assert_eq!(platform.haptics(), vec![HapticKind::Commit]);
}

#[test]
fn my_bubble_is_trailing_and_narrower_than_the_screen() {
    let rt = run(scenes::conversation(), COMPACT, true);
    let line = find(&rt, "line-0").rect;
    let bubble = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("bubble") && !e.exiting)
        .expect("a bubble")
        .rect;
    let line_end = line[0] + line[2];
    let bubble_end = bubble[0] + bubble[2];
    assert!(
        (line_end - bubble_end).abs() < 0.5,
        "the bubble ends at the line's end"
    );
    assert!(
        bubble[0] > line[0] + 1.0,
        "the bubble starts after the line's start"
    );
    assert!(bubble[2] <= COMPACT.0 * 0.8 + 0.5, "{bubble:?}");
}

#[test]
fn a_run_of_tools_is_one_row_that_unfolds() {
    let mut rt = run(scenes::conversation(), COMPACT, true);
    assert!(words(&rt).contains("Used 2 tools"));
    assert!(!has(&rt, "tool-0"));
    tap(&mut rt, "tools-1");
    settle(&mut rt);
    assert_eq!(find(&rt, "tools-1").expanded, Some(true));
    assert!(has(&rt, "tool-0") && has(&rt, "tool-1"));
}

#[test]
fn a_streaming_reply_shows_the_one_pulse() {
    let rt = run(scenes::conversation(), COMPACT, true);
    let pulses = rt
        .elements()
        .into_iter()
        .filter(|e| e.key.as_deref() == Some("pulse") && !e.exiting)
        .count();
    assert_eq!(pulses, 1);
    assert!(has(&rt, "stop") && !has(&rt, "send"));
}

#[test]
fn choosing_a_destination_plays_a_selection_tick() {
    let mut rt = run(scenes::drawer(), COMPACT, true);
    settle(&mut rt);
    rt.take_haptics();
    tap(&mut rt, "nav-runs");
    assert_eq!(rt.state.routes.top(), &Screen::Runs);
    assert!(rt.take_haptics().contains(&Haptic::Selection));
}

#[test]
fn home_lists_what_needs_you_and_the_recent_sessions() {
    let rt = run(scenes::home(), COMPACT, true);
    assert!(has(&rt, "suggest-nav-approvals") && has(&rt, "suggest-nav-inbox"));
    assert!(!has(&rt, "suggest-nav-runs"), "nothing waits in runs");
    assert!(has(&rt, "recent-c1"));
    let greeting = find(&rt, "greeting").rect;
    let card = find(&rt, "needs-you").rect;
    assert!(greeting[1] < card[1], "the greeting heads the page");
}

#[test]
fn an_empty_list_is_one_muted_line() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Inbox);
    state.inbox.phase = systemprompt_ui_phone::model::ListPhase::Empty;
    let rt = run(state, COMPACT, true);
    let empty = find(&rt, "empty");
    assert_eq!(
        empty.text_color,
        Some(current().tokens(true).phone.text_tertiary)
    );
}

#[test]
fn an_untitled_session_reads_as_new_with_its_agent_beside_it() {
    let rt = run(scenes::home(), COMPACT, true);
    let label = find(&rt, "recent-c3").label.unwrap_or_default();
    assert!(
        label.starts_with("New session, Chat with builder"),
        "{label}"
    );
    assert!(words(&rt).contains("Chat with builder"));
}

#[test]
fn a_divider_is_one_device_pixel() {
    let rt = run(scenes::inbox(), COMPACT, true);
    let rule = find(&rt, "rule-1").rect;
    assert!(
        (rule[3] - 0.5).abs() < 0.01,
        "at scale 2 a hairline is 0.5 pt: {rule:?}"
    );
}
