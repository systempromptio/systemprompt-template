// The instances views: the page in every state at every size, brand and
// scheme; each status in its row with the action it needs; adding by
// address through every probe state; renaming, removing and reordering; the
// pill and its menu; the lapse banner and the expiry dialog; every intent
// bound in every language; and the page in each language.

use systemprompt_models::session::rules::{Action, Rule};
use systemprompt_models::session::time::Ago;
use systemprompt_ui_views::accounts::{
    ADD_KEY, AccountsIntent as I, AddProbe, EXPIRY_KEY, ExpiryNotice, INSTANCES_KEY,
    InstanceStatus, LAPSE_KEY, LapseCause, PILL_KEY, REMOVE_KEY, RenameProblem, SignInOutcome,
    UrlProblem, accounts_bindings, url_problem,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Runtime, TextEdit};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::governance::{PageLoad, PolicyRefusal, PolicySource};

use crate::accounts_host::{AccountsApp, id, lapse, view};
use crate::views_support::{
    BRAND, REGULAR, TOUCH, assert_focus_in_visual_order, assert_labelled, assert_still, find, has,
    matrix, read, run, sizes,
};

// Why: the kit's drag list draws its move button and the kit's dialog its
// close button and footer actions under a touch target at Compact; those
// are the kit's to raise, so every other button of these views is held to
// the target here.
const DIALOG_ACTIONS: [&str; 6] = [
    "add-cancel",
    "add-connect",
    "expiry-later",
    "expiry-renew",
    "instances-remove-cancel",
    "instances-remove-confirm",
];

fn kit_owned(key: &str) -> bool {
    key == "close" || key.contains("-move-") || DIALOG_ACTIONS.contains(&key)
}

fn assert_state(rt: &Runtime<AccountsApp>, size: SizeClass) {
    assert_labelled(rt);
    assert_focus_in_visual_order(rt);
    if !size.is_compact() {
        return;
    }
    for e in rt.elements() {
        let key = e.key.clone().unwrap_or_default();
        if e.role != "button" || e.rect[3] == 0.0 || kit_owned(&key) {
            continue;
        }
        assert!(e.rect[3] + 0.5 >= TOUCH, "{key} is {} tall", e.rect[3]);
    }
}

fn loads() -> Vec<PageLoad> {
    vec![
        PageLoad::Loading,
        PageLoad::Ready,
        PageLoad::Offline,
        PageLoad::Empty,
        PageLoad::Stale {
            since: Ago::Minutes(5),
            cause: "The instance could not be reached.".to_owned(),
        },
        PageLoad::Failed {
            cause: "The accounts store did not answer".to_owned(),
        },
        PageLoad::Refused(PolicyRefusal {
            rule: Rule::new("instances", "*", Action::Deny),
            source: PolicySource::Organisation,
            scope: "instances on this device".to_owned(),
        }),
    ]
}

fn label(rt: &Runtime<AccountsApp>, key: &str) -> String {
    find(rt, key).label.unwrap_or_default()
}

fn regular() -> AccountsApp {
    AccountsApp::new(BRAND, false, SizeClass::Regular)
}

fn open(app: AccountsApp) -> Runtime<AccountsApp> {
    run(app, view, REGULAR, false)
}

fn tap(rt: &mut Runtime<AccountsApp>, key: &str) {
    Run::tap(rt, key);
    rt.frame(0.0);
}

fn sent(rt: &mut Runtime<AccountsApp>) -> Vec<I> {
    read(rt, |a| a.intents.clone())
}

#[test]
fn accounts_every_state_draws_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for load in loads() {
                let mut app = AccountsApp::new(brand, dark, size);
                app.page.load = load.clone();
                let rt = run(app, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert!(has(&rt, INSTANCES_KEY));
                assert!(has(&rt, PILL_KEY));
                let key = match load {
                    PageLoad::Loading => "instances-loading",
                    PageLoad::Ready => "instance-a",
                    PageLoad::Offline => "instances-offline",
                    PageLoad::Empty => "instances-empty",
                    PageLoad::Stale { .. } => "instances-stale",
                    PageLoad::Failed { .. } => "instances-failed",
                    PageLoad::Refused(_) => "instances-refused",
                };
                assert!(has(&rt, key), "{key} missing for {load:?}");
            }
        }
    }
}

#[test]
fn accounts_each_status_reads_in_its_row_with_the_action_it_needs() {
    let rt = open(regular());
    let dot = |k: &str| label(&rt, &format!("instance-{k}-dot"));
    assert_eq!(dot("a"), "Signed in as ada@example.com");
    assert_eq!(dot("c"), "Your sign-in expired");
    assert!(dot("d").starts_with("Your session expired"));
    assert_eq!(dot("e"), "Can't reach the instance");
    assert!(dot("f").contains("0.80.0") && dot("f").contains("0.86.0"));
    assert_eq!(dot("g"), "Signed out");
    assert!(has(&rt, "instance-a-active"));
    assert!(!has(&rt, "instance-a-action"));
    for k in ["b", "c", "d", "e", "g"] {
        assert!(
            has(&rt, &format!("instance-{k}-action")),
            "{k} offers nothing"
        );
    }
    assert!(!has(&rt, "instance-f-action"));
    assert!(!has(&rt, "instance-h-action"));
}

#[test]
fn accounts_a_press_hands_the_host_its_intent() {
    let mut rt = open(regular());
    tap(&mut rt, "instance-b-action");
    tap(&mut rt, "instance-c-action");
    tap(&mut rt, "instance-e-action");
    tap(&mut rt, "instances-add-open");
    tap(&mut rt, PILL_KEY);
    assert_eq!(
        sent(&mut rt),
        vec![
            I::Activate(id("b")),
            I::SignInAgain(id("c")),
            I::Recheck(id("e")),
            I::OpenAdd,
            I::TogglePill,
        ]
    );
}

#[test]
fn accounts_the_address_is_checked_as_it_is_typed() {
    assert_eq!(url_problem(""), None);
    assert_eq!(url_problem("acme.systemprompt.io"), None);
    assert_eq!(url_problem("https://acme.systemprompt.io/"), None);
    assert_eq!(url_problem("http://localhost:8080"), None);
    assert_eq!(
        url_problem("http://acme.example.com"),
        Some(UrlProblem::Insecure)
    );
    assert_eq!(url_problem("not an address"), Some(UrlProblem::Malformed));
    assert_eq!(
        url_problem("ftp://acme.example.com"),
        Some(UrlProblem::Malformed)
    );
    assert_eq!(url_problem("https://"), Some(UrlProblem::Malformed));
    assert_eq!(url_problem("acme"), Some(UrlProblem::Malformed));
}

#[test]
fn accounts_adding_draws_every_probe_state_at_every_size() {
    let probes = [
        AddProbe::Idle,
        AddProbe::Invalid(UrlProblem::Malformed),
        AddProbe::Invalid(UrlProblem::Known),
        AddProbe::Probing,
        AddProbe::Reachable {
            host: "acme.example.com".to_owned(),
        },
        AddProbe::Unreachable,
        AddProbe::TooOld {
            version: "0.80.0".to_owned(),
            needs: "0.86.0".to_owned(),
        },
        AddProbe::Refused,
        AddProbe::Connecting,
    ];
    for (size, window) in sizes() {
        for probe in &probes {
            let mut app = AccountsApp::new(BRAND, false, size);
            app.page.adding = Some(probe.clone());
            app.edits.url = TextEdit::new("acme.example.com");
            let rt = run(app, view, window, false);
            assert_state(&rt, size);
            assert_eq!(find(&rt, &format!("{ADD_KEY}-dialog")).role, "dialog");
            let line = !matches!(probe, AddProbe::Idle | AddProbe::Invalid(_));
            assert_eq!(has(&rt, "add-probe"), line, "{probe:?}");
        }
    }
    let mut app = regular();
    app.page.adding = Some(AddProbe::Reachable {
        host: "acme.example.com".to_owned(),
    });
    let mut rt = open(app);
    tap(&mut rt, "add-connect");
    tap(&mut rt, "add-cancel");
    assert_eq!(sent(&mut rt), vec![I::Connect, I::CloseAdd]);
}

#[test]
fn accounts_renaming_and_removing_ask_in_place() {
    let mut app = regular();
    app.page.renaming = Some(id("b"));
    app.page.rename_problem = Some(RenameProblem::Taken);
    app.edits.name = TextEdit::new("Instance a");
    let mut rt = open(app);
    assert!(has(&rt, "instance-b-name"));
    tap(&mut rt, "instance-b-rename-save");
    tap(&mut rt, "instance-b-rename-cancel");
    assert_eq!(sent(&mut rt), vec![I::SaveRename, I::CancelRename]);

    let mut app = regular();
    app.page.removing = Some(id("b"));
    let mut rt = open(app);
    let dialog = find(&rt, &format!("{REMOVE_KEY}-dialog"));
    assert_eq!(dialog.role, "dialog");
    assert_eq!(dialog.label.unwrap_or_default(), "Remove Instance b?");
    tap(&mut rt, "instances-remove-confirm");
    assert_eq!(sent(&mut rt), vec![I::ConfirmRemove]);

    let mut app = regular();
    app.page.menu = Some(id("b"));
    let mut rt = open(app);
    tap(&mut rt, "instance-b-rename");
    assert_eq!(sent(&mut rt).first(), Some(&I::StartRename(id("b"))));
}

#[test]
fn accounts_the_pill_names_the_instance_and_switches_from_its_menu() {
    for (size, window) in sizes() {
        let mut app = AccountsApp::new(BRAND, false, size);
        app.pill.open = true;
        let mut rt = run(app, view, window, false);
        assert_state(&rt, size);
        assert_eq!(label(&rt, PILL_KEY), "Instance Instance a: Connected");
        assert!(has(&rt, "instance-pill-manage"));
        tap(&mut rt, "instance-pill-switch-b");
        assert_eq!(sent(&mut rt), vec![I::Activate(id("b"))]);
    }
    let mut app = regular();
    app.pill.ending_soon = true;
    let rt = open(app);
    assert_eq!(
        label(&rt, PILL_KEY),
        "Instance Instance a: Session ends soon"
    );
    let mut app = regular();
    app.pill.current = None;
    app.pill.others.clear();
    let rt = open(app);
    assert_eq!(label(&rt, PILL_KEY), "Instance No instance: No instance");
}

#[test]
fn accounts_a_lapse_says_why_and_offers_the_way_back() {
    for cause in [
        LapseCause::Expired,
        LapseCause::Revoked,
        LapseCause::Refused,
        LapseCause::SessionEnded,
    ] {
        for (size, window) in sizes() {
            let mut app = AccountsApp::new(BRAND, false, size);
            app.lapse = Some(lapse(cause));
            let rt = run(app, view, window, false);
            assert_state(&rt, size);
            assert_eq!(find(&rt, LAPSE_KEY).role, "region");
            assert!(has(&rt, "lapse-sign-in") && has(&rt, "lapse-switch"));
            assert!(!has(&rt, "lapse-dismiss"));
        }
    }
    let mut app = regular();
    let mut notice = lapse(LapseCause::SessionEnded);
    notice.waiting = true;
    notice.dismissible = true;
    app.lapse = Some(notice);
    let mut rt = open(app);
    assert_eq!(find(&rt, "lapse-waiting").role, "status");
    tap(&mut rt, "lapse-cancel");
    tap(&mut rt, "lapse-switch");
    tap(&mut rt, "lapse-dismiss");
    assert_eq!(
        sent(&mut rt),
        vec![I::CancelSignIn, I::OpenInstances, I::DismissNotice]
    );

    let mut app = regular();
    let mut notice = lapse(LapseCause::Expired);
    notice.outcome = Some(SignInOutcome::Denied);
    app.lapse = Some(notice);
    let mut rt = open(app);
    assert_eq!(find(&rt, "lapse-outcome").role, "alert");
    tap(&mut rt, "lapse-sign-in");
    assert_eq!(sent(&mut rt), vec![I::SignInAgain(id("a"))]);
}

#[test]
fn accounts_the_session_ending_asks_to_renew() {
    for (size, window) in sizes() {
        let mut app = AccountsApp::new(BRAND, false, size);
        app.expiry = Some(ExpiryNotice {
            id: id("a"),
            until: "14:05".to_owned(),
            renewing: false,
            outcome: Some(SignInOutcome::TimedOut),
            locale: Locale::En,
        });
        let mut rt = run(app, view, window, false);
        assert_state(&rt, size);
        let dialog = find(&rt, &format!("{EXPIRY_KEY}-dialog"));
        assert_eq!(dialog.role, "dialog");
        assert!(has(&rt, "expiry-outcome"));
        tap(&mut rt, "expiry-renew");
        tap(&mut rt, "expiry-later");
        assert_eq!(sent(&mut rt), vec![I::RenewSession, I::DismissExpiry]);
    }
}

#[test]
fn accounts_a_row_running_an_action_or_a_failed_one_says_so() {
    let mut app = regular();
    app.page.busy = Some(id("b"));
    app.page.failed = Some("The instance did not answer.".to_owned());
    let rt = open(app);
    assert!(!has(&rt, "instance-b-action"));
    assert!(label(&rt, "instances-action-failed").contains("did not answer"));
}

#[test]
fn accounts_every_intent_is_bound_in_every_language() {
    let en = accounts_bindings(Locale::En);
    for locale in [Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(accounts_bindings(locale).len(), en.len());
    }
    let made: Vec<I> = en.iter().filter_map(|b| b.intent(Some(id("b")))).collect();
    for want in [
        I::OpenAdd,
        I::Activate(id("b")),
        I::MoveUp(id("b")),
        I::DismissExpiry,
    ] {
        assert!(made.contains(&want), "{want:?} not bound");
    }
}

#[test]
fn accounts_the_page_speaks_each_language() {
    for (locale, title) in [
        (Locale::En, "Instances"),
        (Locale::Es, "Instancias"),
        (Locale::Fr, "Instances"),
        (Locale::Nl, "Instanties"),
    ] {
        let mut app = regular();
        app.page.locale = locale;
        let rt = open(app);
        assert_eq!(label(&rt, "instances-title"), title);
    }
    let _ = InstanceStatus::default();
}

// Why: adding an instance needs nothing the list holds, so Add stays live
// while the list loads, and the skeleton stands in the list's own card.
#[test]
fn instances_can_be_added_while_the_list_loads() {
    let mut app = regular();
    app.page.load = PageLoad::Loading;
    let mut rt = open(app);
    assert!(has(&rt, "group-instances"));
    assert!(has(&rt, "instances-loading"));
    tap(&mut rt, "instances-add-open");
    assert_eq!(sent(&mut rt), vec![I::OpenAdd]);
}

#[test]
fn instances_sit_on_the_page_scaffold_with_add_as_its_one_action() {
    let rt = open(regular());
    for key in [
        "instances-title",
        "instances-description",
        "instances-actions",
        "instances-add-open",
        "group-instances",
        "instances-list",
    ] {
        assert!(has(&rt, key), "{key}");
    }
}
