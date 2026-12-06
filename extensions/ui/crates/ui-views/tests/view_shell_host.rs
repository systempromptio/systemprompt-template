// Scheduled draws its header through the kit's view shell: the title in
// the accent page-title role at every size, New task beside it, and the
// list under it at the full width of the column.

use systemprompt_ui_views::components::drawer::TITLE;
use systemprompt_ui_views::components::typography::TextRole;
use systemprompt_ui_views::scheduled::list::SCHEDULED_LIST_KEY;

use crate::scheduled_list_host::{ScheduledApp, view};
use crate::views_support::{BRAND, find, has, run, sizes, tokens};

#[test]
fn scheduled_draws_its_title_through_the_view_shell() {
    let t = tokens(BRAND, false);
    for (size, window) in sizes() {
        let rt = run(ScheduledApp::new(BRAND, false, size), view, window, false);
        assert!(has(&rt, "scheduled-shell"), "{size:?}");
        let title = find(&rt, &format!("scheduled{TITLE}"));
        assert_eq!(title.role, "heading", "{size:?}");
        assert_eq!(title.text_color, Some(t.kit.c.text_accent), "{size:?}");
        let page = TextRole::PageTitle.style(t, size);
        let style = title
            .text_style
            .unwrap_or_else(|| panic!("the title has no text style at {size:?}"));
        assert!((style.size - page.size).abs() < 0.01, "{size:?}");
        assert!(has(&rt, "scheduled-new"), "{size:?}");
    }
}

#[test]
fn the_scheduled_grid_takes_the_full_width() {
    for (size, window) in sizes() {
        let rt = run(ScheduledApp::new(BRAND, false, size), view, window, false);
        let list = find(&rt, SCHEDULED_LIST_KEY).rect;
        let panel = find(&rt, "scheduled-panel").rect;
        let shell = find(&rt, "scheduled-shell").rect;
        assert!((list[2] - window.0).abs() < 1.0, "{size:?} {list:?}");
        assert!(panel[2] >= shell[2] - 1.0, "{size:?}");
    }
}
