// The look: no text of an active control under its contrast floor on its
// surface on any screen in either scheme, phone rows at least the touch target
// with their avatar, the composer's send idle with no draft, my bubble
// trailing, a run of tools folded into one row, and the haptics a press plays.

use systemprompt_ui_phone::components::button::disabled_ink;
use systemprompt_ui_phone::components::contrast::{NON_TEXT, TEXT, ratio};
use systemprompt_ui_phone::components::theme::current;
use systemprompt_ui_phone::components::theme::rune::{Color, ElementInfo, Haptic, TextEdit};
use systemprompt_ui_phone::{HapticKind, Intent, Screen};

use crate::scenes;
use crate::support::{COMPACT, TOUCH, context, find, has, run, settle, signed_in, tap, words};

// Text this many points and up is large text, whose floor is the
// non-text ratio (WCAG 1.4.3).
const LARGE: f32 = 18.0;

// The transfer curve of sRGB, one channel each way.
fn encoded(linear: f32) -> f32 {
    if linear <= 0.003_130_8 {
        linear * 12.92
    } else {
        linear.powf(1.0 / 2.4).mul_add(1.055, -0.055)
    }
}

fn linear(encoded: f32) -> f32 {
    if encoded <= 0.040_45 {
        encoded / 12.92
    } else {
        ((encoded + 0.055) / 1.055).powf(2.4)
    }
}

// A translucent colour laid over an opaque one as the renderer lays it:
// its targets hold encoded values, so the blend is between those. A
// picture of a status chip (14% of its tone over the dark canvas)
// measures (26, 48, 37), which this predicts and a blend in linear light
// (26, 90, 65) does not.
fn over(under: Color, top: Color) -> Color {
    let blend = |u: f32, t: f32| linear((encoded(t) - encoded(u)).mul_add(top.a, encoded(u)));
    Color {
        r: blend(under.r, top.r),
        g: blend(under.g, top.g),
        b: blend(under.b, top.b),
        a: 1.0,
    }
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
        .fold(page, over)
}

// A disabled control's words have no floor (WCAG 1.4.3 exempts an inactive
// component). The components draw one with the theme's disabled ink, or a
// button's label with that ink lifted to the non-text ratio
// (`disabled_ink`), on its disabled fill, so that pairing is what names it;
// either ink on any other ground is still measured.
fn inactive(all: &[ElementInfo], at: usize, ink: Color, dark: bool) -> bool {
    let tokens = current().tokens(dark);
    let mut next = Some(at);
    let mut on_disabled_fill = false;
    while let Some(i) = next {
        on_disabled_fill |= all[i].fill == tokens.kit.c.surface_disabled;
        next = all[i].parent;
    }
    (ink == tokens.colors.text_disabled || ink == disabled_ink(tokens)) && on_disabled_fill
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
        if inactive(&all, i, ink, dark) {
            continue;
        }
        let under = ground(&all, i, page);
        let ink = if ink.a < 1.0 { over(under, ink) } else { ink };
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

// What a finger presses. A link inside running text is exempt: it is as
// tall as its line.
fn pressed_by_a_finger(e: &ElementInfo) -> bool {
    let shown = !e.exiting && !e.inert && e.rect[2] > 0.0 && e.rect[3] > 0.0;
    shown
        && matches!(
            e.role,
            "button" | "radio" | "tab" | "checkbox" | "switch" | "menuitem"
        )
}

#[test]
fn every_pressable_on_every_screen_is_at_least_the_touch_target() {
    let mut small = Vec::new();
    for (name, scene) in scenes::ALL {
        let mut rt = run(scene(), COMPACT, false);
        settle(&mut rt);
        for e in rt.elements().iter().filter(|e| pressed_by_a_finger(e)) {
            let [_, _, w, h] = e.target;
            if w + 0.5 < TOUCH || h + 0.5 < TOUCH {
                small.push(format!("{name}: {:?} ({}) is {w} by {h}", e.key, e.role));
            }
        }
    }
    assert!(small.is_empty(), "{}", small.join("\n"));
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
fn an_empty_draft_offers_the_mic_and_a_draft_the_send_control() {
    let (mut state, platform) = signed_in(COMPACT);
    crate::support::with_agents(&mut state, &["builder"]);
    let mut rt = run(state, COMPACT, true);
    let tokens = current().tokens(true);
    assert!(!has(&rt, "send"), "an empty draft has nothing to send");
    assert!(find(&rt, "dictate").focusable);
    assert_eq!(rt.state.sent.len(), 0);
    assert_eq!(platform.haptics().len(), 0);
    rt.update(|s, _| s.conversation.draft = TextEdit::new("Fix the build"));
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
    assert!(bubble[2] <= COMPACT.0.mul_add(0.8, 0.5), "{bubble:?}");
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
    assert!(has(&rt, &format!("recent-{}", context(3))));
    let greeting = find(&rt, "greeting").rect;
    let card = find(&rt, "needs-you").rect;
    assert!(greeting[1] < card[1], "the greeting leads what needs you");
}

#[test]
fn an_empty_list_is_a_headed_block_centred_on_the_page() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Inbox);
    crate::support::with_inbox(&mut state, Vec::new());
    let rt = run(state, COMPACT, true);
    let empty = find(&rt, "inbox-empty");
    assert!(empty.label.as_ref().is_some_and(|said| !said.is_empty()));
    let middle = empty.rect[0] + empty.rect[2] / 2.0;
    assert!(
        (middle - COMPACT.0 / 2.0).abs() < 1.0,
        "the block is centred: {:?}",
        empty.rect
    );
    assert_eq!(
        find(&rt, "line").text_color,
        Some(current().tokens(true).phone.text_secondary)
    );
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
