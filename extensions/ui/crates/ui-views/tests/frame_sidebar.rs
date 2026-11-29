// The sidebar's tree: day groups, rows and their states, the empty states
// and the collapsed column.

use systemprompt_harness::client::screen::sidebar::EmptyList;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::frame::{FrameIntent, SizeClass};

use crate::common::{
    BRAND, DESKTOP, Host, LONG, PHONE, Run, assert_focus_in_visual_order, assert_labelled,
    assert_still, at, find, frame_view, has, height, matrix, run, sidebar_view, width,
};

fn press(rt: &mut Runtime<Host>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(0.0);
}

fn focused(rt: &Runtime<Host>) -> Option<String> {
    rt.elements()
        .into_iter()
        .find(|e| e.focused && !e.exiting)
        .and_then(|e| e.key)
}

fn row_key(host: &Host, i: usize) -> String {
    format!("session-{}", host.ids[i].as_str())
}

#[test]
fn rows_are_grouped_by_day_and_dense() {
    for (brand, dark) in matrix() {
        let host = Host::new(brand, dark);
        let keys: Vec<String> = (0..3).map(|i| row_key(&host, i)).collect();
        let t = host.tokens();
        let rt = run(host, sidebar_view, DESKTOP);
        assert_still(&rt);
        assert_labelled(&rt);
        assert_focus_in_visual_order(&rt);
        assert_eq!(find(&rt, "sidebar").role, "navigation");
        assert!(has(&rt, "day-Today") && has(&rt, "day-Yesterday"));
        let row = find(&rt, &keys[0]);
        assert_eq!(row.role, "option");
        assert_eq!(row.label.as_deref(), Some("Fix the login flow"));
        assert!(
            (height(&row) - SizeClass::Regular.row_height(t)).abs() < 0.5,
            "row is {}",
            height(&row)
        );
        assert_eq!(find(&rt, &keys[1]).description.as_deref(), Some("Running"));
        let running = at(&rt, &format!("{}/running", keys[1]));
        assert_eq!(running.label.as_deref(), Some("Running"));
        assert_eq!(running.role, "status");
        assert_eq!(
            find(&rt, &keys[2]).label.as_deref(),
            Some("Untitled session")
        );
        assert_eq!(find(&rt, "expander").expanded, Some(false));
    }
}

#[test]
fn the_selected_row_is_marked() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.selected = Some(1);
        let key = row_key(&host, 1);
        let t = host.tokens();
        let rt = run(host, sidebar_view, DESKTOP);
        let row = find(&rt, &key);
        assert!(row.item_selected);
        assert_eq!(row.fill, t.colors.accent_subtle);
        let rule = at(&rt, &format!("{key}/selected-rule"));
        assert!((width(&rule) - t.icons.stroke).abs() < 0.5);
        assert_eq!(rule.fill, t.kit.c.bg_accent);
    }
}

#[test]
fn leaf_titles_and_day_labels_share_one_inset() {
    for (brand, dark) in matrix() {
        let host = Host::new(brand, dark);
        let keys: Vec<String> = (1..3).map(|i| row_key(&host, i)).collect();
        let rt = run(host, sidebar_view, DESKTOP);
        let edge = at(&rt, "day-Today/label").rect[0];
        for key in &keys {
            let title = at(&rt, &format!("{key}/title-slot/title"));
            assert!(
                (title.rect[0] - edge).abs() < 0.5,
                "{key} starts at {}",
                title.rect[0]
            );
        }
    }
}

#[test]
fn the_disclosure_is_a_small_chevron() {
    let host = Host::new(BRAND, false);
    let t = host.tokens();
    let side = t.icons.md + t.layout.space.xs;
    let rt = run(host, sidebar_view, DESKTOP);
    let expander = find(&rt, "expander");
    assert!((width(&expander) - side).abs() < 0.5 && (height(&expander) - side).abs() < 0.5);
    assert!(!expander.focusable, "Left and Right on the row reach it");
}

#[test]
fn a_full_list_shows_at_least_fourteen_rows() {
    for (brand, dark) in matrix() {
        let host = Host::with_sessions(brand, dark, 24);
        let rt = run(host, frame_view, DESKTOP);
        let list = find(&rt, "session-list");
        let bottom = list.rect[1] + height(&list);
        let shown = rt
            .elements()
            .into_iter()
            .filter(|e| e.role == "option" && !e.exiting && e.rect[1] + height(e) <= bottom + 0.5)
            .count();
        assert!(shown >= 14, "{} {dark}: {shown} rows show", brand.id());
    }
}

#[test]
fn arrows_rove_enter_opens_and_left_right_disclose() {
    let host = Host::new(BRAND, false);
    let (first, second, id) = (row_key(&host, 0), row_key(&host, 1), host.ids[1].clone());
    let parent = host.ids[0].clone();
    let mut rt = run(host, sidebar_view, DESKTOP);
    rt.update(|_, tx| tx.focus(first.clone(), true));
    rt.frame(0.0);
    assert_eq!(focused(&rt).as_deref(), Some(first.as_str()));
    press(&mut rt, Key::Right);
    rt.update(|host, _| assert!(host.expanded));
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some(second.as_str()));
    press(&mut rt, Key::Enter);
    rt.update(|host, _| {
        assert_eq!(
            host.intents,
            [
                FrameIntent::ToggleExpanded(parent.clone()),
                FrameIntent::ToggleExpanded(parent.clone()),
                FrameIntent::SelectSession(id.clone()),
            ]
        );
    });
}

#[test]
fn day_labels_are_sticky_section_headers() {
    let host = Host::with_sessions(BRAND, false, 40);
    let mut rt = run(host, sidebar_view, DESKTOP);
    let list = find(&rt, "session-list");
    let top = list.rect[1];
    rt.wheel_xy(list.rect[0] + 10.0, top + 40.0, 0.0, 200.0);
    rt.frame(0.0);
    let label = find(&rt, "day-Today");
    assert!(
        (label.rect[1] - top).abs() < 1.0,
        "the label holds at the top: {}",
        label.rect[1]
    );
    assert_eq!(label.role, "heading");
}

#[test]
fn pressing_a_row_selects_it() {
    let host = Host::new(BRAND, false);
    let (key, id) = (row_key(&host, 2), host.ids[2].clone());
    let mut rt = run(host, sidebar_view, DESKTOP);
    Run::tap(&mut rt, &key);
    rt.frame(0.0);
    assert!(find(&rt, &key).item_selected);
    rt.update(|host, _| assert_eq!(host.intents, [FrameIntent::SelectSession(id)]));
}

#[test]
fn loading_draws_rows_in_the_final_shape() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.empty = Some(EmptyList::Loading);
        let row = SizeClass::Regular.row_height(host.tokens());
        let rt = run(host, sidebar_view, DESKTOP);
        let loading = find(&rt, "sessions-loading");
        assert_eq!(loading.role, "status");
        assert!((height(&find(&rt, "skeleton-row-0")) - row).abs() < 0.5);
    }
}

#[test]
fn no_sessions_offers_a_new_one() {
    let mut host = Host::new(BRAND, false);
    host.empty = Some(EmptyList::NoSessions);
    let mut rt = run(host, sidebar_view, DESKTOP);
    assert_eq!(
        find(&rt, "sessions-empty").label.as_deref(),
        Some("No sessions yet")
    );
    Run::tap(&mut rt, "empty-new-session");
    rt.frame(0.0);
    rt.update(|host, _| assert_eq!(host.intents, [FrameIntent::NewSession]));
}

#[test]
fn no_matches_offers_to_clear_the_search() {
    let mut host = Host::new(BRAND, true);
    host.empty = Some(EmptyList::NoMatches);
    let rt = run(host, sidebar_view, DESKTOP);
    assert!(has(&rt, "sessions-no-matches"));
    assert!(has(&rt, "clear-search"));
}

#[test]
fn collapsed_holds_nothing_focusable() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.open = false;
        let rt = run(host, sidebar_view, DESKTOP);
        assert_eq!(find(&rt, "sidebar").expanded, Some(false));
        assert!(!has(&rt, "sidebar-body"));
        assert!(rt.elements().iter().all(|e| !e.focusable));
    }
}

#[test]
fn long_titles_truncate() {
    let mut host = Host::new(BRAND, false);
    host.titles[0] = Some(LONG.to_owned());
    let key = row_key(&host, 0);
    let rt = run(host, sidebar_view, DESKTOP);
    let title = at(&rt, &format!("{key}/title-slot/title"));
    assert!(title.text_cut, "a long title should be cut: {title:?}");
}

#[test]
fn compact_rows_meet_the_hit_target() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.size = SizeClass::Compact;
        let key = row_key(&host, 0);
        let target = host.tokens().layout.min_hit_target;
        let rt = run(host, sidebar_view, PHONE);
        let row = find(&rt, &key);
        assert!(height(&row) >= target, "row is {}", height(&row));
        assert!((width(&find(&rt, "sidebar")) - PHONE.0).abs() < 0.5);
        let new = find(&rt, "new-session");
        assert!(width(&new) >= target && height(&new) >= target);
    }
}
