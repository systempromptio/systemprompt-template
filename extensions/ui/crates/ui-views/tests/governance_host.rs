// The governance test host: the detail model, the size it is drawn at, and
// the intents a press sent.

use systemprompt_models::session::rules::{Action, Rule};
use systemprompt_models::session::time::Ago;
use systemprompt_screens::governance::{InstanceName, SyncLine};
use systemprompt_ui_screens::destinations::DestinationAdmission;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::components::theme::{Embedded, Tokens};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::governance::{
    AppliedRule, GovernanceDetail, GovernanceIntent, GovernorDecision, LastDecision, LiveLine,
    PageLoad, PolicySource, detail as detail_view, live_line,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::tokens;

pub(crate) struct GovernanceApp {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub detail: GovernanceDetail,
    pub line_only: bool,
    pub intents: Vec<GovernanceIntent>,
}

pub(crate) fn line(sync: SyncLine) -> LiveLine {
    LiveLine {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        instance: InstanceName::Label("Production".to_owned()),
        sync,
        policy: PolicySource::Organisation,
        scope: "Engineering role".to_owned(),
        last: Some(LastDecision {
            action: Action::Deny,
            tool: "bash".to_owned(),
            ago: Ago::Minutes(4),
        }),
    }
}

pub(crate) fn detail(load: PageLoad) -> GovernanceDetail {
    GovernanceDetail {
        admission: DestinationAdmission::Admitted,
        ask: true,
        wide: systemprompt_ui_views::governance::DecisionsWide::default(),
        load,
        line: line(SyncLine::Synced {
            ago: Ago::Minutes(2),
        }),
        applied: vec![
            AppliedRule {
                id: RowRef("a1".to_owned()),
                rule: Rule::new("bash", "git *", Action::Allow),
                source: PolicySource::User,
            },
            AppliedRule {
                id: RowRef("a2".to_owned()),
                rule: Rule::new("bash", "rm -rf *", Action::Deny),
                source: PolicySource::Organisation,
            },
            AppliedRule {
                id: RowRef("a3".to_owned()),
                rule: Rule::new("webfetch", "*", Action::Ask),
                source: PolicySource::Instance,
            },
        ],
        decisions: vec![
            GovernorDecision {
                id: RowRef("d1".to_owned()),
                tool: "bash".to_owned(),
                subject: "git status".to_owned(),
                rule: Rule::new("bash", "git *", Action::Allow),
                source: PolicySource::User,
                ago: Ago::JustNow,
                group: None,
            },
            GovernorDecision {
                id: RowRef("d2".to_owned()),
                tool: "bash".to_owned(),
                subject: "rm -rf build".to_owned(),
                rule: Rule::new("bash", "rm -rf *", Action::Deny),
                source: PolicySource::Organisation,
                ago: Ago::Minutes(4),
                group: None,
            },
        ],
    }
}

impl GovernanceApp {
    pub(crate) fn new(brand: Embedded, dark: bool, size: SizeClass) -> Self {
        Self {
            brand,
            dark,
            size,
            detail: detail(PageLoad::Ready),
            line_only: false,
            intents: Vec::new(),
        }
    }

    pub(crate) fn tokens(&self) -> &'static Tokens {
        tokens(self.brand, self.dark)
    }
}

pub(crate) fn apply(app: &mut GovernanceApp, intent: GovernanceIntent) {
    app.intents.push(intent);
}

pub(crate) fn view(app: &GovernanceApp, _: &mut Cx<GovernanceApp>) -> El {
    let t = app.tokens();
    if app.line_only {
        return col()
            .key("line-host")
            .w_full()
            .padding(t.layout.space.md)
            .child(live_line(t, &app.detail.line, app.size, apply));
    }
    // Why: the line is the session header's and the detail the
    // inspector's; the host draws both as the frame would.
    col()
        .key("governance-host")
        .w_full()
        .child(live_line(t, &app.detail.line, app.size, apply))
        .child(detail_view(t, &app.detail, app.size, apply))
}
