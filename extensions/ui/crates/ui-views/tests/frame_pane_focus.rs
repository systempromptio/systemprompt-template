// The working pane's edge: focus inside the pane (on a control, on a
// focusable region filling it) or on the divider moves none of the pane's
// content.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Env, Runtime, col, el};
use systemprompt_ui_views::frame::work::{
    ColumnDrag, ColumnEvents, Columns, Side, SideWant, WorkIntent, columns, fit,
};

use crate::work_support::{BRAND, find, tokens};

const WIDTH: f32 = 1200.0;
const STOPS: [&str; 3] = ["in-pane", "pane-region", "divider-pane"];

struct Host {
    brand: Embedded,
    drag: ColumnDrag,
}

fn apply(_: &mut Host, _: WorkIntent) {}

const fn drag(host: &mut Host) -> &mut ColumnDrag {
    &mut host.drag
}

fn view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = tokens(host.brand, false);
    let shut = SideWant {
        open: false,
        width: 280.0,
    };
    let open = SideWant {
        open: true,
        width: 480.0,
    };
    let c = Columns {
        locale: Locale::En,
        fit: fit(WIDTH, shut, open, Side::Pane),
        drag: host.drag,
        reduced: true,
    };
    let stop = el()
        .key("in-pane")
        .role("button")
        .label("in-pane")
        .focusable(true)
        .size(t.layout.min_hit_target, t.layout.min_hit_target);
    let pane = col()
        .key("pane-region")
        .role("region")
        .label("pane-region")
        .focusable(true)
        .w_full()
        .h_full()
        .child(stop);
    let events = ColumnEvents { send: apply, drag };
    columns(t, &c, [col(), col().key("chat-body"), pane], events)
}

fn start() -> Runtime<Host> {
    let host = Host {
        brand: BRAND,
        drag: ColumnDrag::default(),
    };
    let mut rt = Runtime::new(host, view, (WIDTH, 800.0), Env::new(false, 1.5));
    rt.frame(0.0);
    rt.settle_all();
    rt
}

fn left(rt: &Runtime<Host>) -> [f32; 3] {
    [
        find(rt, "column-pane").rect[0],
        find(rt, "pane-region").rect[0],
        find(rt, "in-pane").rect[0],
    ]
}

#[test]
fn focus_in_the_pane_or_on_its_divider_moves_none_of_its_content() {
    let rest = left(&start());
    for key in STOPS {
        let mut rt = start();
        let to = key.to_owned();
        rt.update(move |_, tx| tx.focus(to, true));
        rt.frame(0.0);
        rt.settle_all();
        let now = left(&rt);
        for (a, b) in rest.iter().zip(now) {
            assert!(
                (a - b).abs() < 0.01,
                "focus on {key}: {rest:?} became {now:?}"
            );
        }
    }
}
