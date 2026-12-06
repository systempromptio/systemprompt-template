// A narrow window behaves as the narrow mode, not as a squeezed desktop: at
// Compact a side region is a full layer over the chat, a destination's
// details rise as a bottom sheet whose height share and corner come from the
// theme, the sub-navigation is a select, and Escape closes the top layer and
// gives focus back to the control that opened it.

use systemprompt_ui_tour::probe::{find, has, tokens};
use systemprompt_ui_views::components::drawer::{
    DETAILS, DETAILS_BUTTON, Drawer, DrawerState, NAV, SHEET, ShellDetails, ShellNav, ViewShell,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::size_class::{SHEET_SHARE, SizeClass};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{
    Cx, El, Env, Key, KeyEvent, Mods, Runtime, col, text,
};
use systemprompt_ui_views::components::theme::rune_kit::root;

const PHONE: (f32, f32) = (390.0, 800.0);
const DESK: (f32, f32) = (1280.0, 800.0);
const STEP: f64 = 1.0 / 60.0;

struct App {
    size: SizeClass,
    window: (f32, f32),
    details: DrawerState,
    side: DrawerState,
    nav: usize,
    nav_open: bool,
}

fn details(app: &mut App) -> &mut DrawerState {
    &mut app.details
}

fn side(app: &mut App) -> &mut DrawerState {
    &mut app.side
}

fn choose(app: &mut App, i: usize) {
    app.nav = i;
}

fn toggle(app: &mut App, open: bool) {
    app.nav_open = open;
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(Embedded::Systemprompt, false);
    let mut layer = Vec::new();
    let shell = ViewShell {
        key: "scheduled".to_owned(),
        title: "Scheduled".to_owned(),
        size: app.size,
        locale: Locale::En,
        window: app.window,
        reduced: true,
        nav: Some(ShellNav {
            options: vec!["Jobs".to_owned(), "Runs".to_owned()],
            current: app.nav,
            open: app.nav_open,
            choose,
            toggle,
        }),
        details: Some(ShellDetails {
            state: app.details,
            access: details,
            children: vec![text("Facts").key("facts")],
        }),
    }
    .build(t, &mut layer);
    Drawer::new("sidebar", "Sessions")
        .bind(side)
        .reduced_motion(true)
        .at_size(app.size, app.window.0)
        .child(text("Rows").key("rows"))
        .build(t, &app.side, &mut layer);
    root(col().key("page").w_full().h_full().child(shell), layer)
}

fn run(window: (f32, f32), open: (bool, bool)) -> Runtime<App> {
    let state = |o: bool| {
        let mut s = DrawerState::default();
        if o {
            s.open();
        }
        s
    };
    let app = App {
        size: SizeClass::from_width(window.0),
        window,
        details: state(open.0),
        side: state(open.1),
        nav: 0,
        nav_open: false,
    };
    let mut rt = Runtime::new(app, view, window, Env::new(false, 2.0));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    rt.frame(0.0);
    for _ in 0..30 {
        rt.frame(STEP);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("{key} is not laid out"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn escape(rt: &mut Runtime<App>) {
    rt.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    settle(rt);
}

fn roles(rt: &Runtime<App>) -> Vec<&'static str> {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .map(|e| e.role)
        .collect()
}

#[test]
fn compact_details_rise_as_a_sheet_sized_by_the_theme() {
    let t = tokens(Embedded::Systemprompt, false);
    let rt = run(PHONE, (true, false));
    let sheet = find(&rt, &format!("scheduled{DETAILS}{SHEET}"));
    assert_eq!(sheet.role, "dialog");
    assert!(
        PHONE.1.mul_add(-SHEET_SHARE, sheet.rect[3]).abs() < 0.5,
        "{:?}",
        sheet.rect
    );
    assert!(
        (sheet.rect[1] + sheet.rect[3] - PHONE.1).abs() < 0.5,
        "on the bottom edge"
    );
    assert!((sheet.rect[2] - PHONE.0).abs() < 0.5, "the window's width");
    assert!((sheet.radius - t.layout.surface_radius).abs() < 0.01);
    assert_eq!(SizeClass::sheet_corners(t)[0], t.layout.surface_radius);
    assert!(has(&rt, "facts"));
}

#[test]
fn a_side_region_is_a_full_layer_only_at_compact() {
    let rt = run(PHONE, (false, true));
    let panel = find(&rt, "sidebar-drawer");
    assert!((panel.rect[2] - PHONE.0).abs() < 0.5, "{:?}", panel.rect);
    let rt = run(DESK, (false, true));
    let panel = find(&rt, "sidebar-drawer");
    assert!(panel.rect[2] < DESK.0 / 2.0, "{:?}", panel.rect);
}

#[test]
fn the_sub_navigation_is_a_select_when_narrow() {
    let rt = run(PHONE, (false, false));
    let found = roles(&rt);
    assert!(found.contains(&"combobox"), "{found:?}");
    assert!(!found.contains(&"radiogroup"));
    let rt = run(DESK, (false, false));
    let found = roles(&rt);
    assert!(found.contains(&"radiogroup"), "{found:?}");
    assert!(!found.contains(&"combobox"));
    assert!(has(&rt, &format!("scheduled{NAV}")));
}

#[test]
fn escape_closes_the_top_layer_and_focus_returns_to_its_opener() {
    for window in [PHONE, DESK] {
        let button = format!("scheduled{DETAILS_BUTTON}");
        let mut rt = run(window, (false, false));
        click(&mut rt, &button);
        rt.update(|app, _| assert!(app.details.is_open()));
        escape(&mut rt);
        rt.update(|app, _| assert!(!app.details.is_open(), "Escape closes it"));
        assert_eq!(rt.presented_focus_key(), Some(button.as_str()));
    }
}
