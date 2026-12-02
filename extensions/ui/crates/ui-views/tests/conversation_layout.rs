// The conversation inside the real frame: one reading column the frame owns,
// which the transcript and the composer fill to the same two edges at every
// size; the last row clear of the dock; the empty session as the frame's
// home; the session header on one line; the composer's action row on one
// line at control height; and Send's disabled skin.

use systemprompt_ui_views::components::environment::{self, Environment};
use systemprompt_ui_views::components::text_field;
use systemprompt_ui_views::components::theme::rune::{ElementInfo, Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::composer::{HALO_KEY, INPUT_KEY, MARK_KEY};
use systemprompt_ui_views::frame::{COMFORTABLE_COLUMN, SizeClass, TimelineWidth};

use crate::conv::{BRAND, DESKTOP, PHONE, SessionHost, WIDE, find, has, matrix, run_at};

const EPS: f32 = 0.5;

fn edges(e: &ElementInfo) -> (f32, f32) {
    (e.rect[0], e.rect[0] + e.rect[2])
}

fn bottom(e: &ElementInfo) -> f32 {
    e.rect[1] + e.rect[3]
}

fn centre_y(e: &ElementInfo) -> f32 {
    e.rect[1] + e.rect[3] / 2.0
}

// The rows the list has mounted, each the direct child of the rows column.
fn rows(rt: &Runtime<SessionHost>) -> Vec<ElementInfo> {
    rt.elements()
        .into_iter()
        .filter(|e| {
            !e.exiting
                && e.path
                    .split_once("transcript-rows/")
                    .is_some_and(|(_, rest)| !rest.contains('/'))
        })
        .collect()
}

#[test]
fn transcript_and_composer_share_both_edges_at_every_size() {
    for (brand, dark, size) in matrix() {
        let rt = run_at(SessionHost::sized(brand, dark, size), size);
        let list = edges(&find(&rt, "transcript-rows"));
        let dock = edges(&find(&rt, "composer-surface"));
        assert!(
            (list.0 - dock.0).abs() < EPS && (list.1 - dock.1).abs() < EPS,
            "{brand:?} {dark} {size:?}: list {list:?}, composer {dock:?}"
        );
        for row in rows(&rt) {
            let r = edges(&row);
            assert!(
                (r.0 - list.0).abs() < EPS && (r.1 - list.1).abs() < EPS,
                "{size:?}: row {:?} at {r:?}, list {list:?}",
                row.key
            );
        }
    }
}

#[test]
fn the_frame_owns_the_one_measure() {
    let rt = run_at(SessionHost::sized(BRAND, false, WIDE), WIDE);
    let reading = find(&rt, "reading");
    let list = find(&rt, "transcript-rows");
    assert!(
        (list.rect[2] - reading.rect[2]).abs() < EPS,
        "the list {} is narrower than the frame's column {}",
        list.rect[2],
        reading.rect[2]
    );
    assert!(
        (reading.rect[2] - TimelineWidth::default().column()).abs() < EPS,
        "the column is the comfortable width, not {}",
        reading.rect[2]
    );
    let host = SessionHost::sized(BRAND, false, PHONE);
    let gutter = host.tokens().layout.space.md;
    let rt = run_at(host, PHONE);
    let list = find(&rt, "transcript-rows");
    assert!(
        (list.rect[2] - 2.0f32.mul_add(-gutter, PHONE.0)).abs() < EPS,
        "compact list {} wide",
        list.rect[2]
    );
}

#[test]
fn the_last_row_is_never_under_the_composer() {
    for (brand, dark, size) in matrix() {
        let host = SessionHost::sized(brand, dark, size);
        let step = host.tokens().layout.space.md;
        let rt = run_at(host, size);
        let top = find(&rt, "composer-surface").rect[1];
        let last = rows(&rt).iter().map(bottom).fold(f32::MIN, f32::max);
        assert!(
            last + step <= top + EPS,
            "{size:?}: the last row ends at {last}, the composer starts at {top}"
        );
        let first = rows(&rt).iter().map(|e| e.rect[1]).fold(f32::MAX, f32::min);
        let viewport = find(&rt, "transcript-rows");
        assert!(first >= viewport.rect[1] + step - EPS);
    }
}

#[test]
fn the_empty_session_is_the_frames_home() {
    for (brand, dark, size) in matrix() {
        let mut host = SessionHost::sized(brand, dark, size);
        host.empty = true;
        let t = host.tokens();
        let rt = run_at(host, size);
        let compact = SizeClass::from_width(size.0).is_compact();
        // A phone greets in one line; a desktop's wordmark stands in for it.
        assert_eq!(has(&rt, "greeting"), compact, "{size:?}: greeting");
        if compact {
            let greeting = find(&rt, "greeting");
            assert_eq!(greeting.role, "heading");
            assert!(
                greeting.text_style.unwrap().size <= t.headings.heading.size + 0.01,
                "no oversized heading in the app"
            );
        }
        let surface = find(&rt, "composer-surface");
        assert!(surface.path.contains("/reading/"), "{}", surface.path);
        assert!(!has(&rt, "composer-dock"), "one composer, centred");
        assert!(has(&rt, "suggestions"));
        let reading = find(&rt, "reading");
        let middle = reading.rect[1] + reading.rect[3] / 2.0;
        let body = find(&rt, "empty-session");
        assert!(
            (centre_y(&body) - middle).abs() < reading.rect[3] / 6.0,
            "{size:?}: the empty session is not centred"
        );
        for key in [
            MARK_KEY,
            HALO_KEY,
            "watermark",
            "empty-project",
            "empty-branch",
        ] {
            assert_eq!(has(&rt, key), !compact, "{size:?}: {key}");
        }
        assert!(
            !has(&rt, "empty-hint"),
            "{size:?}: a foot line under the context row"
        );
        if !compact {
            // The glow lights the mark and stays near it: no wider than the
            // reading column, so it is never a wash across the page.
            let (halo, reading) = (find(&rt, HALO_KEY), find(&rt, "reading"));
            assert!(
                halo.rect[2] <= reading.rect[2] + EPS,
                "{size:?}: the glow is {} wide in a column of {}",
                halo.rect[2],
                reading.rect[2]
            );
            assert!(
                rt.elements()
                    .iter()
                    .all(|e| e.exiting || e.loop_phase.is_none()),
                "{size:?}: something loops with effects off"
            );
            assert!(!has(&rt, "empty-agent"), "no agent known, no agent chip");
        }
    }
}

fn looping(rt: &Runtime<SessionHost>) -> Vec<String> {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting && e.loop_phase.is_some())
        .filter_map(|e| e.key)
        .collect()
}

#[test]
fn where_effects_run_the_home_page_still_holds_nothing_that_loops() {
    environment::set(Environment {
        material: false,
        translucent: true,
        effects: true,
        reduced_motion: false,
    });
    let mut host = SessionHost::sized(BRAND, false, DESKTOP);
    host.empty = true;
    let rt = run_at(host, DESKTOP);
    environment::set(Environment::default());
    assert!(has(&rt, HALO_KEY), "the glow behind the mark");
    assert!(looping(&rt).is_empty(), "{:?} loops on Home", looping(&rt));
}

#[test]
fn the_session_header_is_one_line_at_every_size() {
    for (brand, dark, size) in matrix() {
        let host = SessionHost::sized(brand, dark, size);
        let key = format!("header-title-{}", host.session.as_ref());
        let rt = run_at(host, size);
        let title = find(&rt, &key);
        assert!(!title.text_cut, "{size:?}: a short title is cut");
        if has(&rt, "changes") {
            let changes = find(&rt, "changes");
            assert_eq!(changes.role, "button");
            assert!(changes.focusable);
            assert!(
                (centre_y(&title) - centre_y(&changes)).abs() < 1.0,
                "{size:?}: the title and the changes are on two lines"
            );
        } else {
            assert!(
                SizeClass::from_width(size.0).is_compact(),
                "{size:?}: the changes are missing"
            );
        }
        assert!(
            !has(&rt, "header-model"),
            "{size:?}: the composer names the model"
        );
        assert!(
            (centre_y(&find(&rt, "titlebar")) - centre_y(&title)).abs() < 1.0,
            "{size:?}: the header rides in the one toolbar row"
        );
    }
}

#[test]
fn the_action_row_is_one_line_at_control_height() {
    for (brand, dark, size) in matrix() {
        let host = SessionHost::sized(brand, dark, size);
        let t = host.tokens();
        let compact = host.size.is_compact();
        let rt = run_at(host, size);
        let send = find(&rt, "send");
        let line = centre_y(&send);
        let control = if compact {
            t.layout.min_hit_target.max(crate::conv::TOUCH)
        } else {
            send.rect[3]
        };
        for key in ["attach", "model-chip", "composer-meter"] {
            if key == "composer-meter" && compact {
                assert!(!has(&rt, key), "{size:?}: the figure is whole or absent");
                continue;
            }
            let e = find(&rt, key);
            assert!(
                (centre_y(&e) - line).abs() < 1.0,
                "{size:?}: {key} is off Send's line"
            );
            assert!(
                e.rect[3] <= control + EPS,
                "{size:?}: {key} is {} tall",
                e.rect[3]
            );
        }
        if !compact {
            assert!(
                send.rect[3] < t.layout.row_tall,
                "{size:?}: Send is {} tall, taller than a control",
                send.rect[3]
            );
        }
    }
}

#[test]
fn a_disabled_send_wears_the_quiet_disabled_skin() {
    for (brand, dark, size) in matrix() {
        let host = SessionHost::sized(brand, dark, size);
        let accent = host.tokens().kit.c.bg_accent;
        let rt = run_at(host, size);
        let send = find(&rt, "send");
        assert_ne!(send.fill, accent, "{brand:?} {dark}: a faded brand block");
    }
}

#[test]
fn picking_a_session_in_the_compact_drawer_moves_focus_to_its_composer() {
    let mut host = SessionHost::sized(BRAND, false, PHONE);
    host.drawer.open();
    let key = format!("session-{}", host.session.as_str());
    let mut rt = run_at(host, PHONE);
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    rt.update(move |_, tx| tx.focus(key, true));
    rt.frame(0.0);
    rt.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    let focused = rt
        .elements()
        .into_iter()
        .find(|e| e.focused && !e.exiting)
        .map(|e| e.path);
    assert!(
        focused.as_deref().is_some_and(|p| p.contains(INPUT_KEY)),
        "focus at {focused:?}"
    );
}

// When the action row is tight the token figure and the model name give
// way, so Send stays whole inside the composer (N8).
#[test]
fn send_stays_inside_the_composer_when_the_row_is_tight() {
    for size in [PHONE, (640.0, 768.0)] {
        let rt = run_at(SessionHost::sized(BRAND, false, size), size);
        let surface = find(&rt, "composer-surface");
        let send = find(&rt, "send");
        let right = surface.rect[0] + surface.rect[2];
        let send_end = send.rect[0] + send.rect[2];
        assert!(
            send_end <= right + EPS,
            "{size:?}: Send ends at {send_end}, past {right}"
        );
        if has(&rt, "composer-meter") {
            let meter = find(&rt, "composer-meter");
            assert!(
                meter.rect[0] + meter.rect[2] <= send.rect[0] + EPS,
                "{size:?}: the token figure runs into Send"
            );
        }
    }
}

#[test]
fn the_timeline_widths_are_named_and_comfortable_by_default() {
    assert_eq!(TimelineWidth::default(), TimelineWidth::Comfortable);
    assert!((TimelineWidth::Comfortable.column() - COMFORTABLE_COLUMN).abs() < EPS);
    assert!(TimelineWidth::Focused.column() < TimelineWidth::Comfortable.column());
    assert!(TimelineWidth::Comfortable.column() < TimelineWidth::Wide.column());
}

#[test]
fn the_composer_wears_the_field_edge_at_the_surface_radius() {
    for (brand, dark, size) in matrix() {
        let host = SessionHost::sized(brand, dark, size);
        let t = host.tokens();
        let (radius, edge) = (t.layout.surface_radius, text_field::edge(t));
        let rt = run_at(host, size);
        let surface = find(&rt, "composer-surface");
        assert!(
            (surface.radius - radius).abs() < EPS,
            "{size:?}: {}",
            surface.radius
        );
        assert_eq!(
            surface.border_color,
            Some(edge),
            "{size:?}: the kit field's edge at rest"
        );
    }
}

// A click in the composer focuses its draft and draws no ring around the
// surface; the ring is the keyboard's alone (owner's ruling, N2).
#[test]
fn a_click_in_the_composer_draws_no_ring_around_it() {
    let mut rt = run_at(SessionHost::sized(BRAND, false, DESKTOP), DESKTOP);
    let input = find(&rt, INPUT_KEY);
    let (x, y) = (
        input.rect[0] + input.rect[2] / 2.0,
        input.rect[1] + input.rect[3] / 2.0,
    );
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.focused && e.path.contains(INPUT_KEY)),
        "the click focused the draft"
    );
    assert!(
        rt.elements().iter().all(|e| !e.focus_visible),
        "a click drew a ring"
    );
}
