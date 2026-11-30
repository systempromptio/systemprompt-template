// The sidebar's tree: day groups, rows and their states, the empty states
// and the collapsed column.

use systemprompt_screens::sidebar::EmptyList;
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
        // A tint of the accent over the panel, not a solid block that reads
        // as an error in the dark scheme.
        assert_eq!(row.fill, t.colors.interaction_selected);
        assert!(row.fill.a < 0.5, "a solid selection fill");
        assert_ne!(row.fill, t.colors.accent_subtle);
        let rule = at(&rt, &format!("{key}/selected-rule"));
        assert!((width(&rule) - t.icons.stroke).abs() < 0.5);
        // The rule is the active edge colour, so the one accent fill on the
        // screen stays the primary action's.
        assert_eq!(rule.fill, t.kit.c.border_active);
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

// The head: the mark at the leading inset, the product name beside it, the
// toggle at the trailing edge, and no Sessions label over the day labels.
#[test]
fn the_head_is_the_mark_the_name_and_the_toggle() {
    for size in [SizeClass::Compact, SizeClass::Regular] {
        let mut host = Host::new(BRAND, false);
        host.size = size;
        let inset = host.tokens().layout.space.sm;
        let controls = host.tokens().layout.row_tall;
        let trailing = host.tokens().layout.space.xs;
        let rt = run(
            host,
            sidebar_view,
            if size.is_compact() { PHONE } else { DESKTOP },
        );
        let mark = find(&rt, "brand-mark");
        let expected = if size.is_compact() {
            inset
        } else {
            controls + inset
        };
        assert!(
            (mark.rect[0] - expected).abs() < 0.5,
            "mark at {:?}",
            mark.rect
        );
        let name = find(&rt, "product-name");
        assert!(name.rect[0] > mark.rect[0] + width(&mark) - 0.5);
        assert_eq!(name.text.as_deref(), Some("systemprompt"));
        let side = find(&rt, "sidebar-top");
        let toggle = find(
            &rt,
            if size.is_compact() {
                "close-drawer"
            } else {
                "toggle-sidebar"
            },
        );
        let gap = side.rect[0] + width(&side) - (toggle.rect[0] + width(&toggle));
        assert!(gap.abs() <= trailing + 0.5, "toggle {gap} from the edge");
        assert!(!has(&rt, "sessions-heading"));
        assert_eq!(
            find(&rt, "session-list").label.as_deref(),
            Some("Session list")
        );
    }
}

// New session is the primary at the theme's control height; its keys are
// in its tooltip, never drawn inside it.
#[test]
fn new_session_is_control_height_with_its_keys_in_the_tooltip() {
    use systemprompt_ui_views::components::theme::rune_kit::{ButtonMetrics, ControlSize};
    for (brand, dark) in matrix() {
        let host = Host::new(brand, dark);
        let kit = &host.tokens().kit;
        let control = kit
            .metrics
            .button
            .unwrap_or_else(|| ButtonMetrics::kit(kit))
            .get(ControlSize::Regular)
            .height;
        let rt = run(host, sidebar_view, DESKTOP);
        let button = find(&rt, "new-session");
        assert!((height(&button) - control).abs() < 0.5, "{:?}", button.rect);
        assert!(!has(&rt, "new-session-keys"));
        assert!(
            button
                .help
                .as_deref()
                .is_some_and(|h| h.contains("New session"))
        );
        let mut host = Host::new(brand, dark);
        host.size = SizeClass::Compact;
        let rt = run(host, sidebar_view, PHONE);
        assert!(!has(&rt, "new-session-keys"));
    }
}

// A running session shows a pulsing dot labelled Running, which holds still
// under reduced motion.
#[test]
fn running_is_a_pulsing_dot_that_stops_under_reduced_motion() {
    use systemprompt_ui_views::components::theme::rune::Env;
    let host = Host::new(BRAND, false);
    let side = host.tokens().layout.space.sm;
    let rt = run(host, sidebar_view, DESKTOP);
    let dot = find(&rt, "running");
    assert_eq!(dot.role, "status");
    assert_eq!(dot.label.as_deref(), Some("Running"));
    assert!(width(&dot) <= side + 0.5 && dot.loop_phase.is_some() && dot.moving);
    let mut rt = Runtime::new(
        Host::new(BRAND, false),
        sidebar_view,
        DESKTOP,
        Env::new(false, 2.0),
    );
    rt.set_system_reduced_motion(true);
    rt.frame(0.0);
    rt.frame(0.5);
    assert!(!find(&rt, "running").moving, "the pulse holds still");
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
    let list = find(&rt, "session-list");
    let foot = find(&rt, "sidebar-foot");
    assert!(list.rect[1] + height(&list) <= foot.rect[1] + 0.5);
    assert!(list.scroll_axes[1], "the list scrolls");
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
