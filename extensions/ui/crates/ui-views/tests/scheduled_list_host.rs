// The Scheduled test host: a list and a detail model, the size they are
// drawn at, the search field and the intents a press sent.

use systemprompt_ui_views::components::locale::{Elapsed, Locale};
use systemprompt_ui_views::components::multiselect::Pick;
use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::components::theme::{Embedded, Tokens};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::scheduled::detail::scheduled_detail;
use systemprompt_ui_views::scheduled::list::scheduled_list_under;
use systemprompt_ui_views::scheduled::model::{
    ChangeEntry, CronSchedule, LastRun, ListOrder, PageChrome, RoutineChange, RoutinePlace,
    RoutineRow, RoutineRunState, RoutineState, RunSummary, ScheduledDetail, ScheduledList,
    ScheduledLoad, ScheduledTab, Until,
};
use systemprompt_ui_views::scheduled::{ScheduledHost, ScheduledIntent};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::tokens;

pub(crate) struct ScheduledApp {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub list: ScheduledList,
    pub detail: ScheduledDetail,
    pub showing_detail: bool,
    pub search: TextEdit,
    pub intents: Vec<ScheduledIntent>,
}

fn at(cron: &str) -> CronSchedule {
    CronSchedule {
        cron: cron.to_owned(),
        zone: "Europe/Madrid".to_owned(),
    }
}

pub(crate) fn routine(id: &str, name: &str, state: RoutineState) -> RoutineRow {
    RoutineRow {
        id: RowRef(id.to_owned()),
        name: name.to_owned(),
        owner: "Ana".to_owned(),
        mine: true,
        shared: false,
        place: RoutinePlace::Local,
        state,
        schedule: Some(at("0 9 * * *")),
        last: Some(LastRun {
            state: Some(RoutineRunState::Ok),
            ago: Elapsed::Hours(2),
        }),
        next: Some(Until::Hours(3)),
        failures: 0,
        unread: false,
        elsewhere: false,
    }
}

pub(crate) fn rows() -> Vec<RoutineRow> {
    let mut failing = routine("r2", "Weekly report", RoutineState::Active);
    failing.schedule = Some(at("0 7 * * 1,3,5"));
    failing.last = Some(LastRun {
        state: Some(RoutineRunState::Failed),
        ago: Elapsed::Days(1),
    });
    failing.next = Some(Until::Minutes(40));
    let mut shared = routine("r3", "Team digest", RoutineState::Active);
    shared.mine = false;
    shared.shared = true;
    shared.owner = "Bram".to_owned();
    shared.place = RoutinePlace::Cloud;
    shared.last = None;
    shared.next = Some(Until::Days(2));
    let mut paused = routine("r4", "Archive inbox", RoutineState::Paused);
    paused.next = None;
    vec![
        routine("r1", "Morning brief", RoutineState::Active),
        failing,
        shared,
        paused,
    ]
}

pub(crate) fn list(load: ScheduledLoad) -> ScheduledList {
    ScheduledList {
        locale: Locale::En,
        chrome: PageChrome::InPage,
        load,
        tab: ScheduledTab::Mine,
        rows: rows(),
        search: String::new(),
        states: Pick::All,
        owners: Pick::All,
        order: ListOrder::default(),
        selected: Vec::new(),
        menu: None,
        confirm: None,
    }
}

pub(crate) fn detail(load: ScheduledLoad) -> ScheduledDetail {
    ScheduledDetail {
        locale: Locale::En,
        chrome: PageChrome::InPage,
        load,
        routine: routine("r1", "Morning brief", RoutineState::Active),
        prompt: "Summarise yesterday's tickets.".to_owned(),
        agent: "Support agent".to_owned(),
        model: "claude-sonnet".to_owned(),
        credentials: vec!["ZENDESK_TOKEN".to_owned()],
        runs: vec![RunSummary {
            id: RowRef("run1".to_owned()),
            state: RoutineRunState::Ok,
            ago: Elapsed::Hours(2),
            minutes: Some(3),
        }],
        history: vec![ChangeEntry {
            id: RowRef("c1".to_owned()),
            who: "Ana".to_owned(),
            change: RoutineChange::ScheduleChanged,
            ago: Elapsed::Days(3),
        }],
        confirm: false,
        busy: false,
    }
}

impl ScheduledApp {
    pub(crate) fn new(brand: Embedded, dark: bool, size: SizeClass) -> Self {
        Self {
            brand,
            dark,
            size,
            list: list(ScheduledLoad::Ready),
            detail: detail(ScheduledLoad::Ready),
            showing_detail: false,
            search: TextEdit::default(),
            intents: Vec::new(),
        }
    }

    fn tokens(&self) -> &'static Tokens {
        tokens(self.brand, self.dark)
    }
}

pub(crate) fn apply(app: &mut ScheduledApp, intent: ScheduledIntent) {
    app.intents.push(intent);
}

const fn search(app: &mut ScheduledApp) -> &mut TextEdit {
    &mut app.search
}

const HOST: ScheduledHost<ScheduledApp> = ScheduledHost {
    search,
    send: apply,
};

pub(crate) fn view(app: &ScheduledApp, _: &mut Cx<ScheduledApp>) -> El {
    let t = app.tokens();
    let mut layer = Vec::new();
    let page = if app.showing_detail {
        scheduled_detail(t, &app.detail, app.size, apply, &mut layer)
    } else {
        scheduled_list_under(
            t,
            &app.list,
            (&app.search, HOST),
            app.size,
            (&mut layer, Vec::new()),
        )
    };
    root(page, layer)
}
