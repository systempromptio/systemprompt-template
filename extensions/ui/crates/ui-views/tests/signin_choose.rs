// The sign-in refinements DynWork's flow has: a browser wait cancelled
// rather than backed out of, the declined and unloaded-accounts failures,
// the instance chosen after sign-in and the first sync's progress.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::signin::{
    ChoosableInstance, STEP_HEADING, SignInIntent, SignInProblem, SignInStage, signin_bindings_in,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::signin_host::{SignInHost, view};
use crate::views_support::{
    BRAND, REGULAR, assert_state, assert_still, find, has, matrix, run, sizes,
};

fn offered() -> Vec<ChoosableInstance> {
    vec![
        ChoosableInstance {
            id: RowRef("prod".to_owned()),
            name: "Production".to_owned(),
            host: "acme.systemprompt.io".to_owned(),
            skills: 12,
            agents: 1,
            servers: 3,
        },
        ChoosableInstance {
            id: RowRef("lab".to_owned()),
            name: "Lab".to_owned(),
            host: "lab.acme.io".to_owned(),
            skills: 0,
            agents: 2,
            servers: 1,
        },
    ]
}

fn stages() -> Vec<SignInStage> {
    vec![
        SignInStage::Choose {
            instances: offered(),
            selected: Some(RowRef("prod".to_owned())),
        },
        SignInStage::Choose {
            instances: offered(),
            selected: None,
        },
        SignInStage::Choose {
            instances: Vec::new(),
            selected: None,
        },
        SignInStage::Finalizing {
            synced: 0,
            total: 0,
        },
        SignInStage::Finalizing {
            synced: 3,
            total: 7,
        },
        SignInStage::Problem(SignInProblem::Denied),
        SignInStage::Problem(SignInProblem::AccountsUnavailable),
    ]
}

fn drawn(
    stage: SignInStage,
) -> systemprompt_ui_views::components::theme::rune::Runtime<SignInHost> {
    let mut host = SignInHost::new(BRAND, false, SizeClass::Regular);
    host.stage = stage;
    run(host, view, REGULAR, false)
}

#[test]
fn signin_new_steps_draw_labelled_at_every_size_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for stage in stages() {
                let mut host = SignInHost::new(brand, dark, size);
                host.stage = stage.clone();
                let rt = run(host, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert_eq!(find(&rt, STEP_HEADING).level, Some(1), "{stage:?}");
            }
        }
    }
}

#[test]
fn signin_a_browser_wait_is_cancelled_not_backed_out_of() {
    let waiting = drawn(SignInStage::Browser {
        instance: "Production".to_owned(),
        waiting: true,
        code: None,
    });
    assert!(has(&waiting, "cancel") && !has(&waiting, "back"));
    let before = drawn(SignInStage::Browser {
        instance: "Production".to_owned(),
        waiting: false,
        code: None,
    });
    assert!(has(&before, "back") && !has(&before, "cancel"));
}

#[test]
fn signin_unloaded_accounts_offer_only_trying_again() {
    let rt = drawn(SignInStage::Problem(SignInProblem::AccountsUnavailable));
    assert!(has(&rt, "retry") && !has(&rt, "other-instance"));
    assert_eq!(find(&rt, "problem").role, "alert");
}

#[test]
fn signin_a_declined_sign_in_says_where_and_what_next() {
    let rt = drawn(SignInStage::Problem(SignInProblem::Denied));
    let alert = find(&rt, "problem");
    let said = alert.description.unwrap_or_default();
    assert!(said.contains("browser"), "{said}");
    assert!(has(&rt, "retry") && has(&rt, "other-instance"));
}

#[test]
fn signin_choose_lists_each_instance_and_finishes() {
    let rt = drawn(SignInStage::Choose {
        instances: offered(),
        selected: Some(RowRef("prod".to_owned())),
    });
    assert_eq!(find(&rt, "choose-instances").role, "listbox");
    assert!(has(&rt, "choose-prod") && has(&rt, "choose-lab"));
    assert!(has(&rt, "finish") && has(&rt, "back"));
}

#[test]
fn signin_finalizing_counts_what_has_synced() {
    let rt = drawn(SignInStage::Finalizing {
        synced: 3,
        total: 7,
    });
    let status = find(&rt, "finalizing");
    assert_eq!(status.role, "status");
    assert!(status.label.unwrap_or_default().contains("(3/7)"));
}

#[test]
fn signin_cancel_and_finish_have_bindings_in_every_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let table = signin_bindings_in(locale);
        for intent in [SignInIntent::Cancel, SignInIntent::Finish] {
            assert!(
                table.iter().any(|b| b.intent(None) == Some(intent.clone())),
                "{intent:?} in {locale:?}"
            );
        }
    }
}
