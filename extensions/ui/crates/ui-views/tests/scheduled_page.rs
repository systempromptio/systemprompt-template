// Scheduled drawn from its section: every page of a ScheduledState at
// every size, and the notice a refused change leaves above the page.

use chrono::{DateTime, Utc};
use systemprompt_ui_sections::scheduled::form::{FormChoices, FormLoad, RoutineForm};
use systemprompt_ui_sections::scheduled::{
    ScheduledAnswer, ScheduledCapability, ScheduledNotice, ScheduledNoticeTitle, ScheduledPage,
    ScheduledPort, ScheduledProblem, ScheduledRequest, ScheduledState, answer, dispatch,
};
use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::scheduled::credentials::CREDENTIALS_KEY;
use systemprompt_ui_views::scheduled::detail::SCHEDULED_DETAIL_KEY;
use systemprompt_ui_views::scheduled::form::ROUTINE_FORM_KEY;
use systemprompt_ui_views::scheduled::list::SCHEDULED_TABS_KEY;
use systemprompt_ui_views::scheduled::{
    SCHEDULED_CREDENTIALS_PAGE_KEY, SCHEDULED_NOTICE_KEY, scheduled_page,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::scheduled_list_host::rows;
use crate::views_support::{
    BRAND, COMPACT, assert_state, assert_still, find, has, run, sizes, tokens,
};

struct PageApp {
    state: ScheduledState,
    size: SizeClass,
    asked: Vec<ScheduledRequest>,
}

impl ScheduledPort for PageApp {
    fn scheduled(&mut self) -> &mut ScheduledState {
        &mut self.state
    }

    fn request(&mut self, request: ScheduledRequest) {
        self.asked.push(request);
    }
}

fn app(page: ScheduledPage, size: SizeClass) -> PageApp {
    let mut app = PageApp {
        state: ScheduledState::default(),
        size,
        asked: Vec::new(),
    };
    answer(&mut app, ScheduledAnswer::Rows(rows()));
    answer(&mut app, ScheduledAnswer::Credentials(Vec::new()));
    let mut form = RoutineForm::create(
        FormChoices::default(),
        "UTC",
        DateTime::<Utc>::UNIX_EPOCH,
        0,
    );
    form.load = FormLoad::Ready;
    app.state.form = Some(form);
    app.state.page = page;
    app
}

fn view(app: &PageApp, _: &mut Cx<PageApp>) -> El {
    let t = tokens(BRAND, false);
    let mut layer = Vec::new();
    let page = scheduled_page::<PageApp>(
        t,
        &app.state,
        (app.size, dispatch::<PageApp>),
        (&mut layer, Vec::new()),
    );
    root(page.unwrap_or_else(|| col().key("host-page")), layer)
}

fn first() -> RowRef {
    rows().first().map(|r| r.id.clone()).unwrap_or_default()
}

#[test]
fn every_page_of_the_section_draws_at_every_size() {
    let pages = [
        (ScheduledPage::List, SCHEDULED_TABS_KEY),
        (ScheduledPage::Detail(first()), SCHEDULED_DETAIL_KEY),
        (ScheduledPage::Form, ROUTINE_FORM_KEY),
        (ScheduledPage::Credentials, CREDENTIALS_KEY),
    ];
    for (size, window) in sizes() {
        for (page, key) in &pages {
            let rt = run(app(page.clone(), size), view, window, false);
            assert_still(&rt);
            assert_state(&rt, size);
            assert!(has(&rt, key), "{page:?} at {size:?} draws {key}");
        }
    }
}

#[test]
fn the_credentials_page_carries_its_way_back() {
    let rt = run(
        app(ScheduledPage::Credentials, SizeClass::Compact),
        view,
        COMPACT,
        false,
    );
    assert!(has(&rt, SCHEDULED_CREDENTIALS_PAGE_KEY));
    assert!(has(&rt, "scheduled-credentials-back"));
}

#[test]
fn a_page_the_host_draws_is_left_to_it() {
    for page in [
        ScheduledPage::Runs,
        ScheduledPage::Run,
        ScheduledPage::Plans,
    ] {
        let rt = run(app(page, SizeClass::Regular), view, COMPACT, false);
        assert!(has(&rt, "host-page"));
        assert!(!has(&rt, SCHEDULED_TABS_KEY));
    }
}

#[test]
fn a_refused_change_says_what_and_why_above_the_page() {
    let mut a = app(ScheduledPage::List, SizeClass::Compact);
    a.state.notice = Some(ScheduledNotice {
        title: ScheduledNoticeTitle::NotChanged,
        problem: ScheduledProblem::Withheld {
            capability: ScheduledCapability::Delete,
        },
    });
    let rt = run(a, view, COMPACT, false);
    assert_still(&rt);
    let title = find(&rt, SCHEDULED_NOTICE_KEY).label.unwrap_or_default();
    assert!(title.contains("The change was not saved"), "{title}");
    assert_eq!(
        find(&rt, SCHEDULED_NOTICE_KEY)
            .description
            .unwrap_or_default(),
        "Deleting a task is not available on this device yet."
    );
    assert!(has(&rt, SCHEDULED_TABS_KEY));
}

#[test]
fn a_detail_whose_routine_is_gone_falls_back_to_the_list() {
    let rt = run(
        app(
            ScheduledPage::Detail(RowRef("gone".to_owned())),
            SizeClass::Regular,
        ),
        view,
        COMPACT,
        false,
    );
    assert!(has(&rt, SCHEDULED_TABS_KEY));
    assert!(!has(&rt, SCHEDULED_DETAIL_KEY));
}
