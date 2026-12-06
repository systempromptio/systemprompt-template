//! The sample data every scene draws from: an account on a governed
//! instance, its rules and decisions, a day of notifications and the build.

use systemprompt_models::session::SessionId;
use systemprompt_models::session::rules::{Action, Rule};
use systemprompt_models::session::time::Ago;
use systemprompt_screens::governance::{InstanceName, SyncLine};
use systemprompt_ui_screens::destinations::DestinationAdmission;
use systemprompt_ui_views::components::locale::Elapsed;
use systemprompt_ui_views::governance::{
    AppliedRule, GovernanceDetail, GovernorDecision, LastDecision, LiveLine, PageLoad,
    PolicyRefusal, PolicySource,
};
use systemprompt_ui_views::notifications::{FeedLoad, InboxModel, Notice, NoticeDay, Subject};
use systemprompt_ui_views::settings::{AboutFacts, AccountFacts, ModelChoice, RuleRow};
use systemprompt_ui_views::signin::KnownInstance;
use systemprompt_ui_views::transcript::RowRef;

fn id(s: &str) -> RowRef {
    RowRef(s.to_owned())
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
            ago: Ago::Minutes(3),
        }),
    }
}

pub(crate) fn account() -> AccountFacts {
    AccountFacts {
        line: line(SyncLine::Synced {
            ago: Ago::Minutes(5),
        }),
        host: "acme.systemprompt.io".to_owned(),
        user: Some("dana.okafor@acme.example".to_owned()),
        organisation: Some("Acme Logistics".to_owned()),
    }
}

pub(crate) fn models() -> Vec<ModelChoice> {
    vec![
        ModelChoice {
            id: id("sonnet"),
            name: "Claude Sonnet".to_owned(),
            provider: "Anthropic".to_owned(),
        },
        ModelChoice {
            id: id("opus"),
            name: "Claude Opus".to_owned(),
            provider: "Anthropic".to_owned(),
        },
        ModelChoice {
            id: id("gpt"),
            name: "GPT-5".to_owned(),
            provider: "OpenAI via the gateway".to_owned(),
        },
    ]
}

pub(crate) fn rules() -> Vec<RuleRow> {
    let row = |i: &str, p: &str, pat: &str, a, source, editable| RuleRow {
        id: id(i),
        rule: Rule::new(p, pat, a),
        source,
        editable,
    };
    vec![
        row(
            "r1",
            "bash",
            "git *",
            Action::Allow,
            PolicySource::User,
            true,
        ),
        row(
            "r2",
            "bash",
            "rm -rf *",
            Action::Deny,
            PolicySource::Organisation,
            false,
        ),
        row(
            "r3",
            "webfetch",
            "*",
            Action::Ask,
            PolicySource::Project,
            true,
        ),
        row(
            "r4",
            "edit",
            "infra/**",
            Action::Ask,
            PolicySource::Instance,
            false,
        ),
    ]
}

pub(crate) fn about() -> AboutFacts {
    AboutFacts {
        version: "0.70.0".to_owned(),
        build: "2026-11-30, a1b2c3d".to_owned(),
        core: "0.87.0 (1f915d5)".to_owned(),
    }
}

pub(crate) fn known() -> Vec<KnownInstance> {
    vec![
        KnownInstance {
            id: id("prod"),
            name: "Production".to_owned(),
            host: "acme.systemprompt.io".to_owned(),
        },
        KnownInstance {
            id: id("stage"),
            name: "Staging".to_owned(),
            host: "staging.acme.systemprompt.io".to_owned(),
        },
    ]
}

pub(crate) fn refusal(what: &str, scope: &str) -> PolicyRefusal {
    PolicyRefusal {
        rule: Rule::new(what, "*", Action::Deny),
        source: PolicySource::Organisation,
        scope: scope.to_owned(),
    }
}

pub(crate) fn governance(load: PageLoad) -> GovernanceDetail {
    let applied = rules()
        .into_iter()
        .map(|r| AppliedRule {
            id: r.id,
            rule: r.rule,
            source: r.source,
        })
        .collect();
    let decision = |i: &str, tool: &str, subject: &str, rule: Rule, source, ago| GovernorDecision {
        id: id(i),
        tool: tool.to_owned(),
        subject: subject.to_owned(),
        rule,
        source,
        ago,
        group: None,
    };
    GovernanceDetail {
        admission: DestinationAdmission::Admitted,
        ask: true,
        wide: systemprompt_ui_views::governance::DecisionsWide::default(),
        load,
        line: line(SyncLine::Synced {
            ago: Ago::Minutes(5),
        }),
        applied,
        decisions: vec![
            decision(
                "d1",
                "bash",
                "git status",
                Rule::new("bash", "git *", Action::Allow),
                PolicySource::User,
                Ago::JustNow,
            ),
            decision(
                "d2",
                "bash",
                "rm -rf build",
                Rule::new("bash", "rm -rf *", Action::Deny),
                PolicySource::Organisation,
                Ago::Minutes(3),
            ),
            decision(
                "d3",
                "webfetch",
                "docs.rs",
                Rule::new("webfetch", "*", Action::Ask),
                PolicySource::Project,
                Ago::Minutes(9),
            ),
        ],
    }
}

pub(crate) fn inbox(load: FeedLoad, session: &SessionId) -> InboxModel {
    let n = |i: &str, title: &str, body: &str, day, ago, unread, subject| Notice {
        id: id(i),
        title: title.to_owned(),
        body: body.to_owned(),
        day,
        ago,
        unread,
        subject,
        from: systemprompt_ui_views::notifications::Provenance::default(),
    };
    InboxModel {
        load,
        notices: vec![
            n(
                "n1",
                "Approval needed",
                "bash wants to run terraform apply in infra/",
                NoticeDay::Today,
                Elapsed::Minutes(2),
                true,
                Subject::Approval(id("call-7")),
            ),
            n(
                "n2",
                "Run finished",
                "Fix the login flow finished with 3 files changed",
                NoticeDay::Today,
                Elapsed::Minutes(14),
                true,
                Subject::Session(id(session.as_ref())),
            ),
            n(
                "n3",
                "Mentioned you",
                "Priya asked for a review of the release notes",
                NoticeDay::Today,
                Elapsed::Hours(2),
                true,
                Subject::Document(id("doc-1")),
            ),
            n(
                "n4",
                "Document shared",
                "Quarterly access review was shared with you",
                NoticeDay::Yesterday,
                Elapsed::Days(1),
                false,
                Subject::Document(id("doc-2")),
            ),
            n(
                "n5",
                "Policy updated",
                "The organisation policy now asks before webfetch",
                NoticeDay::PreviousWeek,
                Elapsed::Days(4),
                false,
                Subject::Feed,
            ),
        ],
        unread: 3,
        capped: false,
        more: true,
        ..InboxModel::default()
    }
}
