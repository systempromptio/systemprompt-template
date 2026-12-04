// The sidebar at a short window: the session list keeps three whole rows,
// and when the window cannot hold the top block, those rows and the foot,
// the middle scrolls as one region while the foot stays pinned.

use crate::common::{Host, find, height, matrix, run, sidebar_view};

const SHORT_DESKTOP: (f32, f32) = (1000.0, 700.0);
const TOO_SHORT: (f32, f32) = (1000.0, 240.0);
const MIN_WHOLE_ROWS: usize = 3;

fn whole_rows(rt: &systemprompt_ui_views::components::theme::rune::Runtime<Host>) -> usize {
    let list = find(rt, "session-list");
    let (top, bottom) = (list.rect[1], list.rect[1] + height(&list));
    rt.elements()
        .into_iter()
        .filter(|e| {
            e.role == "option"
                && !e.exiting
                && e.rect[1] >= top - 0.5
                && e.rect[1] + height(e) <= bottom + 0.5
        })
        .count()
}

#[test]
fn three_session_rows_fit_whole_at_one_thousand_by_seven_hundred() {
    for (brand, dark) in matrix() {
        let rt = run(
            Host::with_sessions(brand, dark, 24),
            sidebar_view,
            SHORT_DESKTOP,
        );
        let shown = whole_rows(&rt);
        assert!(
            shown >= MIN_WHOLE_ROWS,
            "{} {dark}: only {shown} whole rows inside the list",
            brand.id()
        );
        let foot = find(&rt, "sidebar-foot");
        assert!(foot.rect[1] + height(&foot) <= SHORT_DESKTOP.1 + 0.5);
    }
}

#[test]
fn a_window_too_short_scrolls_the_middle_and_pins_the_foot() {
    for (brand, dark) in matrix() {
        let rt = run(
            Host::with_sessions(brand, dark, 24),
            sidebar_view,
            TOO_SHORT,
        );
        let middle = find(&rt, "sidebar-middle");
        assert!(middle.scroll_axes[1], "the middle region scrolls");
        let slot = find(&rt, "session-slot");
        let foot = find(&rt, "sidebar-foot");
        assert!(
            foot.rect[1] + height(&foot) <= TOO_SHORT.1 + 0.5,
            "the foot is pushed off the window: {:?}",
            foot.rect
        );
        assert!(
            middle.rect[1] + height(&middle) <= foot.rect[1] + 0.5,
            "the middle runs under the foot"
        );
        assert!(
            slot.rect[1] + height(&slot) > middle.rect[1] + height(&middle),
            "the slot keeps its floor and overflows the middle: slot {:?}, middle {:?}",
            slot.rect,
            middle.rect
        );
    }
}
