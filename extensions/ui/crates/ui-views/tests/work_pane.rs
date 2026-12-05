// The working pane: its history and binding as plain data, the controls it
// builds for the header's pane layer, their states and the intents they
// raise, the empty pane's destinations, and the subject chip above the
// composer.

use systemprompt_models::session::{IdClock, SessionId};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col, row, text};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::{
    DestinationView, WorkIntent, WorkPane, WorkSubject, ask_control, back_control, close_control,
    forward_control, subject_chip, work_pane, work_pane_offering,
};

use crate::work_support::{
    BRAND, assert_focus_in_visual_order, assert_labelled, click, find, focus_order, has, matrix,
    run, tokens,
};

struct Host {
    brand: Embedded,
    dark: bool,
    pane: WorkPane,
    intents: Vec<WorkIntent>,
}

impl Host {
    fn new(brand: Embedded, dark: bool, subjects: &[WorkSubject]) -> Self {
        let mut pane = WorkPane::new();
        for subject in subjects {
            pane.open(subject.clone());
        }
        Self {
            brand,
            dark,
            pane,
            intents: Vec::new(),
        }
    }
}

fn apply(host: &mut Host, intent: WorkIntent) {
    match &intent {
        WorkIntent::Back => host.pane.back(),
        WorkIntent::Forward => host.pane.forward(),
        WorkIntent::Close => host.pane.close(),
        WorkIntent::Open(subject) => host.pane.open(subject.clone()),
        _ => {},
    }
    host.intents.push(intent);
}

// Why: the pane under the controls it hands the header, as the host's
// header layer places them.
fn pane_view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = tokens(host.brand, host.dark);
    let size = SizeClass::Regular;
    let body = text("The document's text").key("body");
    let controls = row()
        .key("controls")
        .child(back_control(t, &host.pane, size, apply))
        .child(forward_control(t, &host.pane, size, apply))
        .children(ask_control(t, &host.pane, apply))
        .child(close_control(t, size, apply));
    col()
        .child(controls)
        .child(work_pane(t, &host.pane, body, size, apply))
}

fn offering_view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = tokens(host.brand, host.dark);
    let offered = [DestinationView::Drive, DestinationView::Inbox];
    work_pane_offering(t, &host.pane, col(), &offered, (SizeClass::Regular, apply))
}

fn chip_view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = tokens(host.brand, host.dark);
    subject_chip(t, &host.pane, SizeClass::Regular, apply).unwrap_or_else(|| col().key("no-chip"))
}

fn doc(id: &str, title: &str) -> WorkSubject {
    WorkSubject::Document {
        id: id.to_owned(),
        title: title.to_owned(),
    }
}

fn fact(id: &str, title: &str) -> WorkSubject {
    WorkSubject::Fact {
        id: id.to_owned(),
        title: title.to_owned(),
    }
}

fn session() -> SessionId {
    SessionId::mint(&IdClock::new())
}

#[test]
fn opening_pushes_and_truncates_forward_history() {
    let mut pane = WorkPane::new();
    assert!(pane.is_empty() && pane.current().is_none());
    assert!(!pane.can_back() && !pane.can_forward());
    pane.open(doc("a", "Plan"));
    pane.open(doc("b", "Budget"));
    pane.open(doc("c", "Roadmap"));
    pane.back();
    pane.back();
    assert_eq!(pane.current(), Some(&doc("a", "Plan")));
    assert!(pane.can_forward());
    pane.open(fact("f", "Owner"));
    assert!(!pane.can_forward(), "opening drops the forward history");
    pane.back();
    assert_eq!(pane.current(), Some(&doc("a", "Plan")));
    pane.forward();
    assert_eq!(pane.current(), Some(&fact("f", "Owner")));
}

#[test]
fn opening_the_current_subject_adds_nothing() {
    let mut pane = WorkPane::new();
    pane.open(doc("a", "Plan"));
    pane.open(doc("a", "Plan"));
    assert!(!pane.can_back());
    pane.open(doc("b", "Budget"));
    pane.open(doc("b", "Budget"));
    pane.back();
    assert!(!pane.can_back());
}

#[test]
fn back_and_forward_stop_at_the_ends() {
    let mut pane = WorkPane::new();
    pane.back();
    pane.forward();
    assert!(pane.is_empty());
    pane.open(doc("a", "Plan"));
    pane.back();
    pane.forward();
    assert_eq!(pane.current(), Some(&doc("a", "Plan")));
}

#[test]
fn closing_empties_the_pane() {
    let mut pane = WorkPane::new();
    pane.open(doc("a", "Plan"));
    pane.open(doc("b", "Budget"));
    pane.close();
    assert!(pane.is_empty() && !pane.can_back() && pane.bound().is_none());
}

#[test]
fn only_single_things_bind_the_conversation() {
    let id = session();
    let binding = [
        doc("a", "Plan"),
        fact("f", "Owner"),
        WorkSubject::Notice {
            id: "n".to_owned(),
            title: "Quota".to_owned(),
        },
        WorkSubject::Decision {
            id: "d".to_owned(),
            title: "Denied".to_owned(),
        },
        WorkSubject::Artifact {
            id: "x".to_owned(),
            title: "Chart".to_owned(),
        },
    ];
    let sections = [
        WorkSubject::Destination(DestinationView::Inbox),
        WorkSubject::Destination(DestinationView::Drive),
        WorkSubject::Destination(DestinationView::Brain),
        WorkSubject::Destination(DestinationView::Governance),
    ];
    for subject in sections {
        let mut pane = WorkPane::new();
        pane.open(subject.clone());
        assert_eq!(pane.bound(), Some(&subject), "a section binds as a whole");
    }
    let places = [
        WorkSubject::Change {
            session: id.clone(),
            path: "src/main.rs".to_owned(),
        },
        WorkSubject::SessionDetails { session: id },
    ];
    for subject in binding {
        let mut pane = WorkPane::new();
        pane.open(subject.clone());
        assert_eq!(pane.bound(), Some(&subject));
    }
    for subject in places {
        let mut pane = WorkPane::new();
        pane.open(subject.clone());
        assert_eq!(pane.bound(), None, "{subject:?}");
    }
}

#[test]
fn an_empty_pane_says_what_it_is_for() {
    for (brand, dark) in matrix() {
        let rt = run(Host::new(brand, dark, &[]), pane_view, dark);
        let pane = find(&rt, "work-pane");
        assert_eq!(pane.role, "complementary");
        assert_eq!(pane.label.as_deref(), Some("Working pane"));
        let empty = find(&rt, "work-empty");
        assert!(
            empty
                .label
                .as_deref()
                .is_some_and(|l| l.starts_with("Open a document"))
        );
        assert!(!has(&rt, "work-bar") && !has(&rt, "body"));
        for action in [
            "work-empty-drive",
            "work-empty-brain",
            "work-empty-governance",
            "work-empty-inbox",
        ] {
            assert!(has(&rt, action), "the empty pane offers no {action}");
        }
    }
}

#[test]
fn the_empty_pane_offers_only_the_admitted_destinations_and_opens_one() {
    let mut rt = run(Host::new(BRAND, false, &[]), offering_view, false);
    assert!(has(&rt, "work-empty-drive") && has(&rt, "work-empty-inbox"));
    assert!(!has(&rt, "work-empty-brain") && !has(&rt, "work-empty-governance"));
    assert_eq!(
        find(&rt, "work-empty-inbox").label.as_deref(),
        Some("Open Inbox")
    );
    click(&mut rt, "work-empty-drive");
    rt.update(|host, _| {
        assert_eq!(
            host.intents,
            [WorkIntent::Open(WorkSubject::Destination(
                DestinationView::Drive
            ))]
        );
    });
    assert!(!has(&rt, "work-empty"));
}

fn compact_view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = tokens(host.brand, host.dark);
    let body = text("The document's text").key("body");
    work_pane(t, &host.pane, body, SizeClass::Compact, apply)
}

#[test]
fn at_compact_the_pane_carries_every_control_and_each_raises_its_intent() {
    let host = Host::new(BRAND, false, &[doc("a", "Plan"), doc("b", "Budget")]);
    let mut rt = run(host, compact_view, false);
    for part in ["work-back", "work-forward", "work-ask", "work-close"] {
        assert!(has(&rt, part), "the compact pane has no {part}");
    }
    click(&mut rt, "work-back");
    click(&mut rt, "work-forward");
    click(&mut rt, "work-ask");
    click(&mut rt, "work-close");
    rt.update(|host, _| {
        assert_eq!(
            host.intents,
            [
                WorkIntent::Back,
                WorkIntent::Forward,
                WorkIntent::AskAbout,
                WorkIntent::Close
            ]
        );
    });
}

#[test]
fn the_pane_draws_no_header_row_of_its_own() {
    for subject in [doc("a", "Plan"), fact("f", "Owner")] {
        let rt = run(Host::new(BRAND, false, &[subject]), offering_view, false);
        assert!(has(&rt, "work-pane") && has(&rt, "work-body"));
        for part in ["work-bar", "work-title", "work-back", "work-close"] {
            assert!(!has(&rt, part), "the pane itself draws {part}");
        }
    }
}

#[test]
fn the_pane_controls_are_labelled_in_order() {
    for (brand, dark) in matrix() {
        let host = Host::new(brand, dark, &[doc("a", "Plan"), doc("b", "Q3 budget")]);
        let rt = run(host, pane_view, dark);
        assert_labelled(&rt);
        assert_focus_in_visual_order(&rt);
        let order = focus_order(&rt);
        assert_eq!(order.first().map(String::as_str), Some("work-back"));
        assert_eq!(order.last().map(String::as_str), Some("work-close"));
        assert_eq!(find(&rt, "work-back").label.as_deref(), Some("Back"));
        assert_eq!(find(&rt, "work-forward").label.as_deref(), Some("Forward"));
        assert_eq!(
            find(&rt, "work-ask").label.as_deref(),
            Some("Ask about this")
        );
        assert_eq!(
            find(&rt, "work-close").label.as_deref(),
            Some("Close the working pane")
        );
        assert!(has(&rt, "body"));
    }
}

#[test]
fn back_and_forward_are_disabled_at_the_ends() {
    let host = Host::new(BRAND, false, &[doc("a", "Plan")]);
    let mut rt = run(host, pane_view, false);
    click(&mut rt, "work-back");
    click(&mut rt, "work-forward");
    rt.update(|host, _| assert!(host.intents.is_empty(), "{:?}", host.intents));
}

#[test]
fn each_header_press_raises_its_intent() {
    let host = Host::new(BRAND, false, &[doc("a", "Plan"), doc("b", "Budget")]);
    let mut rt = run(host, pane_view, false);
    click(&mut rt, "work-back");
    rt.update(|host, _| assert_eq!(host.pane.current(), Some(&doc("a", "Plan"))));
    click(&mut rt, "work-forward");
    rt.update(|host, _| assert_eq!(host.pane.current(), Some(&doc("b", "Budget"))));
    click(&mut rt, "work-ask");
    click(&mut rt, "work-close");
    rt.update(|host, _| {
        assert_eq!(
            host.intents,
            [
                WorkIntent::Back,
                WorkIntent::Forward,
                WorkIntent::AskAbout,
                WorkIntent::Close
            ]
        );
    });
    assert!(has(&rt, "work-empty"));
}

#[test]
fn ask_about_shows_only_for_a_binding_subject() {
    let places = [
        WorkSubject::Change {
            session: session(),
            path: "README.md".to_owned(),
        },
        WorkSubject::SessionDetails { session: session() },
    ];
    for subject in places {
        let rt = run(Host::new(BRAND, false, &[subject]), pane_view, false);
        assert!(has(&rt, "body") && !has(&rt, "work-ask"));
    }
    let rt = run(
        Host::new(BRAND, false, &[fact("f", "Owner")]),
        pane_view,
        false,
    );
    assert!(has(&rt, "work-ask"));
    let section = WorkSubject::Destination(DestinationView::Drive);
    let rt = run(Host::new(BRAND, false, &[section]), pane_view, false);
    assert!(has(&rt, "work-ask"), "a section's list binds the section");
}

#[test]
fn the_chip_names_the_bound_subject() {
    for (brand, dark) in matrix() {
        let rt = run(
            Host::new(brand, dark, &[doc("a", "Q3 budget")]),
            chip_view,
            dark,
        );
        assert_labelled(&rt);
        assert_focus_in_visual_order(&rt);
        let chip = find(&rt, "work-chip");
        assert_eq!(chip.role, "button");
        assert_eq!(chip.label.as_deref(), Some("Working on Q3 budget"));
        assert_eq!(
            find(&rt, "work-chip-title").text.as_deref(),
            Some("Q3 budget")
        );
        assert_eq!(
            find(&rt, "work-chip-clear").label.as_deref(),
            Some("Stop working on Q3 budget")
        );
    }
}

#[test]
fn a_long_title_is_cut_at_the_end() {
    let long = "A document title long enough that no chip above a composer could show all of it";
    let rt = run(Host::new(BRAND, false, &[doc("a", long)]), chip_view, false);
    let title = find(&rt, "work-chip-title");
    assert!(title.truncate);
    assert_eq!(
        find(&rt, "work-chip").label.as_deref(),
        Some(format!("Working on {long}").as_str())
    );
}

#[test]
fn no_chip_while_nothing_is_bound() {
    for subjects in [
        vec![],
        vec![WorkSubject::SessionDetails { session: session() }],
    ] {
        let rt = run(Host::new(BRAND, false, &subjects), chip_view, false);
        assert!(has(&rt, "no-chip") && !has(&rt, "work-chip"));
    }
}

#[test]
fn the_chip_names_the_section_the_conversation_is_about() {
    let section = WorkSubject::Destination(DestinationView::Inbox);
    let rt = run(Host::new(BRAND, false, &[section]), chip_view, false);
    assert_eq!(
        find(&rt, "work-chip-title").text.as_deref(),
        Some(DestinationView::Inbox.name())
    );
}

#[test]
fn the_chip_focuses_the_pane_and_its_button_clears() {
    let host = Host::new(BRAND, false, &[doc("a", "Plan")]);
    let mut rt = run(host, chip_view, false);
    click(&mut rt, "work-chip");
    click(&mut rt, "work-chip-clear");
    rt.update(|host, _| {
        assert_eq!(
            host.intents,
            [WorkIntent::Open(doc("a", "Plan")), WorkIntent::ClearBinding]
        );
    });
}

// Why: a document a drive_create receipt opened takes its name from the
// listing that follows, in the pane and in its history.
#[test]
fn a_document_opened_by_id_takes_its_name_once_listed() {
    let mut pane = WorkPane::new();
    pane.open(WorkSubject::Document {
        id: "doc-1".to_owned(),
        title: "Document".to_owned(),
    });
    pane.retitle("doc-1", "Walk notes.md");
    assert_eq!(
        pane.current().map(WorkSubject::title),
        Some("Walk notes.md")
    );
    pane.retitle("doc-2", "Other.md");
    assert_eq!(
        pane.current().map(WorkSubject::title),
        Some("Walk notes.md")
    );
}
