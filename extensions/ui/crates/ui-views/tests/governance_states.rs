// The governance detail in each state at every size, brand and scheme, and
// the live line in every sync state: labelled, in reading order, with the
// skeleton at the content's row height and a refusal that says the rule,
// its scope and how to ask.

use systemprompt_screens::config::{Action, Rule};
use systemprompt_screens::destinations::{DestinationAdmission, NotAdmittedReason};
use systemprompt_screens::governance::{Ago, Fix, SyncFailure, SyncLine};
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit};
use systemprompt_ui_views::components::{contrast, skeleton};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::governance::{
    GOVERNANCE_KEY, GovernanceHost, GovernanceIntent, LIVE_LINE_KEY, PageLoad, PolicyRefusal,
    PolicySource, governance_centre, two_line_height,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::governance_host::{GovernanceApp, detail, line, view};
use crate::views_support::{
    BRAND, REGULAR, assert_state, assert_still, find, has, matrix, read, run, sizes, tokens,
};

fn loads() -> Vec<PageLoad> {
    vec![
        PageLoad::Loading,
        PageLoad::Ready,
        PageLoad::Offline,
        PageLoad::Stale {
            since: Ago::Minutes(5),
            cause: "The instance could not be reached.".to_owned(),
        },
        PageLoad::Failed {
            cause: "The audit log did not answer".to_owned(),
        },
        PageLoad::Refused(PolicyRefusal {
            rule: Rule::new("audit", "*", Action::Deny),
            source: PolicySource::Organisation,
            scope: "the audit log of every session".to_owned(),
        }),
    ]
}

#[test]
fn every_state_draws_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for load in loads() {
                let mut app = GovernanceApp::new(brand, dark, size);
                app.detail = detail(load.clone());
                let rt = run(app, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert_eq!(find(&rt, GOVERNANCE_KEY).role, "region");
                assert_eq!(find(&rt, LIVE_LINE_KEY).role, "status");
                match load {
                    PageLoad::Loading => assert_eq!(find(&rt, "rules-loading").role, "status"),
                    PageLoad::Ready | PageLoad::Offline | PageLoad::Empty => {
                        assert!(has(&rt, "decision-d2-ask"));
                    },
                    PageLoad::Stale { .. } => {
                        assert!(has(&rt, "governance-stale"));
                        assert!(has(&rt, "decision-d2-ask"));
                    },
                    PageLoad::Failed { .. } => assert!(has(&rt, "governance-retry")),
                    PageLoad::Refused(_) => assert!(has(&rt, "governance-ask")),
                }
            }
        }
    }
}

#[test]
fn loading_rows_stand_where_the_rules_land() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            let t = tokens(brand, dark);
            let mut app = GovernanceApp::new(brand, dark, size);
            app.detail = detail(PageLoad::Loading);
            let loading = run(app, view, window, dark);
            let ready = run(GovernanceApp::new(brand, dark, size), view, window, dark);
            let skeleton = find(&loading, "rules-loading-row-0").rect;
            let rule = find(&ready, "rule-a1").rect;
            assert!(
                (skeleton[1] - rule[1]).abs() < 0.5,
                "the first rule lands on its placeholder"
            );
            assert!((skeleton[3] - two_line_height(t, size)).abs() < 0.5);
            assert!((rule[3] - two_line_height(t, size)).abs() < 0.5);
        }
    }
}

#[test]
fn a_denial_names_its_rule_and_scope_and_asks_for_access() {
    let mut rt = run(
        GovernanceApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    let row = find(&rt, "decision-d2");
    let why = row.description.unwrap_or_default();
    assert!(
        why.contains("rm -rf *") && why.contains("organisation policy"),
        "{why}"
    );
    Run::tap(&mut rt, "decision-d2-ask");
    rt.frame(0.0);
    assert!(read(&mut rt, |a| a.intents.contains(
        &GovernanceIntent::AskForAccess(RowRef("d2".to_owned()))
    )));
}

#[test]
fn a_decision_row_asks_to_open_that_decision() {
    let mut rt = run(
        GovernanceApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    Run::tap(&mut rt, "decision-d2-head");
    rt.frame(0.0);
    assert!(read(&mut rt, |a| a.intents.contains(
        &GovernanceIntent::OpenDecision(RowRef("d2".to_owned()))
    )));
}

#[test]
fn the_live_line_says_every_sync_state_and_offers_the_fix() {
    let states = [
        SyncLine::SignedOut,
        SyncLine::Inactive,
        SyncLine::NoSync,
        SyncLine::Waiting,
        SyncLine::Syncing,
        SyncLine::Synced { ago: Ago::Hours(2) },
        SyncLine::Failed {
            kind: SyncFailure::Refused,
            ago: Ago::JustNow,
        },
    ];
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for sync in states {
                let mut app = GovernanceApp::new(brand, dark, size);
                app.line_only = true;
                app.detail.line = line(sync);
                let rt = run(app, view, window, dark);
                assert_state(&rt, size);
                let label = find(&rt, LIVE_LINE_KEY).label.unwrap_or_default();
                assert!(label.contains("Production"), "{label}");
                assert_eq!(
                    has(&rt, "governance-fix"),
                    sync.failure().is_some(),
                    "{sync:?}"
                );
            }
        }
    }
    let mut app = GovernanceApp::new(BRAND, false, SizeClass::Regular);
    app.line_only = true;
    app.detail.line = line(SyncLine::Failed {
        kind: SyncFailure::Refused,
        ago: Ago::JustNow,
    });
    let mut rt = run(app, view, REGULAR, false);
    let label = find(&rt, LIVE_LINE_KEY).label.unwrap_or_default();
    assert!(
        label.contains("refused the sign-in"),
        "the cause is in the label: {label}"
    );
    Run::tap(&mut rt, "governance-fix");
    rt.frame(0.0);
    assert!(read(&mut rt, |a| a
        .intents
        .contains(&GovernanceIntent::FixSync(Fix::SignIn))));
}

#[test]
fn the_line_draws_the_instance_and_sync_and_labels_the_rest() {
    for (size, window) in sizes() {
        let mut app = GovernanceApp::new(BRAND, false, size);
        app.line_only = true;
        let rt = run(app, view, window, false);
        let label = find(&rt, LIVE_LINE_KEY).label.unwrap_or_default();
        for words in [
            "Organisation policy",
            "Engineering role",
            "bash denied",
            "Synced",
        ] {
            assert!(label.contains(words), "{size:?}: {label}");
        }
        let line = find(&rt, LIVE_LINE_KEY).rect;
        assert!(
            line[3] <= two_line_height(tokens(BRAND, false), size),
            "one line"
        );
        assert!(
            !has(&rt, "governance-policy") && !has(&rt, "governance-last"),
            "policy, scope and the last decision stay out of the chrome: {size:?}"
        );
        assert!(has(&rt, "governance-instance") && has(&rt, "governance-sync"));
    }
}

#[test]
fn a_denial_is_said_in_plain_words() {
    let rt = run(
        GovernanceApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    let why = find(&rt, "decision-d2").description.unwrap_or_default();
    assert!(!why.contains("Denied by the rule"), "{why}");
    assert!(why.starts_with("A rule in"), "{why}");
}

#[test]
fn action_chips_hold_their_label_inside_the_pill() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            let rt = run(GovernanceApp::new(brand, dark, size), view, window, dark);
            for key in ["rule-a1-action", "rule-a2-action", "decision-d2-action"] {
                let chip = find(&rt, key);
                let label = rt
                    .elements()
                    .into_iter()
                    .filter(|e| {
                        e.text.is_some() && e.path.starts_with(&chip.path) && e.path != chip.path
                    })
                    .map(|e| e.rect)
                    .next()
                    .unwrap_or_else(|| panic!("{key} has no label"));
                assert!(
                    label[0] > chip.rect[0] + 0.5,
                    "{key}: label touches the leading edge"
                );
                assert!(
                    label[0] + label[2] < chip.rect[0] + chip.rect[2] - 0.5,
                    "{key}: label touches the trailing edge"
                );
            }
        }
    }
}

#[test]
fn placeholders_stand_off_the_surfaces_they_sit_on() {
    for (brand, dark) in matrix() {
        let t = tokens(brand, dark);
        for surface in [t.kit.c.surface_raised, t.kit.c.layer_01] {
            let ratio = contrast::ratio(skeleton::fill_on(t, surface), surface);
            assert!(ratio >= 1.15, "{brand:?} dark={dark}: {ratio}");
        }
    }
}

#[test]
fn an_unadmitted_instance_says_why_in_one_line() {
    for (size, window) in sizes() {
        let mut app = GovernanceApp::new(BRAND, false, size);
        app.detail.admission =
            DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted);
        let rt = run(app, view, window, false);
        let line = find(&rt, "governance-not-admitted");
        assert!(
            line.label
                .unwrap_or_default()
                .contains("no governance extension"),
            "{size:?}"
        );
        assert!(!has(&rt, "governance-rules") && !has(&rt, "governance-decisions"));
    }
}

// The detail's section headings and its rows start at one inset, so a
// heading, a rule's chip and a decision's chip line up in the pane.
#[test]
fn headings_and_rows_share_the_panes_inset() {
    for (size, window) in sizes() {
        let rt = run(GovernanceApp::new(BRAND, false, size), view, window, false);
        let header = find(&rt, "governance-rules-title");
        let title = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("title") && e.path.starts_with(&header.path))
            .unwrap_or_else(|| panic!("{size:?}: the rules heading has no title"));
        for key in ["rule-a1-action", "decision-d2-action"] {
            let chip = find(&rt, key);
            assert!(
                (chip.rect[0] - title.rect[0]).abs() < 0.5,
                "{size:?}: {key} starts at {} but the heading at {}",
                chip.rect[0],
                title.rect[0]
            );
        }
    }
}

struct Centre {
    app: GovernanceApp,
    search: TextEdit,
}

fn centre_view(s: &Centre, _: &mut Cx<Centre>) -> El {
    let host = GovernanceHost {
        search: |s: &mut Centre| &mut s.search,
        send: |s: &mut Centre, intent| s.app.intents.push(intent),
    };
    governance_centre(s.app.tokens(), &s.app.detail, &s.search, host, s.app.size)
}

#[test]
fn the_centre_columns_start_under_one_header_row() {
    for (size, window) in [
        (SizeClass::Regular, REGULAR),
        (SizeClass::Wide, crate::views_support::WIDE),
    ] {
        let state = Centre {
            app: GovernanceApp::new(BRAND, false, size),
            search: TextEdit::default(),
        };
        let rt = run(state, centre_view, window, false);
        let rules = find(&rt, "governance-rules-title").rect;
        let decisions = find(&rt, "governance-decisions-title").rect;
        assert!(
            (rules[1] - decisions[1]).abs() < 0.5,
            "{size:?}: {rules:?} {decisions:?}"
        );
        assert!(
            (rules[3] - decisions[3]).abs() < 0.5,
            "{size:?}: header heights differ"
        );
        let search = find(&rt, "governance-search").rect;
        assert!(
            search[1] + search[3] <= decisions[1],
            "{size:?}: the toolbar's search stands over both columns"
        );
    }
}

#[test]
fn the_centre_is_a_page_with_a_toolbar_and_a_ruled_table() {
    for (size, window) in [
        (SizeClass::Regular, REGULAR),
        (SizeClass::Wide, crate::views_support::WIDE),
    ] {
        let state = Centre {
            app: GovernanceApp::new(BRAND, false, size),
            search: TextEdit::default(),
        };
        let rt = run(state, centre_view, window, false);
        assert_eq!(find(&rt, GOVERNANCE_KEY).role, "main");
        assert_eq!(find(&rt, "governance-find").role, "toolbar");
        assert!(has(&rt, "governance-filter-denied"));
        let page = find(&rt, GOVERNANCE_KEY).rect;
        let column = find(&rt, &format!("{GOVERNANCE_KEY}-column")).rect;
        assert!(
            column[0] - page[0] < page[2] / 4.0,
            "{size:?}: the page column starts at the leading edge"
        );
        let head = find(&rt, "governance-table-head").rect;
        for key in ["outcome", "call", "rule", "when"] {
            let col = find(&rt, &format!("governance-col-{key}"));
            assert_eq!(col.role, "columnheader");
            assert!(
                (col.rect[1] + col.rect[3] / 2.0 - (head[1] + head[3] / 2.0)).abs() < 0.5,
                "{size:?}: {key} heading is centred in the header row"
            );
        }
        assert!(has(&rt, "governance-decisions-card"));
    }
}
