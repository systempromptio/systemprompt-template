// A long section page scrolls under the wheel in either column of the
// frame: drawn as the conversation column's child and as the working
// pane's, a wheel at the pointer over the page moves a row near its foot.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::page::{Page, Place};
use systemprompt_ui_views::components::theme::rune::{Cx, El, Env, Runtime, col, el, text};
use systemprompt_ui_views::components::theme::{Embedded, Tokens, UiTheme};
use systemprompt_ui_views::frame::work::{
    ColumnDrag, ColumnEvents, Columns, Side, SideWant, WorkIntent, columns, fit,
};

const WINDOW: (f32, f32) = (1440.0, 700.0);
const ROWS: usize = 60;

#[derive(Clone, Copy)]
struct Host {
    in_pane: bool,
    drag: ColumnDrag,
}

fn tokens() -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(false)
}

fn apply(_: &mut Host, intent: WorkIntent) {
    drop(intent);
}

const fn drag(host: &mut Host) -> &mut ColumnDrag {
    &mut host.drag
}

fn tall(t: &Tokens, place: Place) -> El {
    let rows = (0..ROWS).map(|i| {
        el().key(format!("tall-row-{i}"))
            .h(t.layout.space.xl * 2.0)
            .w_full()
            .child(text(format!("Row {i}")))
    });
    Page::new("tall-page", "Tall")
        .place(place)
        .locale(Locale::En)
        .child(col().key("tall-rows").w_full().children(rows))
        .build(t)
}

fn view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = tokens();
    let want = |open| SideWant { open, width: 480.0 };
    let c = Columns {
        locale: Locale::En,
        fit: fit(WINDOW.0, want(false), want(host.in_pane), Side::Pane),
        drag: host.drag,
        reduced: true,
    };
    let (chat, pane) = if host.in_pane {
        (col().key("chat-body"), tall(t, Place::Pane))
    } else {
        (tall(t, Place::Centre), col().key("pane-body"))
    };
    let events = ColumnEvents { send: apply, drag };
    columns(t, &c, [col().key("sidebar-body"), chat, pane], events)
}

fn y_of(rt: &Runtime<Host>, key: &str) -> f32 {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .map_or_else(|| panic!("no {key}"), |e| e.rect[1])
}

fn wheel_moves(in_pane: bool) -> (f32, f32) {
    let host = Host {
        in_pane,
        drag: ColumnDrag::default(),
    };
    let mut rt = Runtime::new(host, view, WINDOW, Env::new(false, 2.0));
    rt.frame(0.0);
    rt.settle_all();
    let page = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("tall-page"))
        .map_or_else(|| panic!("no page"), |e| e.rect);
    assert!(
        page[3] <= WINDOW.1 + 0.5,
        "the page is window-sized: {page:?}"
    );
    let foot = format!("tall-row-{}", ROWS - 5);
    let before = y_of(&rt, &foot);
    let (x, y) = (page[0] + page[2] / 2.0, page[1] + page[3] / 2.0);
    rt.pointer_move(x, y);
    rt.frame(0.0);
    for _ in 0..6 {
        rt.wheel(x, y, -400.0);
        rt.frame(0.0);
    }
    rt.settle_all();
    (before, y_of(&rt, &foot))
}

#[test]
fn a_long_page_in_the_pane_scrolls_under_the_wheel() {
    let (before, after) = wheel_moves(true);
    assert!(after < before, "pane: the foot row stayed at {before}");
}

#[test]
fn a_long_page_in_the_centre_scrolls_under_the_wheel() {
    let (before, after) = wheel_moves(false);
    assert!(after < before, "centre: the foot row stayed at {before}");
}
