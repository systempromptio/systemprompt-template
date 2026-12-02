//! Tests for the notification's click route (`DynWork`'s
//! test/routines/main.test.ts: a waiting run's notice opens the run; the
//! runs told while closed come back as one count that only focuses).

use super::*;

fn waiting() -> Notice {
    Notice::Run {
        kind: NoticeKind::Waiting,
        routine: "Digest".to_owned(),
        run_title: "Morning digest".to_owned(),
        target: NoticeTarget::Run {
            backend: "local".to_owned(),
            run: "run_1".to_owned(),
        },
    }
}

#[test]
fn a_waiting_runs_click_brings_the_window_forward_then_opens_the_run() {
    assert_eq!(
        route(&waiting()),
        vec![
            ClickStep::Restore,
            ClickStep::Show,
            ClickStep::Focus,
            ClickStep::OpenRun {
                backend: "local".to_owned(),
                run: "run_1".to_owned()
            },
        ]
    );
}

#[test]
fn the_runs_told_while_closed_are_one_notice_whose_click_only_focuses() {
    let notice = Notice::while_closed(3).expect("three runs");
    assert_eq!(notice, Notice::WhileClosed { count: 3 });
    assert_eq!(notice.target(), NoticeTarget::Window);
    assert_eq!(
        route(&notice),
        vec![ClickStep::Restore, ClickStep::Show, ClickStep::Focus]
    );
}

#[test]
fn no_run_told_while_closed_makes_no_notice() {
    assert_eq!(Notice::while_closed(0), None);
}
