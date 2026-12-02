//! The sections at Compact (F-D32): a section's own view is the page with no
//! pane drawn beside it, a detail opened from it is the pushed page, and the
//! switch to Chat pushes the section's list over the conversation.

use systemprompt_harness::client::screen::governance::SyncLine;
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::components::theme::rune::col;
use systemprompt_ui_views::frame::work::{DestinationView, SectionMode, WorkIntent, WorkSubject};
use systemprompt_ui_views::frame::{SizeClass, TitleBarStatus};

use super::super::destinations::{brain, drive, governance, notifications};
use super::super::shell::{Shell, parts};
use super::super::work::{self, id_of};
use super::super::{Event, LiveApp, Page};
use super::work_pane::open_session;

const SECTIONS: [DestinationView; 4] = [
    DestinationView::Inbox,
    DestinationView::Drive,
    DestinationView::Brain,
    DestinationView::Governance,
];

fn admitted() -> LiveApp {
    let mut app = open_session();
    let ids = [notifications::ID, drive::ID, brain::ID, governance::ID];
    app.on(Event::Enabled(Some(
        ids.iter().map(|id| (*id).to_owned()).collect(),
    )));
    app.take_effects();
    app
}

// Why: whether the frame draws a pane (the pushed page at Compact) and
// whether the centre carries the switch.
fn drawn(app: &LiveApp) -> (bool, bool) {
    let t = current().tokens(false);
    let listed = app.destinations();
    let status = TitleBarStatus {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        instance: None,
        sync: Some(SyncLine::SignedOut),
        status_open: false,
        switcher: None,
        palette: None,
        window_controls: 0.0,
        pane: Some(app.work.side.open),
        key_review: false,
    };
    let shell = Shell {
        status,
        project: None,
        search: col(),
        destinations: &listed,
        signed_in: true,
        reduced_motion: true,
        width: 390.0,
        caption_trailing: 0.0,
    };
    let mut layer = Vec::new();
    let parts = parts(app, t, SizeClass::Compact, shell, &mut layer);
    (parts.pane.is_some(), parts.head.is_some())
}

#[test]
fn a_section_is_the_page_and_the_switch_pushes_it_over_the_conversation() {
    for view in SECTIONS {
        let mut app = admitted();
        work::open_destination(&mut app, view);
        assert_eq!(app.page, Page::Section(view), "{}", id_of(view));
        let (pane, _) = drawn(&app);
        assert!(!pane, "{}: the section is the page", id_of(view));
        work::show_section(&mut app, view, SectionMode::Chat);
        assert_eq!(app.page, Page::Session);
        let (pane, _) = drawn(&app);
        assert!(pane, "{}: its list is the pushed page", id_of(view));
        work::show_section(&mut app, view, SectionMode::Native);
        assert_eq!(app.page, Page::Section(view));
        assert!(!drawn(&app).0);
    }
}

#[test]
fn a_detail_opened_from_a_section_is_the_pushed_page() {
    let mut app = admitted();
    work::open_destination(&mut app, DestinationView::Governance);
    let decision = WorkSubject::Decision {
        id: "call-1".to_owned(),
        title: "read README.md".to_owned(),
    };
    work::work(&mut app, WorkIntent::Open(decision));
    assert_eq!(app.page, Page::Section(DestinationView::Governance));
    assert!(drawn(&app).0, "the decision is pushed over the section");
    work::leave(&mut app);
    assert!(!drawn(&app).0, "and leaving it returns to the section");
}
