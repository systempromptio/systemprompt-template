use systemprompt_ui_components::drawer::{Drawer, DrawerState};
use systemprompt_ui_components::theme::rune::motion_gate::{self, AllowRow, Job, Run};
use systemprompt_ui_components::theme::rune::{Cx, El, col, text};
use systemprompt_ui_components::theme::rune_kit::root;

use crate::{info, record, runtime, scheme_tokens, track};

#[derive(Default)]
struct State {
    drawer: DrawerState,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = scheme_tokens(cx);
    let mut layer = Vec::new();
    Drawer::new("sidebar", "Sessions")
        .bind(|s: &mut State| &mut s.drawer)
        .reduced_motion(cx.is_reduced_motion())
        .child(text("Today").key("today"))
        .build(t, &s.drawer, &mut layer);
    root(col(), layer)
}

fn set(rt: &mut systemprompt_ui_components::theme::rune::Runtime<State>, f: fn(&mut DrawerState)) {
    rt.update(|s, _| f(&mut s.drawer));
}

// Why: the panel motion's 150 ms is nine frames at 60 Hz; about a
// quarter, a half and three quarters of it.
const REVERSE_AT: [f64; 3] = [0.04, 0.08, 0.12];

fn cells() -> Vec<(String, Job)> {
    let mut cells: Vec<(String, Job)> = vec![(
        "drawer/open-close".to_owned(),
        Box::new(|| {
            record(State::default(), view, |r: &mut Run<State>| {
                r.act("open", |rt| set(rt, DrawerState::open));
                r.play(1.0);
                r.act("close", |rt| set(rt, DrawerState::close));
                r.play(1.0);
            })
        }),
    )];
    for at in REVERSE_AT {
        cells.push((
            format!("drawer/reverse-at-{at}"),
            Box::new(move || {
                record(State::default(), view, |r: &mut Run<State>| {
                    r.act("open", |rt| set(rt, DrawerState::open));
                    r.play(at);
                    r.act("close", |rt| set(rt, DrawerState::close));
                    r.play(1.0);
                })
            }),
        ));
    }
    cells.push((
        "drawer/drag-release".to_owned(),
        Box::new(|| {
            record(State::default(), view, |r: &mut Run<State>| {
                for f in [0.1, 0.2, 0.3, 0.4, 0.5] {
                    r.act("drag", move |rt| rt.update(move |s, _| s.drawer.drag_to(f)));
                    r.play(1.0 / 60.0);
                }
                r.act("release", |rt| set(rt, DrawerState::release));
                r.play(1.0);
            })
        }),
    ));
    cells
}

const ALLOW: &[AllowRow] = &[];

#[test]
fn the_drawer_passes_the_motion_gate_opening_closing_reversed_and_dragged() {
    motion_gate::gate_rows(cells(), ALLOW);
}

// Why: The panel's speed (pt a frame) over `frames` of opening and then
// `after` frames of closing.
fn speeds(frames: usize, after: usize) -> Vec<f32> {
    let mut rt = runtime(State::default(), view);
    set(&mut rt, DrawerState::open);
    let mut path = track(&mut rt, "sidebar-drawer", frames);
    set(&mut rt, DrawerState::close);
    path.extend(track(&mut rt, "sidebar-drawer", after));
    let x: Vec<f32> = path.iter().filter_map(|f| f.map(|(r, _)| r[0])).collect();
    x.windows(2).map(|w| w[1] - w[0]).collect()
}

// Why: a close that restarted from rest would drop the panel's speed and
// then take the spring's first step the other way, a change of both added
// together; one that carries its speed changes it by less than the
// opening's top speed alone.
#[test]
fn a_reversal_carries_the_panels_speed() {
    let first = speeds(30, 0).iter().fold(0.0f32, |m, v| m.max(v.abs()));
    for frames in [3, 5, 7] {
        let v = speeds(frames, 6);
        let (before, after) = (v[frames - 2], v[frames - 1]);
        assert!(
            (after - before).abs() < first,
            "reversed at frame {frames}: {before} then {after}, a restart's step is {first} ({v:?})"
        );
    }
}

// Why: under reduced motion the drawer opens and closes at once (native
// bar, section 4).
#[test]
fn under_reduced_motion_the_drawer_lands_at_once() {
    let mut rt = runtime(State::default(), view);
    rt.set_system_reduced_motion(true);
    rt.frame(crate::STEP);
    set(&mut rt, DrawerState::open);
    let open = track(&mut rt, "sidebar-drawer", 2);
    let first = open
        .first()
        .copied()
        .flatten()
        .expect("the panel is mounted");
    assert!(first.0[0].abs() < 0.5, "the panel travelled: {:?}", first.0);
    set(&mut rt, DrawerState::close);
    let closed = track(&mut rt, "sidebar-drawer", 2);
    let drawn = closed.first().copied().flatten().map_or(0.0, |(_, op)| op);
    assert!(drawn < 1e-3, "the closed panel stayed drawn: {drawn}");
}

#[test]
fn a_drawer_open_on_the_first_frame_does_not_animate() {
    let mut s = State::default();
    s.drawer.open();
    let rt = runtime(s, view);
    let e = info(&rt, "sidebar-drawer").expect("the panel is mounted");
    assert!(e.rect[0].abs() < 0.5, "{:?}", e.rect);
}

// Why: the panel's opacity rides the drawer's spring with its edge, never a
// timed fade (N1), and it is opaque once open.
#[test]
fn the_panel_arrives_opaque_on_the_drawers_spring() {
    let mut rt = runtime(State::default(), view);
    set(&mut rt, DrawerState::open);
    let path = track(&mut rt, "sidebar-drawer", 30);
    assert!(
        !path.is_empty() && path.iter().all(Option::is_some),
        "{path:?}"
    );
    let last = path.iter().flatten().last().map_or(0.0, |(_, op)| *op);
    assert!(
        (last - 1.0).abs() < 1e-3,
        "the open panel is not opaque: {path:?}"
    );
}
