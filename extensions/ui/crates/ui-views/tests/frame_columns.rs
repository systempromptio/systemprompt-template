// The Regular and Wide body row: which columns show at every width and
// combination of open sides, that the conversation keeps its minimum and
// the columns tile the row, focus order, the floating pane's scrim, the
// dividers' keys and drags, and the title bar's side toggles and chords.

use systemprompt_ui_views::components::theme::rune::{
    Cx, El, ElementInfo, Env, Key, KeyEvent, Mods, Runtime, col, el, row,
};
use systemprompt_ui_views::components::theme::{Embedded, Tokens};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::{
    BIG_STEP, CHAT_MIN, ColumnDrag, ColumnEvents, Columns, PANE_DEFAULT, STEP, Shown, Side,
    SideWant, WorkIntent, chord, chord_for, columns, fit, pane_toggle, sidebar_default,
    sidebar_toggle,
};

use crate::work_support::{
    BRAND, assert_focus_in_visual_order, assert_labelled, click, find, focus_order, has, matrix,
    run, tokens,
};

const WIDTHS: [f32; 6] = [720.0, 800.0, 1024.0, 1200.0, 1440.0, 1920.0];
const TILES: [&str; 5] = [
    "column-sidebar",
    "divider-sidebar",
    "column-chat",
    "divider-pane",
    "column-pane",
];
const STOPS: [&str; 5] = [
    "in-sidebar",
    "divider-sidebar",
    "in-chat",
    "divider-pane",
    "in-pane",
];

struct Host {
    brand: Embedded,
    dark: bool,
    width: f32,
    sidebar: SideWant,
    pane: SideWant,
    last: Side,
    drag: ColumnDrag,
    intents: Vec<WorkIntent>,
}

impl Host {
    fn new(width: f32, sidebar: bool, pane: bool, last: Side) -> Self {
        Self {
            brand: BRAND,
            dark: false,
            width,
            sidebar: SideWant {
                open: sidebar,
                width: 280.0,
            },
            pane: SideWant {
                open: pane,
                width: 480.0,
            },
            last,
            drag: ColumnDrag::default(),
            intents: Vec::new(),
        }
    }
}

fn apply(host: &mut Host, intent: WorkIntent) {
    host.intents.push(intent);
}

const fn drag(host: &mut Host) -> &mut ColumnDrag {
    &mut host.drag
}

fn stop(t: &Tokens, key: &'static str) -> El {
    el().key(key)
        .role("button")
        .label(key)
        .focusable(true)
        .size(t.layout.min_hit_target, t.layout.min_hit_target)
}

fn view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = tokens(host.brand, host.dark);
    let c = Columns {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        fit: fit(host.width, host.sidebar, host.pane, host.last),
        drag: host.drag,
        reduced: true,
    };
    let events = ColumnEvents { send: apply, drag };
    let sidebar = col().key("sidebar-body").child(stop(t, "in-sidebar"));
    let chat = col().key("chat-body").child(stop(t, "in-chat"));
    let pane = col().key("pane-body").child(stop(t, "in-pane"));
    columns(t, &c, [sidebar, chat, pane], events)
}

fn toggles_view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = tokens(host.brand, host.dark);
    let size = SizeClass::Regular;
    row()
        .child(sidebar_toggle(t, host.sidebar.open, size, apply))
        .child(pane_toggle(t, host.pane.open, size, apply))
}

fn start(host: Host) -> Runtime<Host> {
    let window = (host.width, 800.0);
    let mut rt = Runtime::new(host, view, window, Env::new(false, 2.0));
    rt.frame(0.0);
    rt.settle_all();
    rt
}

fn intents(rt: &mut Runtime<Host>) -> Vec<WorkIntent> {
    let mut out = Vec::new();
    rt.update(|host, _| out = std::mem::take(&mut host.intents));
    out
}

fn press(rt: &mut Runtime<Host>, focus: &str, key: Key, shift: bool) {
    let focus = focus.to_owned();
    rt.update(move |_, tx| tx.focus(focus, true));
    rt.frame(0.0);
    rt.key(KeyEvent {
        key,
        mods: Mods {
            shift,
            ..Mods::default()
        },
    });
    rt.frame(0.0);
}

fn centre(e: &ElementInfo) -> (f32, f32) {
    (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0)
}

fn drag_by(rt: &mut Runtime<Host>, key: &str, travel: &[f32]) {
    let (x, y) = centre(&find(rt, key));
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    for dx in travel {
        rt.pointer_move(x + dx, y);
        rt.frame(1.0 / 60.0);
    }
    let end = travel.last().copied().unwrap_or(0.0);
    rt.pointer_up(x + end, y);
    rt.frame(1.0 / 60.0);
    rt.settle_all();
}

#[test]
fn the_columns_hold_at_every_width_and_combination() {
    for width in WIDTHS {
        for (sidebar, pane) in [(false, false), (true, false), (false, true), (true, true)] {
            for last in [Side::Sidebar, Side::Pane] {
                let host = Host::new(width, sidebar, pane, last);
                let expect = fit(width, host.sidebar, host.pane, last);
                let rt = start(host);
                let case = format!("{width} sidebar {sidebar} pane {pane} last {last:?}");
                let docked = |s: Shown| matches!(s, Shown::Docked(_));
                let overlay = matches!(expect.pane, Shown::Overlay(_));
                assert_eq!(has(&rt, "column-sidebar"), docked(expect.sidebar), "{case}");
                assert_eq!(
                    has(&rt, "divider-sidebar"),
                    docked(expect.sidebar),
                    "{case}"
                );
                assert_eq!(has(&rt, "in-sidebar"), docked(expect.sidebar), "{case}");
                assert_eq!(has(&rt, "column-pane"), expect.pane.is_shown(), "{case}");
                assert_eq!(has(&rt, "in-pane"), expect.pane.is_shown(), "{case}");
                assert_eq!(has(&rt, "divider-pane"), docked(expect.pane), "{case}");
                assert_eq!(has(&rt, "pane-scrim"), overlay, "{case}");
                let chat = find(&rt, "column-chat");
                assert!(
                    chat.rect[2] >= CHAT_MIN - 0.5,
                    "{case}: chat {}",
                    chat.rect[2]
                );
                assert!((chat.rect[2] - expect.chat).abs() < 0.5, "{case}");
                let line = find(&rt, "frame-columns");
                let mut edge = line.rect[0];
                for key in TILES.iter().filter(|k| has(&rt, k)) {
                    if overlay && *key == "column-pane" {
                        continue;
                    }
                    let tile = find(&rt, key);
                    assert!(
                        (tile.rect[0] - edge).abs() < 0.5,
                        "{case}: {key} overlaps or gaps"
                    );
                    edge = tile.rect[0] + tile.rect[2];
                }
                assert!(
                    (edge - (line.rect[0] + line.rect[2])).abs() < 0.5,
                    "{case}: row not filled"
                );
                let order: Vec<String> = focus_order(&rt)
                    .into_iter()
                    .filter(|k| STOPS.contains(&k.as_str()))
                    .collect();
                // Why: a floating pane holds focus over its scrim; what lies
                // under it takes none until the pane closes.
                let want: Vec<&str> = STOPS
                    .iter()
                    .copied()
                    .filter(|k| has(&rt, k) && (!overlay || *k == "in-pane"))
                    .collect();
                assert_eq!(order, want, "{case}");
            }
        }
    }
}

#[test]
fn every_brand_labels_the_dividers() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(1440.0, true, true, Side::Pane);
        host.brand = brand;
        host.dark = dark;
        let rt = start(host);
        assert_labelled(&rt);
        assert_focus_in_visual_order(&rt);
        let divider = find(&rt, "divider-sidebar");
        assert_eq!(divider.role, "separator");
        assert_eq!(divider.label.as_deref(), Some("Resize the sidebar"));
        assert_eq!(
            find(&rt, "divider-pane").label.as_deref(),
            Some("Resize the working pane")
        );
    }
}

// At rest each divider draws one hairline in the subtle border role and no
// band of its own over its side's ground.
#[test]
fn a_resting_divider_is_one_subtle_hairline() {
    for dark in [false, true] {
        let mut host = Host::new(1440.0, true, true, Side::Sidebar);
        host.dark = dark;
        let t = tokens(BRAND, dark);
        let rt = start(host);
        for key in ["divider-sidebar", "divider-pane"] {
            let drawn = rt.elements();
            let lines: Vec<_> = drawn
                .iter()
                .filter(|e| e.path.contains(key) && e.key.as_deref() != Some(key))
                .collect();
            assert!(!lines.is_empty(), "{key} draws its line");
            for line in lines {
                assert!(line.rect[2] <= 1.0 + f32::EPSILON, "{key}: {:?}", line.rect);
                assert_eq!(line.fill, t.kit.c.border_muted, "{key}");
            }
        }
    }
}

#[test]
fn a_pane_that_cannot_dock_floats_and_its_scrim_closes_it() {
    let host = Host::new(800.0, false, true, Side::Pane);
    assert!(matches!(
        fit(800.0, host.sidebar, host.pane, Side::Pane).pane,
        Shown::Overlay(_)
    ));
    let mut rt = start(host);
    let pane = find(&rt, "column-pane");
    assert_eq!(pane.role, "dialog");
    let scrim = find(&rt, "pane-scrim");
    let (x, y) = (scrim.rect[0] + 20.0, scrim.rect[1] + scrim.rect[3] / 2.0);
    assert!(x < pane.rect[0], "the press lands on the scrim");
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    assert_eq!(intents(&mut rt), [WorkIntent::TogglePane]);
}

#[test]
fn the_sidebar_divider_steps_and_resets_from_the_keyboard() {
    let mut rt = start(Host::new(1440.0, true, false, Side::Sidebar));
    let default = sidebar_default(tokens(BRAND, false));
    press(&mut rt, "divider-sidebar", Key::Right, false);
    press(&mut rt, "divider-sidebar", Key::Right, true);
    press(&mut rt, "divider-sidebar", Key::Left, false);
    press(&mut rt, "divider-sidebar", Key::Home, false);
    assert_eq!(
        intents(&mut rt),
        [
            WorkIntent::ResizeSidebar(280.0 + STEP),
            WorkIntent::ResizeSidebar(280.0 + BIG_STEP),
            WorkIntent::ResizeSidebar(280.0 - STEP),
            WorkIntent::ResizeSidebar(default),
        ]
    );
}

#[test]
fn the_pane_divider_steps_and_resets_from_the_keyboard() {
    let mut rt = start(Host::new(1440.0, false, true, Side::Pane));
    press(&mut rt, "divider-pane", Key::Left, false);
    press(&mut rt, "divider-pane", Key::Left, true);
    press(&mut rt, "divider-pane", Key::Right, false);
    press(&mut rt, "divider-pane", Key::Home, false);
    assert_eq!(
        intents(&mut rt),
        [
            WorkIntent::ResizePane(480.0 + STEP),
            WorkIntent::ResizePane(480.0 + BIG_STEP),
            WorkIntent::ResizePane(480.0 - STEP),
            WorkIntent::ResizePane(PANE_DEFAULT),
        ]
    );
}

#[test]
fn a_drag_follows_the_pointer_and_commits_once_on_release() {
    let mut rt = start(Host::new(1440.0, true, false, Side::Sidebar));
    let before = find(&rt, "column-sidebar").rect[2];
    let (x, y) = centre(&find(&rt, "divider-sidebar"));
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_move(x + 15.0, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_move(x + 30.0, y);
    rt.frame(1.0 / 60.0);
    rt.settle_all();
    assert!((find(&rt, "column-sidebar").rect[2] - (before + 30.0)).abs() < 0.5);
    assert!(
        intents(&mut rt).is_empty(),
        "nothing is raised while the drag is held"
    );
    rt.pointer_up(x + 30.0, y);
    rt.frame(1.0 / 60.0);
    assert_eq!(intents(&mut rt), [WorkIntent::ResizeSidebar(310.0)]);
    rt.update(|host, _| assert!(!host.drag.is_held()));
}

#[test]
fn a_drag_is_clamped_to_the_fit_range() {
    let mut rt = start(Host::new(1440.0, true, false, Side::Sidebar));
    drag_by(&mut rt, "divider-sidebar", &[100.0, 200.0]);
    assert_eq!(intents(&mut rt), [WorkIntent::ResizeSidebar(360.0)]);
}

#[test]
fn the_pane_divider_widens_the_pane_leftward() {
    let mut rt = start(Host::new(1440.0, false, true, Side::Pane));
    drag_by(&mut rt, "divider-pane", &[25.0, 50.0]);
    assert_eq!(intents(&mut rt), [WorkIntent::ResizePane(430.0)]);
}

#[test]
fn a_drag_under_half_the_minimum_collapses_the_side() {
    let mut rt = start(Host::new(1440.0, true, false, Side::Sidebar));
    drag_by(&mut rt, "divider-sidebar", &[-100.0, -200.0]);
    assert_eq!(intents(&mut rt), [WorkIntent::ToggleSidebar]);
    let mut rt = start(Host::new(1440.0, false, true, Side::Pane));
    drag_by(&mut rt, "divider-pane", &[150.0, 350.0]);
    assert_eq!(intents(&mut rt), [WorkIntent::TogglePane]);
}

#[test]
fn a_double_press_resets_the_width() {
    let mut rt = start(Host::new(1440.0, true, false, Side::Sidebar));
    let default = sidebar_default(tokens(BRAND, false));
    click(&mut rt, "divider-sidebar");
    click(&mut rt, "divider-sidebar");
    assert_eq!(intents(&mut rt), [WorkIntent::ResizeSidebar(default)]);
}

#[test]
fn the_toggles_show_their_side_and_raise_their_intents() {
    for (sidebar, pane) in [(false, false), (true, true), (true, false)] {
        let host = Host::new(480.0, sidebar, pane, Side::Pane);
        let mut rt = run(host, toggles_view, false);
        assert_labelled(&rt);
        let left = find(&rt, "toggle-sidebar");
        let right = find(&rt, "toggle-pane");
        assert_eq!(left.expanded, Some(sidebar));
        assert_eq!(right.expanded, Some(pane));
        let (show, hide) = ("Show sidebar", "Hide sidebar");
        assert_eq!(
            left.label.as_deref(),
            Some(if sidebar { hide } else { show })
        );
        let (show, hide) = ("Show the working pane", "Hide the working pane");
        assert_eq!(right.label.as_deref(), Some(if pane { hide } else { show }));
        click(&mut rt, "toggle-sidebar");
        click(&mut rt, "toggle-pane");
        assert_eq!(
            intents(&mut rt),
            [WorkIntent::ToggleSidebar, WorkIntent::TogglePane]
        );
    }
}

#[test]
fn the_chords_name_their_sides() {
    assert_eq!(chord("Mod+B"), Some(WorkIntent::ToggleSidebar));
    assert_eq!(chord("Mod+I"), Some(WorkIntent::TogglePane));
    assert_eq!(chord("Mod+K"), None);
    let key = |c: char| KeyEvent {
        key: Key::Command(c),
        mods: Mods {
            cmd: true,
            ctrl: !cfg!(target_os = "macos"),
            ..Mods::default()
        },
    };
    assert_eq!(chord_for(&key('b')), Some(WorkIntent::ToggleSidebar));
    assert_eq!(chord_for(&key('i')), Some(WorkIntent::TogglePane));
    assert_eq!(chord_for(&key('k')), None);
}
