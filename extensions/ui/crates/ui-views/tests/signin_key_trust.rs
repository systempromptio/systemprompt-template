// The key review at Compact and Regular: a first key shows the instance's
// address and its fingerprint grouped in fours, with Trust and Cancel; a
// changed key says so in one sentence and shows the trusted and the offered
// fingerprints, with Trust the new key and Sign out.

use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::signin::{STEP_HEADING, SignInStage};

use crate::signin_host::{SignInHost, view};
use crate::views_support::{BRAND, COMPACT, REGULAR, assert_state, assert_still, find, has, run};

const OLD: &str = "sha256:00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
const NEW: &str = "sha256:ffeeddccbbaa99887766554433221100ffeeddccbbaa99887766554433221100";

fn review(pinned: Option<&str>) -> SignInStage {
    SignInStage::KeyTrust {
        instance: "https://acme.systemprompt.io".to_owned(),
        offered: NEW.to_owned(),
        pinned: pinned.map(ToOwned::to_owned),
    }
}

const fn both_sizes() -> [(SizeClass, (f32, f32)); 2] {
    [(SizeClass::Compact, COMPACT), (SizeClass::Regular, REGULAR)]
}

fn shown(
    rt: &systemprompt_ui_views::components::theme::rune::Runtime<SignInHost>,
    key: &str,
) -> String {
    let el = find(rt, key);
    el.text.or(el.label).unwrap_or_default()
}

#[test]
fn a_first_key_shows_the_address_and_its_grouped_fingerprint() {
    for (size, window) in both_sizes() {
        let mut host = SignInHost::new(BRAND, false, size);
        host.stage = review(None);
        let rt = run(host, view, window, false);
        assert_still(&rt);
        assert_state(&rt, size);
        assert_eq!(find(&rt, STEP_HEADING).role, "heading");
        assert!(
            shown(&rt, "step-body").contains("https://acme.systemprompt.io"),
            "{size:?}"
        );
        assert!(
            shown(&rt, "offered-key").contains("ffee ddcc bbaa 9988"),
            "{size:?}"
        );
        assert!(has(&rt, "trust-key") && has(&rt, "cancel-key"), "{size:?}");
        assert!(
            !has(&rt, "pinned-key") && !has(&rt, "problem") && !has(&rt, "sign-out"),
            "{size:?}"
        );
    }
}

#[test]
fn a_changed_key_says_so_and_shows_both_fingerprints() {
    for (size, window) in both_sizes() {
        let mut host = SignInHost::new(BRAND, false, size);
        host.stage = review(Some(OLD));
        let rt = run(host, view, window, false);
        assert_still(&rt);
        assert_state(&rt, size);
        let alert = find(&rt, "problem");
        assert_eq!(alert.role, "alert", "{size:?}");
        let words = alert.description.unwrap_or_default();
        assert!(
            words.contains("signing key has changed")
                && words.contains("reinstalled")
                && words.contains("intercepting"),
            "{words}"
        );
        assert!(
            shown(&rt, "pinned-key").contains("0011 2233 4455 6677"),
            "{size:?}"
        );
        assert!(
            shown(&rt, "offered-key").contains("ffee ddcc bbaa 9988"),
            "{size:?}"
        );
        assert!(
            has(&rt, "trust-key") && has(&rt, "sign-out") && !has(&rt, "cancel-key"),
            "{size:?}"
        );
        assert!(
            shown(&rt, "trust-key").contains("Trust the new key"),
            "{size:?}"
        );
    }
}
