// The look of artifacts on the phone at Compact: an inline table, the
// reference card, the approval sheet and the header count, in both schemes.
// Each frame keeps its controls labelled and at the touch target, and the
// reference card is never an empty box. The contrast walk over these scenes
// is `look_tests`' once they are listed in `scenes::ALL`.

use systemprompt_ui_views::docks::{artifact_action_allow_key, artifact_action_deny_key};
use systemprompt_ui_views::inline_artifact::{ARTIFACTS_COUNT_KEY, block_key};

use crate::artifact_scene::{asking_scene, reference_scene, table_scene};
use crate::support::{COMPACT, assert_labelled, assert_touch, has, run, settle, words};

#[test]
fn an_inline_table_draws_at_compact_with_its_count_in_both_schemes() {
    for dark in [false, true] {
        let mut rt = run(table_scene(), COMPACT, dark);
        settle(&mut rt);
        assert!(has(&rt, &block_key("t1")), "dark={dark}");
        assert!(has(&rt, ARTIFACTS_COUNT_KEY), "dark={dark}");
        assert_labelled(&rt);
        assert_touch(&rt);
    }
}

#[test]
fn the_reference_card_is_never_an_empty_box_in_either_scheme() {
    for dark in [false, true] {
        let mut rt = run(reference_scene(), COMPACT, dark);
        settle(&mut rt);
        let said = words(&rt);
        assert!(said.contains("Draft plan"), "{said}");
        assert!(said.contains("computer"), "{said}");
        assert_labelled(&rt);
        assert_touch(&rt);
    }
}

#[test]
fn the_approval_sheet_draws_both_buttons_labelled_and_touchable() {
    for dark in [false, true] {
        let state = asking_scene();
        let call = state
            .artifacts
            .asking
            .as_ref()
            .map(|pending| pending.call.clone())
            .expect("an action waiting");
        let mut rt = run(state, COMPACT, dark);
        settle(&mut rt);
        assert!(has(&rt, &artifact_action_deny_key(&call)), "dark={dark}");
        assert!(has(&rt, &artifact_action_allow_key(&call)), "dark={dark}");
        assert_labelled(&rt);
        assert_touch(&rt);
    }
}
