use systemprompt_ui_components::button::ButtonProps;
use systemprompt_ui_components::dialog::Dialog;
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::popover::Popover;
use systemprompt_ui_components::select::{SelectEvents, SelectProps};
use systemprompt_ui_components::theme::rune::motion_gate::{self, AllowRow, Job, Run};
use systemprompt_ui_components::theme::rune::{Cx, El, Key, col, text};
use systemprompt_ui_components::theme::rune_kit::root;
use systemprompt_ui_components::tooltip::Tooltip;

use crate::{edge_step, info, press_key, record, runtime, tap, tokens, track};

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Which {
    #[default]
    Dialog,
    Popover,
    Menu,
    Tooltip,
    Select,
}

#[derive(Default)]
pub struct State {
    pub which: Which,
    pub open: bool,
}

pub const ALL: [(Which, &str, &str); 5] = [
    (Which::Dialog, "dialog", "confirm-dialog"),
    (Which::Popover, "popover", "info-content"),
    (Which::Menu, "menu", "actions-menu"),
    (Which::Tooltip, "tooltip", "tip-tooltip"),
    (Which::Select, "select", "model-content"),
];

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tokens(cx);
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
pub const fn opener(which: Which) -> &'static str {
    match which {
        Which::Select => "model-trigger",
        _ => "opener",
    }
}

pub fn close(rt: &mut systemprompt_ui_components::theme::rune::Runtime<State>, which: Which) {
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

#[test]
fn an_exit_runs_to_completion_before_the_surface_goes() {
    for (which, name, surface) in ALL {
        let mut rt = runtime(State { which, open: false }, view);
        tap(&mut rt, opener(which));
        track(&mut rt, surface, 60);
        close(&mut rt, which);
        let frames = track(&mut rt, surface, 60);
        let shown: Vec<f32> = frames.iter().map_while(|f| f.map(|(_, o)| o)).collect();
        assert!(shown.len() > 2, "{name} vanished at once: {shown:?}");
        assert!(
            shown.windows(2).all(|w| w[1] <= w[0] + 1e-3),
            "{name}'s exit fade went back up: {shown:?}"
        );
        assert!(
            shown.last().is_some_and(|o| *o < 0.05),
            "{name} was cut before it faded: {shown:?}"
        );
        assert!(
            frames.last().is_some_and(Option::is_none),
            "{name} never unmounted"
        );
    }
}

#[test]
fn an_overlay_closed_halfway_turns_back_from_where_it_is() {
    for (which, name, surface) in ALL {
        let mut rt = runtime(State { which, open: false }, view);
        tap(&mut rt, opener(which));
        let opening = track(&mut rt, surface, 6);
        close(&mut rt, which);
        let closing = track(&mut rt, surface, 30);
        let path: Vec<[f32; 4]> = opening
            .iter()
            .chain(closing.iter())
            .map_while(|f| f.map(|(r, _)| r))
            .collect();
        let steps: Vec<f32> = path.windows(2).map(|w| edge_step(w[0], w[1])).collect();
        let before = steps.get(4).copied().unwrap_or_default();
        let at = steps.get(5).copied().unwrap_or_default();
        assert!(
            at <= before + 1.0,
            "{name} jumped when reversed: {before} pt then {at} pt ({steps:?})"
        );
        assert!(steps.iter().all(|s| *s < 4.0), "{name} jumped: {steps:?}");
    }
}
