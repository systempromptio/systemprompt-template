use systemprompt_ui_components::button::ButtonProps;
use systemprompt_ui_components::dialog::Dialog;
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::popover::Popover;
use systemprompt_ui_components::select::{SelectEvents, SelectProps};
use systemprompt_ui_components::theme::rune::motion_gate::{self, AllowRow, Job, Run};
use systemprompt_ui_components::theme::rune::{Cx, El, Key, col, text};
use systemprompt_ui_components::theme::rune_kit::root;
use systemprompt_ui_components::tooltip::Tooltip;

use crate::{edge_step, info, press_key, record, runtime, scheme_tokens, tap, track};

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Which {
    #[default]
    Dialog,
    Popover,
    Menu,
    Tooltip,
    Select,
}

#[derive(Default)]
pub(crate) struct State {
    pub which: Which,
    pub open: bool,
}

pub(crate) const ALL: [(Which, &str, &str); 5] = [
    (Which::Dialog, "dialog", "confirm-dialog"),
    (Which::Popover, "popover", "info-content"),
    (Which::Menu, "menu", "actions-menu"),
    (Which::Tooltip, "tooltip", "tip-tooltip"),
    (Which::Select, "select", "model-content"),
];

pub(crate) fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    let trigger = ButtonProps::new("opener", "Open").view(t, |s: &mut State| s.open = !s.open);
    let mut layer = Vec::new();
    let el = match s.which {
        Which::Dialog => {
            Dialog::new("confirm", "Delete this session?")
                .open(s.open)
                .close_label("Close")
                .on_close(|s: &mut State| s.open = false)
                .child(text("The session has 12 turns.").key("detail"))
                .build(t, &mut layer);
            trigger
        },
        Which::Popover => Popover::new("info", trigger)
            .title("Session details")
            .open(s.open)
            .on_close(|s: &mut State| s.open = false)
            .build(t, &mut layer),
        Which::Menu => Menu::new("actions", "Session actions", trigger)
            .item(MenuItem::new("rename", "Rename"))
            .open(s.open)
            .on_close(|s: &mut State| s.open = false)
            .build(t, &mut layer),
        Which::Tooltip => Tooltip::new("tip", trigger, "Save the session")
            .open(s.open)
            .build(t, &mut layer),
        Which::Select => SelectProps::new("model", "Model", vec!["Small".into(), "Large".into()])
            .open(s.open)
            .view(
                t,
                &mut layer,
                SelectEvents {
                    open: Box::new(|s: &mut State, open| s.open = open),
                    choose: Box::new(|_: &mut State, _| {}),
                },
            ),
    };
    root(col().padding(t.layout.space.xxl).child(el), layer)
}

// Why: a select opens from its own trigger, every other overlay from the
// shared opener button.
pub(crate) const fn opener(which: Which) -> &'static str {
    match which {
        Which::Select => "model-trigger",
        _ => "opener",
    }
}

pub(crate) fn close(
    rt: &mut systemprompt_ui_components::theme::rune::Runtime<State>,
    which: Which,
) {
    match which {
        Which::Tooltip | Which::Popover => tap(rt, opener(which)),
        _ => press_key(rt, Key::Escape),
    }
}

fn cells() -> Vec<(String, Job)> {
    let mut cells: Vec<(String, Job)> = Vec::new();
    for (which, name, _) in ALL {
        let open_close = move || {
            record(State { which, open: false }, view, |r: &mut Run<State>| {
                r.act("open", |rt| tap(rt, opener(which)));
                r.play(1.0);
                r.act("close", |rt| close(rt, which));
                r.play(1.0);
            })
        };
        let reverse = move || {
            record(State { which, open: false }, view, |r: &mut Run<State>| {
                r.act("open", |rt| tap(rt, opener(which)));
                r.play(0.1);
                r.act("close halfway", |rt| close(rt, which));
                r.play(1.0);
            })
        };
        cells.push((format!("{name}/open-close"), Box::new(open_close)));
        cells.push((format!("{name}/reverse-at-half"), Box::new(reverse)));
    }
    cells
}

const ALLOW: &[AllowRow] = &[];

#[test]
fn every_overlay_passes_the_motion_gate_opening_closing_and_reversed() {
    motion_gate::gate_rows(cells(), ALLOW);
}

#[test]
fn an_overlay_open_on_the_first_frame_does_not_animate() {
    for (which, name, surface) in ALL {
        let rt = runtime(State { which, open: true }, view);
        let e = info(&rt, surface).unwrap_or_else(|| panic!("{name}: no {surface}"));
        assert!((e.opacity - 1.0).abs() < 1e-3, "{name} faded in on load");
        assert!((e.scale - 1.0).abs() < 1e-3, "{name} scaled in on load");
    }
}

// Why: the built-in tooltip is Rune's own El::help surface, which scales
// from 0.96 and fades out on Rune's long exit; that is upstream request R2
// (docs/ui/UPSTREAM-REQUESTS.md), so the timing checks below cover the kit's
// own overlays only.
fn kit_own() -> impl Iterator<Item = (Which, &'static str, &'static str)> {
    ALL.into_iter()
        .filter(|(which, ..)| *which != Which::Tooltip)
}

// Why: section 4.1 of the native bar: an overlay leaves within its `fast`
// fade (83 ms, five frames at 60 Hz) and a frame either side.
const EXIT_FRAMES: usize = 7;
// Why: and arrives within `slow` (250 ms, a dialog's; a flyout takes
// `normal`, 167 ms), fifteen frames, and a frame either side.
const ENTER_FRAMES: usize = 17;
// Why: the most an overlay travels while it fades: a flyout's 8 pt rise.
const TRAVEL: f32 = 8.0;
// Why: the smallest scale a dialog grows from.
const DIALOG_FROM: f32 = 0.98;

#[test]
fn an_exit_fades_to_the_end_within_fast() {
    for (which, name, surface) in kit_own() {
        let mut rt = runtime(State { which, open: false }, view);
        tap(&mut rt, opener(which));
        track(&mut rt, surface, 60);
        close(&mut rt, which);
        let frames = track(&mut rt, surface, 30);
        let shown: Vec<f32> = frames.iter().map_while(|f| f.map(|(_, o)| o)).collect();
        assert!(!shown.is_empty(), "{name} vanished at once");
        assert!(
            shown.windows(2).all(|w| w[1] <= w[0] + 1e-3),
            "{name}'s exit fade went back up: {shown:?}"
        );
        assert!(
            shown.len() <= EXIT_FRAMES,
            "{name}'s exit took {} frames: {shown:?}",
            shown.len()
        );
        assert!(
            frames.last().is_some_and(Option::is_none),
            "{name} never unmounted"
        );
    }
}

#[test]
fn an_overlay_enters_on_fluent_timing_rising_at_most_8_pt() {
    for (which, name, surface) in kit_own() {
        let mut rt = runtime(State { which, open: false }, view);
        tap(&mut rt, opener(which));
        let mut frames = Vec::new();
        for _ in 0..30 {
            rt.frame(crate::STEP);
            if let Some(e) = info(&rt, surface) {
                assert!(
                    e.scale >= DIALOG_FROM - 1e-3 && e.scale <= 1.0 + 1e-3,
                    "{name} scaled past a dialog's: {}",
                    e.scale
                );
                frames.push((e.rect, e.opacity));
            }
        }
        let (rest, _) = *frames
            .last()
            .unwrap_or_else(|| panic!("{name} never showed"));
        assert!(
            frames.iter().all(|(r, _)| edge_step(*r, rest) <= TRAVEL),
            "{name} travelled more than {TRAVEL} pt"
        );
        let full = frames.iter().position(|(_, o)| *o > 0.999);
        assert!(
            full.is_some_and(|f| f <= ENTER_FRAMES),
            "{name}'s fade in took {full:?} frames"
        );
    }
}

// Why: a modal's scrim dims the page; it does not frost it.
#[test]
fn the_dialog_scrim_does_not_blur_the_page() {
    let rt = runtime(
        State {
            which: Which::Dialog,
            open: true,
        },
        view,
    );
    let scrim = info(&rt, "confirm-scrim").expect("the scrim is mounted");
    assert!(scrim.backdrop_blur.abs() < 1e-3, "{}", scrim.backdrop_blur);
}
