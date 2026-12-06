// The sidebar's tree: day groups, rows and their states, the empty states
// and the collapsed column.

use systemprompt_ui_screens::sidebar::EmptyList;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::frame::{FrameIntent, SizeClass};

use crate::common::{
    BRAND, DESKTOP, Host, LONG, PHONE, Run, TOUCH, assert_focus_in_visual_order, assert_labelled,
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
        let dense = SizeClass::Regular.row_height(t).min(t.layout.row);
        assert!(
            (height(&row) - dense).abs() < 0.5 && height(&row) <= 32.5,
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
        // The one selection ground every nav list shares, and nothing
        // else: no rule at its edge, no outline.
        assert_eq!(row.fill, t.colors.interaction_selected);
        assert_ne!(row.fill, t.colors.accent_subtle);
        assert!(row.border_color.is_none(), "an outline on the selection");
        assert!(!has(&rt, "selected-rule"));
        assert!(
            (row.radius - t.kit.radius.sm).abs() < 0.5,
            "the control radius"
        );
    }
}

// The selected row carries no dot of its own: the one dot in a row means
// running, in one neutral ink, and never the accent.
#[test]
fn a_dot_in_a_row_only_ever_means_running() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.selected = Some(0);
        let (selected, running) = (row_key(&host, 0), row_key(&host, 1));
        let t = host.tokens();
        let rt = run(host, sidebar_view, DESKTOP);
        assert!(
            !rt.elements()
                .iter()
                .any(|e| e.path.contains(&selected) && e.path.ends_with("running")),
            "a dot on the selected row that is not running"
        );
        let dot = at(&rt, &format!("{running}/running"));
        let neutral = systemprompt_ui_components::indicators::dot_ink(
            t,
            systemprompt_ui_components::feedback::Tone::Neutral,
        );
        assert_eq!(dot.fill, neutral, "the neutral status-dot ink");
        assert!(
            dot.rect[2] <= t.layout.space.sm + 0.5,
            "a dot no wider than the small space step"
        );
        assert!(dot.loop_phase.is_none());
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

// An empty list is one muted line: no icon, no heading, no second button
// beside New session.
#[test]
fn an_empty_list_is_one_muted_line() {
    for (why, key, words) in [
        (EmptyList::Loading, "sessions-loading", "Loading sessions"),
        (EmptyList::NoSessions, "sessions-empty", "No sessions yet"),
        (
            EmptyList::NoMatches,
            "sessions-no-matches",
            "No sessions match",
        ),
    ] {
        for (brand, dark) in matrix() {
            let mut host = Host::new(brand, dark);
            host.empty = Some(why);
            let t = host.tokens();
            let muted = t.kit.c.text_muted;
            let rt = run(host, sidebar_view, DESKTOP);
            let line = find(&rt, key);
            assert_eq!(line.role, "status");
            assert_eq!(line.text.as_deref(), Some(words));
            assert_eq!(line.text_color, Some(muted));
            for gone in ["empty-new-session", "clear-search", "skeleton-row-0"] {
                assert!(!has(&rt, gone), "{gone} beside the empty line");
            }
        }
    }
}

// A closed sidebar's column is not drawn, so nothing in it takes focus.
#[test]
fn collapsed_holds_nothing_focusable() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.open = false;
        let rt = run(host, frame_view, DESKTOP);
        assert!(!has(&rt, "sidebar") && !has(&rt, "column-sidebar"));
        assert!(
            rt.elements()
                .iter()
                .all(|e| !(e.focusable && e.path.contains("sidebar/"))),
            "a closed sidebar holds a tab stop"
        );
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
        let target = host.tokens().layout.min_hit_target.max(TOUCH);
        let rt = run(host, sidebar_view, PHONE);
        let row = find(&rt, &key);
        assert!(height(&row) >= target, "row is {}", height(&row));
        assert!((width(&find(&rt, "sidebar")) - PHONE.0).abs() < 0.5);
        let new = find(&rt, "new-session");
        assert!(width(&new) >= target && height(&new) >= target);
    }
}

// Graphite declares a 24 pt hit target; a compact width still gets 44.
#[test]
fn compact_takes_the_touch_target_over_a_dense_theme() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.size = SizeClass::Compact;
        let key = row_key(&host, 0);
        let rt = run(host, sidebar_view, PHONE);
        assert!(height(&find(&rt, &key)) >= TOUCH - 0.5);
        assert!(height(&find(&rt, "close-drawer")) >= TOUCH - 0.5);
        for e in rt.elements().into_iter().filter(|e| {
            e.key
                .as_deref()
                .is_some_and(|k| k.starts_with("destination-"))
        }) {
            assert!(
                width(&e) >= TOUCH - 0.5 && height(&e) >= TOUCH - 0.5,
                "{:?} is {:?}",
                e.key,
                e.rect
            );
        }
    }
}

// A docked sidebar has no head row: the brand and its toggle are the
// header row's. The compact drawer heads itself with the brand mark and the
// product's name and ends its head with its close at the trailing edge.
#[test]
fn only_the_drawer_has_a_head_row_with_the_brand_and_a_close() {
    let rt = run(Host::new(BRAND, false), sidebar_view, DESKTOP);
    for gone in [
        "sidebar-top",
        "brand-mark",
        "product-name",
        "close-drawer",
        "toggle-sidebar",
    ] {
        assert!(!has(&rt, gone), "{gone} in the desktop sidebar");
    }
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    let inset = host.tokens().layout.space.sm;
    let trailing = host.tokens().layout.space.xs;
    let rt = run(host, sidebar_view, PHONE);
    let mark = find(&rt, "brand-mark");
    assert!(
        (mark.rect[0] - inset).abs() < 0.5,
        "mark at {:?}",
        mark.rect
    );
    let name = find(&rt, "product-name");
    assert!(name.rect[0] > mark.rect[0] + width(&mark) - 0.5);
    assert_eq!(name.text.as_deref(), Some("systemprompt"));
    let side = find(&rt, "sidebar-top");
    let close = find(&rt, "close-drawer");
    let gap = side.rect[0] + width(&side) - (close.rect[0] + width(&close));
    assert!(gap.abs() <= trailing + 0.5, "close {gap} from the edge");
    assert!(!has(&rt, "sessions-heading"));
    assert_eq!(
        find(&rt, "session-list").label.as_deref(),
        Some("Session list")
    );
}

// New session is a row like the sessions under it: the plus glyph and its
// name at the row height, no fill and no outline at rest, the control
// radius, and its keys in its tooltip, never inside it.
#[test]
fn new_session_is_a_compact_row_with_its_keys_in_the_tooltip() {
    for (brand, dark) in matrix() {
        let host = Host::new(brand, dark);
        let t = host.tokens();
        let dense = SizeClass::Regular.row_height(t).min(t.layout.row);
        let rt = run(host, sidebar_view, DESKTOP);
        let button = find(&rt, "new-session");
        assert_eq!(button.role, "button");
        assert!((height(&button) - dense).abs() < 0.5, "{:?}", button.rect);
        assert!(button.fill.a < 0.01, "a filled block at rest");
        assert!(button.border_color.is_none(), "an outline at rest");
        assert!((button.radius - t.kit.radius.sm).abs() < 0.5);
        assert!(!has(&rt, "new-session-keys"));
        assert!(
            button
                .help
                .as_deref()
                .is_some_and(|h| h.contains("New session"))
        );
        let label = at(&rt, "new-session/label");
        assert_eq!(label.text.as_deref(), Some("New session"));
        let mut host = Host::new(brand, dark);
        host.size = SizeClass::Compact;
        let rt = run(host, sidebar_view, PHONE);
        assert!(!has(&rt, "new-session-keys"));
    }
}

// The sync state is said once, by the header row's status control: the
// foot's account row is the instance's control with its name in words, so
// it never reads as a lone icon, and no dot or Retry of its own.
#[test]
fn the_foot_names_the_instance_and_leaves_the_sync_to_the_header() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.sync = crate::common::FAILED;
        let rt = run(host, sidebar_view, DESKTOP);
        let name = find(&rt, "account-name");
        assert_eq!(name.text.as_deref(), Some("Production"));
        assert!(name.path.contains("account"), "{}", name.path);
        for gone in ["sync", "sync-dot", "sync-words", "sync-fix"] {
            assert!(!has(&rt, gone), "the foot draws {gone}");
        }
    }
}

// A running session shows a still dot labelled Running: the open session's
// header carries the window's one running loop, so nothing in the sidebar
// loops.
#[test]
fn running_is_a_still_dot_and_nothing_in_the_sidebar_loops() {
    let host = Host::new(BRAND, false);
    let side = host.tokens().layout.space.sm;
    let mut rt = run(host, sidebar_view, DESKTOP);
    rt.frame(0.5);
    let dot = find(&rt, "running");
    assert_eq!(dot.role, "status");
    assert_eq!(dot.label.as_deref(), Some("Running"));
    assert!(width(&dot) <= side + 0.5 && dot.loop_phase.is_none() && !dot.moving);
    let looping: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| e.loop_phase.is_some() && !e.exiting)
        .map(|e| e.path)
        .collect();
    assert!(looping.is_empty(), "looping in the sidebar: {looping:?}");
}

// At Compact the destinations are one row of icons, what waits named in
// the link rather than drawn as a figure, and
// the list scrolls under the foot rather than being cut by it.
#[test]
fn the_compact_foot_is_one_row_of_icons() {
    let mut host = Host::new(BRAND, false);
    host.size = SizeClass::Compact;
    let rt = run(host, sidebar_view, PHONE);
    let first = find(&rt, "destination-approvals");
    let last = find(&rt, "destination-settings");
    assert!((first.rect[1] - last.rect[1]).abs() < 0.5, "one row");
    assert!(last.rect[0] > first.rect[0]);
    assert_eq!(first.label.as_deref(), Some("Approvals, 3"));
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.path.ends_with("destination-approvals/waiting") && !e.exiting),
        "what waits is a dot on the tile"
    );
    let rows = find(&rt, "session-list");
    let foot = find(&rt, "sidebar-foot");
    assert!(rows.rect[1] + height(&rows) <= foot.rect[1] + 0.5);
    assert!(rows.scroll_axes[1], "the rows scrolls");
}

// The foot is pinned to the bottom whatever the list holds, so nothing moves
// when sessions arrive.
#[test]
fn the_foot_stays_at_the_bottom_in_every_list_state() {
    let foot = |host: Host| find(&run(host, sidebar_view, DESKTOP), "sidebar-foot").rect;
    let rows = foot(Host::new(BRAND, false));
    for why in [
        EmptyList::Loading,
        EmptyList::NoSessions,
        EmptyList::NoMatches,
    ] {
        let mut host = Host::new(BRAND, false);
        host.empty = Some(why);
        let r = foot(host);
        assert!(
            (r[1] - rows[1]).abs() < 0.5,
            "{why:?}: foot at {} not {}",
            r[1],
            rows[1]
        );
    }
    let mut host = Host::new(BRAND, false);
    host.failed = Some("the instance is unreachable".to_owned());
    assert!(
        (foot(host)[1] - rows[1]).abs() < 0.5,
        "a failed list moved the foot"
    );
}

// The sticky day label shares the rows' inset: its fill ends where the
// rows' fills do, inside the sidebar by the rows' inset (the rule at the
// column's trailing edge is the divider's, outside the sidebar).
#[test]
fn the_day_label_ends_at_the_rows_edge_inside_the_sidebar() {
    for (brand, dark) in matrix() {
        let host = Host::new(brand, dark);
        let first = row_key(&host, 0);
        let t = host.tokens();
        let rt = run(host, sidebar_view, DESKTOP);
        let side = find(&rt, "sidebar").rect;
        let label = find(&rt, "day-Today").rect;
        let row = find(&rt, &first).rect;
        let end = |r: [f32; 4]| r[0] + r[2];
        assert!(
            (end(label) - end(row)).abs() < 0.5 && (label[0] - row[0]).abs() < 0.5,
            "the label {label:?} and the row {row:?} share an inset"
        );
        assert!(
            end(label) <= end(side) - t.layout.space.xs + 0.5,
            "the label's fill reaches the sidebar's edge: {label:?} in {side:?}"
        );
    }
}

// A session with no run in flight has no dot, selected or not.
#[test]
fn an_idle_session_draws_no_dot() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.busy = vec![false; host.busy.len()];
        host.selected = Some(1);
        let rt = run(host, sidebar_view, DESKTOP);
        assert!(
            !rt.elements().iter().any(|e| e.path.ends_with("running")),
            "a dot on a session that is not running"
        );
    }
}

// A hairline parts the sessions from the destinations, and the session slot
// ends above it in every list state, so an empty line never sits on the
// first destination however short the window.
#[test]
fn a_hairline_parts_the_sessions_from_the_destinations() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.empty = Some(EmptyList::NoSessions);
        let t = host.tokens();
        let rt = run(host, sidebar_view, DESKTOP);
        let rule = find(&rt, "foot-rule");
        let slot = find(&rt, "session-slot");
        let first = find(&rt, "destination-approvals");
        assert!(slot.rect[1] + height(&slot) <= rule.rect[1] + 0.5);
        assert!(rule.rect[1] + height(&rule) <= first.rect[1] + 0.5);
        assert!(slot.clips, "the slot clips what it cannot hold");
        let line = find(&rt, "sessions-empty");
        assert_eq!(line.role, "status");
        assert_eq!(line.text_color, Some(t.kit.c.text_muted));
    }
}

// A destination with something waiting puts its dot in the rows' trailing
// slot, one icon wide, ending where every row's trailing inset ends.
#[test]
fn waiting_dots_share_one_trailing_column() {
    let host = Host::new(BRAND, false);
    let t = host.tokens();
    let rt = run(host, sidebar_view, DESKTOP);
    let row = find(&rt, "destination-approvals");
    let dot = at(&rt, "destination-approvals/waiting");
    assert!((width(&dot) - t.icons.md).abs() < 0.5, "{:?}", dot.rect);
    let end = row.rect[0] + width(&row) - (dot.rect[0] + width(&dot));
    assert!(
        (end - t.layout.space.xs).abs() < 0.5,
        "dot {end} from the end"
    );
}

#[test]
fn the_busy_mark_is_a_round_still_status_with_nothing_behind_it() {
    let host = Host::new(BRAND, false);
    let busy = format!("{}/running", row_key(&host, 1));
    let rt = run(host, sidebar_view, DESKTOP);
    let mark = at(&rt, &busy);
    assert_eq!(mark.role, "status");
    assert_eq!(mark.label.as_deref(), Some("Running"));
    assert!(
        (width(&mark) - height(&mark)).abs() < 0.5,
        "the mark is round, not a box"
    );
    assert_still(&rt);
}
