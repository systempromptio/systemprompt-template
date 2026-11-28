//! The changes panel: how a diff load lands on the diffs already shown.

use systemprompt_harness_views::state::rules::settle_diffs;

#[test]
fn a_failed_diff_refresh_keeps_the_diffs_shown_and_reports_the_failure() {
    let mut shown = vec!["src/lib.rs"];
    assert_eq!(settle_diffs(&mut shown, Err("offline")), Err("offline"));
    assert_eq!(shown, ["src/lib.rs"]);
}

#[test]
fn the_diffs_shown_stay_until_an_answer_replaces_them() {
    let mut shown = vec!["src/lib.rs"];
    assert_eq!(
        settle_diffs::<_, ()>(&mut shown, Ok(vec!["src/main.rs"])),
        Ok(())
    );
    assert_eq!(shown, ["src/main.rs"]);
}
