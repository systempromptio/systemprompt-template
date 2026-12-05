//! The example's scenes: one named starting state per dock and picker state,
//! each over a session whose transcript is the approval fixture's.

use std::path::PathBuf;

use systemprompt_models::session::run::{CommandInfo, Question, QuestionOption};
use systemprompt_ui_screens::frame::ProjectEntry;
use systemprompt_ui_views::docks::{
    Attempt, DockIntent, DockNotice, PendingQuestion, PendingReview, SendFailure, option_ref,
};
use systemprompt_ui_views::pickers::{
    PickerKind, PickerList, agent_items, command_items, file_items, project_items, session_items,
};
use systemprompt_ui_views::transcript::RowRef;

use super::data::{modes, ready_models, request};
use super::{DocksDemo, fixture};

type Scene = (&'static str, fn(&mut DocksDemo));

fn session(s: &mut DocksDemo) {
    s.frame.select(0);
    s.composer.model = Some("claude-sonnet".to_owned());
    let (_, state) = fixture::approval();
    s.transcript = state;
}

fn approval(s: &mut DocksDemo) {
    session(s);
    s.dock
        .push_approval("call_1", request("Read .env", ".env", &[".env", "*.env"]));
}

const fn offline(queued: usize) -> DockNotice {
    DockNotice::Offline {
        saved_at_ms: Some(0),
        queued,
        attempt: Attempt::Idle,
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the views' Dispatch fn pointer hands the intent over by value"
)]
fn decide(s: &mut DocksDemo, intent: DockIntent) {
    s.dock.apply(&intent);
}

fn question(s: &mut DocksDemo, multiple: bool) {
    session(s);
    let opt = |label: &str, description: &str| QuestionOption {
        label: label.to_owned(),
        description: description.to_owned(),
    };
    s.dock.push_question(PendingQuestion::new(
        "call_q",
        vec![Question {
            question: "Which database should the service use?".to_owned(),
            header: "Database".to_owned(),
            options: vec![
                opt("PostgreSQL", "The instance already runs one"),
                opt("SQLite", "A file beside the service"),
                opt("MySQL", ""),
            ],
            multiple,
            free_text: false,
        }],
        true,
    ));
}

fn open(s: &mut DocksDemo, kind: PickerKind, list: PickerList) {
    session(s);
    s.list = list;
    s.picker.open(kind, "model-chip");
}

pub(crate) const SCENES: &[Scene] = &[
    ("approval", approval),
    ("approval-in-flight", |s| {
        approval(s);
        decide(s, DockIntent::Approve(RowRef("call_1".to_owned())));
    }),
    ("approval-refused", |s| {
        approval(s);
        decide(s, DockIntent::Approve(RowRef("call_1".to_owned())));
        s.dock
            .refuse("call_1", "The instance could not record the answer");
    }),
    ("approval-policy", |s| {
        approval(s);
        decide(s, DockIntent::Approve(RowRef("call_1".to_owned())));
        s.dock.refuse(
            "call_1",
            "Reading .env files is blocked by the instance policy",
        );
    }),
    ("approval-offline", |s| {
        approval(s);
        s.dock.set_notice(offline(2));
    }),
    ("approval-reason", |s| {
        approval(s);
        decide(s, DockIntent::OpenReason(RowRef("call_1".to_owned())));
        "Read .env.example instead".clone_into(&mut s.dock.text_mut("call_1").text);
    }),
    ("approval-expanded", |s| {
        approval(s);
        decide(s, DockIntent::ToggleExpand);
    }),
    ("offline", |s| {
        session(s);
        s.dock.set_notice(offline(2));
    }),
    ("offline-lowered", |s| {
        session(s);
        s.dock.set_notice(offline(2));
        decide(s, DockIntent::Collapse);
    }),
    ("sign-in-expired", |s| {
        session(s);
        s.dock.set_notice(DockNotice::SignInExpired {
            instance: Some("Production".to_owned()),
        });
    }),
    ("send-failed", |s| {
        session(s);
        s.dock.set_notice(DockNotice::SendFailed(SendFailure::new(
            "The instance did not answer",
        )));
    }),
    ("review", |s| {
        session(s);
        s.dock.set_review(PendingReview::new(
            "session_1",
            Some("Add a login page".to_owned()),
        ));
    }),
    ("approval-widen", |s| {
        approval(s);
        decide(s, DockIntent::Widen(RowRef("call_1".to_owned())));
    }),
    ("approval-queue", |s| {
        approval(s);
        s.dock.push_approval(
            "call_2",
            request("Edit src/auth/login.rs", "src/auth/login.rs", &[]),
        );
        s.dock
            .push_approval("call_3", request("Run cargo test", "cargo test", &[]));
    }),
    ("approval-lowered", |s| {
        approval(s);
        decide(s, DockIntent::Collapse);
    }),
    ("question", |s| question(s, false)),
    ("question-multiple", |s| {
        question(s, true);
        decide(s, DockIntent::ToggleOption(option_ref("call_q", 0)));
    }),
    ("question-in-flight", |s| {
        question(s, false);
        decide(s, DockIntent::ToggleOption(option_ref("call_q", 1)));
        decide(s, DockIntent::Answer(RowRef("call_q".to_owned())));
    }),
    ("question-refused", |s| {
        question(s, false);
        decide(s, DockIntent::ToggleOption(option_ref("call_q", 1)));
        decide(s, DockIntent::Answer(RowRef("call_q".to_owned())));
        s.dock
            .refuse("call_q", "The run ended before the answer arrived");
    }),
    ("model-picker", |s| {
        open(s, PickerKind::Model, ready_models());
    }),
    ("model-filtered", |s| {
        open(s, PickerKind::Model, ready_models());
        s.picker.set_query("cla");
    }),
    ("model-loading", |s| {
        open(s, PickerKind::Model, PickerList::Loading);
    }),
    ("model-empty", |s| {
        open(s, PickerKind::Model, PickerList::Ready(Vec::new()));
    }),
    ("model-no-match", |s| {
        open(s, PickerKind::Model, ready_models());
        s.picker.set_query("zzz");
    }),
    ("model-failed", |s| {
        open(
            s,
            PickerKind::Model,
            PickerList::Failed {
                cause: "The instance did not answer".to_owned(),
            },
        );
    }),
    ("model-offline", |s| {
        open(s, PickerKind::Model, PickerList::Offline);
    }),
    ("model-refused", |s| {
        open(
            s,
            PickerKind::Model,
            PickerList::Refused {
                cause: "Model choice is fixed by the instance policy".to_owned(),
            },
        );
    }),
    ("mode-picker", |s| open(s, PickerKind::Mode, modes())),
    ("agent-picker", |s| {
        let agents = [
            (
                "developer_agent",
                "Developer",
                Some("Writes and reviews code in this project"),
            ),
            (
                "support_agent",
                "Support",
                Some("Answers questions from the docs"),
            ),
            ("release_agent", "Release", None),
        ];
        open(
            s,
            PickerKind::Agent,
            PickerList::Ready(agent_items(&agents, Some("developer_agent"), &[])),
        );
    }),
    ("project-switcher", |s| {
        let projects = vec![
            ProjectEntry {
                name: "enterprise-demo".to_owned(),
                directory: PathBuf::from("work/enterprise-demo"),
            },
            ProjectEntry {
                name: "billing-service".to_owned(),
                directory: PathBuf::from("work/billing-service"),
            },
        ];
        open(
            s,
            PickerKind::Project,
            PickerList::Ready(project_items(
                &projects,
                Some("enterprise-demo"),
                &["work/billing-service".to_owned()],
            )),
        );
    }),
    ("session-search", |s| {
        session(s);
        let items = session_items(&s.frame.sidebar());
        s.list = PickerList::Ready(items);
        s.picker.open(PickerKind::Session, "sidebar-search");
        s.picker.set_query("the");
    }),
    ("file-mention", |s| {
        let files: Vec<PathBuf> = [
            "src/auth/login.rs",
            "src/auth/token.rs",
            "tests/integration/auth/login.rs",
            "web/src/pages/login.tsx",
            ".env.example",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        open(
            s,
            PickerKind::File,
            PickerList::Ready(file_items(&files, &["src/auth/token.rs".to_owned()])),
        );
        s.picker.set_query("log");
    }),
    ("slash-commands", |s| {
        let commands = [
            (
                "compact",
                Some("Summarise earlier turns to save space"),
                true,
            ),
            ("review", Some("Review the open changes"), false),
            ("init", Some("Write the project's agent notes"), true),
        ]
        .map(|(name, description, builtin)| CommandInfo {
            name: name.to_owned(),
            description: description.map(str::to_owned),
            builtin,
        });
        open(
            s,
            PickerKind::Command,
            PickerList::Ready(command_items(&commands, &[])),
        );
    }),
];
