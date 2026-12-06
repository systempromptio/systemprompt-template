// The turn is alive while the agent works: the pending reply and a reply
// with no words yet carry the systemprompt.io mark building in a loop beside
// the word, the reply with no words adds three pulsing dots, a finished
// reply carries a check beside its agent, and the person's bubble has its
// tight trailing bottom corner and DynWork's share of the column.

use systemprompt_ui_views::components::theme::rune::{ElementInfo, Runtime};
use systemprompt_ui_views::transcript::{Reading, set_reading};

use crate::conv::fixture::{self, Reply, text};
use crate::conv::{BRAND, DESKTOP, SessionHost, WIDE, find, has, run_at};

const EPS: f32 = 0.5;
const PIECES: [&str; 3] = [
    "working-mark-tile",
    "working-mark-chevron",
    "working-mark-slash",
];

fn keyed(rt: &Runtime<SessionHost>, key: &str) -> Vec<ElementInfo> {
    rt.elements()
        .into_iter()
        .filter(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .collect()
}

fn loops(rt: &Runtime<SessionHost>, key: &str) -> bool {
    keyed(rt, key).iter().any(|e| e.loop_phase.is_some())
}

fn waiting(busy: bool, reply: Option<Reply>) -> SessionHost {
    let mut c = fixture::convo();
    c.user("Run the whole suite and summarise any failures.", &[]);
    if let Some(reply) = reply {
        c.reply(reply);
    }
    let mut state = c.state();
    state.busy = busy;
    let mut host = SessionHost::new(BRAND, false);
    host.transcript = state;
    host
}

#[test]
fn a_busy_turn_draws_the_building_mark_beside_the_word() {
    let mut rt = run_at(waiting(true, None), DESKTOP);
    rt.frame(0.25);
    let line = find(&rt, "pending-line").rect;
    assert!(has(&rt, "working-mark"), "no building mark while busy");
    let mark = find(&rt, "working-mark").rect;
    assert!(
        mark[1] >= line[1] - EPS && mark[1] + mark[3] <= line[1] + line[3] + EPS,
        "the mark leaves the working line"
    );
    for piece in PIECES {
        assert!(loops(&rt, piece), "{piece} does not loop");
    }
    assert!(
        !has(&rt, "working-dots"),
        "dots before the reply has started"
    );
}

#[test]
fn a_reply_with_no_words_yet_pulses_three_dots() {
    let mut rt = run_at(waiting(true, Some(Reply::live(vec![text("")]))), DESKTOP);
    rt.frame(0.25);
    assert!(has(&rt, "reply-waiting"), "the reply holds no waiting line");
    assert!(has(&rt, "working-mark"));
    for i in 0..3 {
        assert!(loops(&rt, &format!("working-dot-{i}")), "dot {i} is still");
    }
}

#[test]
fn a_finished_reply_carries_the_check_and_no_working_line() {
    set_reading(Reading {
        show_agent: true,
        ..Reading::default()
    });
    let rt = run_at(waiting(false, None), DESKTOP);
    set_reading(Reading::default());
    assert!(!has(&rt, "working-mark"), "an idle turn still builds");
    let checks = keyed(&rt, "reply-done");
    let agents = keyed(&rt, "reply-agent");
    assert!(!checks.is_empty(), "no check on a finished reply");
    assert_eq!(checks.len(), agents.len(), "one check per named reply");
    for (check, agent) in checks.iter().zip(&agents) {
        assert!(check.rect[0] + check.rect[2] <= agent.rect[0] + EPS);
    }
}

#[test]
fn the_persons_bubble_has_a_tight_trailing_bottom_corner_and_its_share() {
    for size in [DESKTOP, WIDE] {
        let host = SessionHost::sized(BRAND, false, size);
        let t = host.tokens();
        let rt = run_at(host, size);
        let list = find(&rt, "transcript-rows").rect;
        let bubbles = keyed(&rt, "bubble");
        assert!(!bubbles.is_empty());
        // Why: Rune's probe reports a box's leading top corner only; the
        // tight trailing bottom one is the control radius, under it.
        assert!(t.layout.control_radius < t.layout.surface_radius);
        for bubble in bubbles {
            assert!((bubble.radius - t.layout.surface_radius).abs() < EPS);
            assert!(
                bubble.rect[2] <= list[2].mul_add(0.78, EPS),
                "{size:?}: wider than 78 percent"
            );
        }
        for reply in keyed(&rt, "reply-agent") {
            assert!(reply.rect[2] <= t.layout.row_tall.mul_add(21.0, EPS));
        }
    }
}
