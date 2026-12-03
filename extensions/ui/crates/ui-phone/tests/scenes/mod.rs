// Fixtures for the look tests and the pictures: every screen with rich
// content, so a contrast walk or a picture sees each surface and tier.

#![allow(dead_code, reason = "each test module uses its own part")]

pub(crate) mod brain;
pub(crate) mod drive;
pub(crate) mod governance;
pub(crate) mod knowledge;
pub(crate) mod scheduled;

use systemprompt_identifiers::CallId;
use systemprompt_ui_phone::components::locale::Elapsed;
use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::model::{
    EventLine, ListPhase, SignInStage, Suggestion, Tone,
};
use systemprompt_ui_phone::state::remote::{PhoneRemoteLoad, RemoteScreen};
use systemprompt_ui_phone::{Destination, PhoneState, PushPermission, Screen};
use systemprompt_ui_sections::approvals::ApprovalsIntent;
use systemprompt_ui_sections::approvals::model::{
    Decision, RecentApproval, RecentOutcome, Widening,
};
use systemprompt_ui_sections::conversation::model::{SessionKind, SessionRow, SessionStanding};
use systemprompt_ui_sections::conversation::transcript::Turn;
use systemprompt_ui_sections::notifications::model::NoticeDay;
use systemprompt_ui_sections::notifications::{NoticesProblem, PushStanding};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_sections::settings::{SettingsIntent, SettingsSection};

use crate::support::{
    COMPACT, approval, context, mine, minutes_ago, notice, open, open_chat, phone, reply, row_of,
    run_row, session_row, signed_in, tools, with_agents, with_approvals, with_inbox, with_sessions,
};

const REPLY: &str = "The stream drops because `stream.ts` only reconnects on an **error** event.\n\n```ts\nconst QUIET_MS = 25_000\n```\n\nTreat silence as failure and reconnect with backoff.";

fn session(n: u8, title: &str, standing: SessionStanding, minutes: i64) -> SessionRow {
    SessionRow {
        standing,
        ..session_row(n, title, "builder", minutes)
    }
}

pub(crate) fn home() -> PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    with_agents(&mut state, &["builder", "writer"]);
    state.home.suggestions = vec![
        Suggestion {
            destination: Destination::Approvals,
            label: "Approvals".to_owned(),
            count: 2,
        },
        Suggestion {
            destination: Destination::Inbox,
            label: "Inbox".to_owned(),
            count: 3,
        },
        Suggestion {
            destination: Destination::Runs,
            label: "Runs".to_owned(),
            count: 0,
        },
    ];
    with_approvals(&mut state, vec![approval("a1", 5), approval("a2", 9)]);
    let mut yesterday = notice(
        "n4",
        "Approval needed",
        "builder wants to edit src/lib.rs",
        60 * 26,
        true,
    );
    yesterday.day = NoticeDay::Yesterday;
    with_inbox(
        &mut state,
        vec![
            notice("n1", "Run finished", "Fix the build finished", 3, true),
            notice(
                "n2",
                "Mentioned you",
                "ada: can you look at this",
                80,
                false,
            ),
            notice(
                "n3",
                "Schedule ran",
                "Weekday triage finished with two findings worth a look",
                60 * 5,
                true,
            ),
            yesterday,
        ],
    );
    state.runs.rows = vec![run_row(1, 2)];
    let running = SessionRow {
        kind: SessionKind::Run,
        ..session(1, "Fix the build 1", SessionStanding::Running, 2)
    };
    let waiting = SessionStanding::Waiting;
    with_sessions(
        &mut state,
        vec![
            running,
            session(3, "Fix flaky reconnect in the event stream", waiting, 30),
            session(
                4,
                "Sidebar shows stale session titles",
                SessionStanding::Done,
                60 * 20,
            ),
            session(5, "Migrate config loader", SessionStanding::Idle, 60 * 50),
        ],
    );
    state.conversation.suggestions = vec![
        "Summarise what changed since yesterday".to_owned(),
        "Find the flaky tests".to_owned(),
        "Draft the release notes".to_owned(),
    ];
    state
}

// A phone just signed in: nothing waits and nothing is recent.
pub(crate) fn home_empty() -> PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    with_agents(&mut state, &["builder"]);
    state
}

// An instance that does not offer chat: the composer stays and says why.
pub(crate) fn home_no_chat() -> PhoneState {
    let mut state = home();
    state.admitted.chat = false;
    with_agents(&mut state, &[]);
    state
}

pub(crate) fn drawer() -> PhoneState {
    let mut state = home();
    state.drawer.open();
    state
}

pub(crate) fn drawer_search() -> PhoneState {
    let mut state = drawer();
    state.conversation.search = TextEdit::new("sidebar");
    state
}

pub(crate) fn remote() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Remote);
    state.remote.load = PhoneRemoteLoad::Ready;
    state
}

pub(crate) fn remote_pair() -> PhoneState {
    let mut state = remote();
    state.remote.screen = RemoteScreen::Pair;
    state
}

// A live phone's first frames, before the client has answered.
pub(crate) fn launch() -> PhoneState {
    let (mut state, _) = phone(COMPACT);
    state.signin = SignInStage::Launching;
    state
}

pub(crate) fn conversation() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Home);
    state.routes.push(Screen::Chat);
    open_chat(
        &mut state,
        vec![
            mine(
                "The event stream drops after the laptop sleeps. Can you find out why?",
                3,
            ),
            tools(&["read", "grep"]),
            reply(REPLY, true),
            mine("Fix it", 1),
            reply("Editing `stream.ts` now", false),
        ],
    );
    let chat = open(&mut state);
    chat.conversation = Some(row_of(3));
    "Fix flaky reconnect in the event stream".clone_into(&mut chat.title);
    chat.turn = Turn::Streaming;
    chat.held = vec![approval("c9", 10)];
    state
}

// The tool calls of the first reply disclosed.
pub(crate) fn conversation_tools() -> PhoneState {
    let mut state = listening();
    state.listening = false;
    state.conversation.tools_open = vec![1];
    state
}

// A finished reply and the mic listening for the next message.
pub(crate) fn listening() -> PhoneState {
    let mut state = conversation();
    let chat = open(&mut state);
    chat.lines.truncate(3);
    chat.turn = Turn::Idle;
    chat.held.clear();
    state.listening = true;
    state
}

// The reader scrolled up while a reply streams: the way back to the newest.
pub(crate) fn conversation_reading() -> PhoneState {
    let mut state = conversation();
    state.conversation.follow =
        systemprompt_ui_sections::conversation::Follow::Reading { unseen: true };
    state
}

pub(crate) fn agent_sheet() -> PhoneState {
    let mut state = home();
    state.conversation.sheet = Some(systemprompt_ui_sections::conversation::ComposerSheet::Agents);
    state
}

pub(crate) fn message_sheet() -> PhoneState {
    let mut state = listening();
    state.listening = false;
    state.conversation.message_menu = Some(2);
    state
}

pub(crate) fn agents() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Chat);
    state
}

pub(crate) fn approvals() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Approvals);
    if let Some(queue) = state.approvals.queue.as_mut() {
        queue.recent = vec![RecentApproval {
            call: RowRef("a0".to_owned()),
            tool: "deploy".to_owned(),
            summary: "Deploy to staging".to_owned(),
            outcome: RecentOutcome::Decided(Decision::Allowed),
            by: Some("ada".to_owned()),
            ago: Elapsed::Minutes(40),
        }];
    }
    state
}

pub(crate) fn approvals_empty() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Approvals);
    with_approvals(&mut state, Vec::new());
    state
}

pub(crate) fn widening() -> PhoneState {
    let mut state = home();
    let mut wide = approval("a1", 5);
    wide.widening = Some(Widening::Path {
        path: "/srv/data".to_owned(),
        write: true,
    });
    with_approvals(&mut state, vec![wide]);
    state.routes.reset(Screen::Approvals);
    state.routes.push(Screen::Approval(CallId::new("a1")));
    state.approvals.opened = Some(RowRef("a1".to_owned()));
    state.approvals_intent(ApprovalsIntent::Allow(RowRef("a1".to_owned())));
    state
}

pub(crate) fn request() -> PhoneState {
    let mut state = approvals();
    state.routes.push(Screen::Approval(CallId::new("a1")));
    state
}

pub(crate) fn runs() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Runs);
    state.runs.phase = ListPhase::Content;
    let mut done = run_row(2, 90);
    "Completed".clone_into(&mut done.state);
    done.tone = Tone::Good;
    state.runs.rows = vec![run_row(1, 2), done];
    state.runs.has_more = true;
    state
}

pub(crate) fn run() -> PhoneState {
    let mut state = runs();
    state.routes.push(Screen::Run(context(1)));
    state.run.id = Some(context(1));
    state.run.phase = ListPhase::Content;
    state.run.header = Some(run_row(1, 2));
    state.run.events = vec![
        EventLine {
            seq: 1,
            kind: "Step".to_owned(),
            text: "Plan the change".to_owned(),
            at: minutes_ago(3),
        },
        EventLine {
            seq: 2,
            kind: "Message".to_owned(),
            text: "Done".to_owned(),
            at: minutes_ago(2),
        },
    ];
    state
}

pub(crate) fn start() -> PhoneState {
    let mut state = runs();
    state.open_start();
    state.start_draft.prompt = TextEdit::new("Upgrade the lockfile and run the tests");
    state
}

pub(crate) fn inbox() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Inbox);
    state
}

pub(crate) fn inbox_empty() -> PhoneState {
    let mut state = inbox();
    with_inbox(&mut state, Vec::new());
    state
}

pub(crate) fn inbox_push_ask() -> PhoneState {
    let mut state = inbox();
    state.push_permission(PushPermission::NotAsked);
    state
}

pub(crate) fn inbox_push_failed() -> PhoneState {
    let mut state = inbox();
    state.notifications.push = Some(PushStanding::Failed {
        problem: NoticesProblem::Unreachable,
        can_register: true,
    });
    state
}

pub(crate) fn notice_detail() -> PhoneState {
    let mut state = inbox();
    state.routes.push(Screen::Notice("n3".to_owned()));
    state
}

pub(crate) fn preferences() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Preferences);
    state.preferences.phase = ListPhase::Content;
    "acme.example".clone_into(&mut state.preferences.instance);
    "0.87.0".clone_into(&mut state.preferences.version);
    "ios 70".clone_into(&mut state.preferences.build);
    "0.87.0".clone_into(&mut state.preferences.core_version);
    state
}

fn setting(section: SettingsSection) -> PhoneState {
    let mut state = preferences();
    state.routes.push(Screen::Setting(section));
    state
}

pub(crate) fn appearance() -> PhoneState {
    setting(SettingsSection::Appearance)
}

pub(crate) fn account() -> PhoneState {
    setting(SettingsSection::Account)
}

fn settings_models() -> PhoneState {
    setting(SettingsSection::Models)
}

fn settings_agents() -> PhoneState {
    setting(SettingsSection::Agents)
}

fn settings_servers() -> PhoneState {
    setting(SettingsSection::Servers)
}

fn permissions() -> PhoneState {
    setting(SettingsSection::Permissions)
}

fn notifications() -> PhoneState {
    let mut state = setting(SettingsSection::Notifications);
    state.push_permission = Some(PushPermission::Granted);
    state.preferences.notifications = true;
    state
}

fn updates() -> PhoneState {
    setting(SettingsSection::Updates)
}

// The copy a phone cannot make, said at the top of the page.
fn about() -> PhoneState {
    let mut state = setting(SettingsSection::About);
    state.refresh_settings();
    state.settings_intent(SettingsIntent::CopyDiagnostics);
    state
}

fn instances_sheet() -> PhoneState {
    let mut state = account();
    state.refresh_settings();
    state.settings_intent(SettingsIntent::ShowInstances);
    state
}

fn sign_out_sheet() -> PhoneState {
    let mut state = account();
    state.refresh_settings();
    state.settings_intent(SettingsIntent::AskSignOut);
    state
}

pub(crate) fn sign_in() -> PhoneState {
    let (mut state, _) = phone(COMPACT);
    state.address = TextEdit::new("");
    state
}

// A scene builds its state afresh each time it is drawn.
pub(crate) type Scene = fn() -> PhoneState;

// Every scene by name.
pub(crate) const ALL: &[(&str, Scene)] = &[
    ("home", home),
    ("home-empty", home_empty),
    ("home-no-chat", home_no_chat),
    ("launch", launch),
    ("drawer", drawer),
    ("drawer-search", drawer_search),
    ("remote", remote),
    ("remote-pair", remote_pair),
    ("chat", conversation),
    ("listening", listening),
    ("chat-tools", conversation_tools),
    ("chat-reading", conversation_reading),
    ("chat-agent-sheet", agent_sheet),
    ("chat-message-sheet", message_sheet),
    ("agents", agents),
    ("approvals", approvals),
    ("approvals-empty", approvals_empty),
    ("approval", request),
    ("approval-widening", widening),
    ("runs", runs),
    ("run", run),
    ("start", start),
    ("schedules", scheduled::schedules),
    ("schedules-loading", scheduled::schedules_loading),
    ("schedules-empty", scheduled::schedules_empty),
    ("schedules-error", scheduled::schedules_error),
    ("schedules-menu", scheduled::schedules_menu),
    ("schedules-refused", scheduled::schedules_refused),
    ("schedule", scheduled::schedule),
    ("schedule-delete", scheduled::schedule_delete),
    ("new-schedule", scheduled::new_schedule),
    ("edit-schedule", scheduled::edit_schedule),
    ("schedules-failing", scheduled::schedules_failing),
    ("new-schedule-zone", scheduled::new_schedule_zone),
    ("new-schedule-blank", scheduled::new_schedule_blank),
    ("new-schedule-cron", scheduled::new_schedule_cron),
    ("new-schedule-refused", scheduled::new_schedule_refused),
    ("brain", brain::brain),
    ("brain-loading", brain::brain_loading),
    ("brain-more", brain::brain_more),
    ("brain-empty", brain::brain_empty),
    ("brain-disabled", brain::brain_disabled),
    ("brain-failed", brain::brain_failed),
    ("brain-stale", brain::brain_stale),
    ("brain-filter", brain::brain_filter),
    ("brain-review", brain::brain_review),
    ("brain-review-empty", brain::brain_review_empty),
    ("brain-fact", brain::brain_fact),
    ("brain-fact-dispute", brain::brain_fact_dispute),
    ("brain-fact-edit", brain::brain_fact_edit),
    ("brain-fact-erase", brain::brain_fact_erase),
    ("brain-enter", brain::brain_enter),
    ("knowledge", knowledge::knowledge),
    ("knowledge-loading", knowledge::knowledge_loading),
    ("knowledge-space", knowledge::knowledge_space),
    ("knowledge-new", knowledge::knowledge_new),
    ("knowledge-search", knowledge::knowledge_search),
    ("knowledge-failed", knowledge::knowledge_failed),
    ("knowledge-withheld", knowledge::knowledge_withheld),
    ("knowledge-page", knowledge::knowledge_page),
    ("knowledge-page-read-only", knowledge::knowledge_page_read_only),
    ("knowledge-page-edit", knowledge::knowledge_page_edit),
    ("knowledge-page-bin", knowledge::knowledge_page_bin),
    ("governance", governance::governance),
    ("governance-loading", governance::governance_loading),
    ("governance-more", governance::governance_more),
    ("governance-empty", governance::governance_empty),
    ("governance-denied", governance::governance_denied),
    ("governance-filter", governance::governance_filter),
    ("governance-decision", governance::governance_decision),
    ("governance-withheld", governance::governance_withheld),
    ("governance-failed", governance::governance_failed),
    ("governance-stale", governance::governance_stale),
    ("inbox", inbox),
    ("inbox-empty", inbox_empty),
    ("inbox-push-ask", inbox_push_ask),
    ("inbox-push-failed", inbox_push_failed),
    ("notice", notice_detail),
    ("drive", drive::drive),
    ("drive-loading", drive::drive_loading),
    ("drive-empty", drive::drive_empty),
    ("drive-error", drive::drive_error),
    ("drive-folder", drive::drive_folder),
    ("drive-menu", drive::drive_menu),
    ("drive-create", drive::drive_create),
    ("drive-rename", drive::drive_rename),
    ("drive-trash", drive::drive_trash),
    ("drive-refused", drive::drive_refused),
    ("drive-markdown", drive::drive_markdown),
    ("drive-text", drive::drive_text),
    ("drive-page", drive::drive_page),
    ("drive-document-loading", drive::drive_document_loading),
    ("drive-no-preview", drive::drive_no_preview),
    ("drive-comments", drive::drive_comments),
    ("drive-revisions", drive::drive_revisions),
    ("drive-share", drive::drive_share),
    ("preferences", preferences),
    ("appearance", appearance),
    ("account", account),
    ("settings-models", settings_models),
    ("settings-agents", settings_agents),
    ("settings-servers", settings_servers),
    ("permissions", permissions),
    ("notifications", notifications),
    ("updates", updates),
    ("about", about),
    ("instances-sheet", instances_sheet),
    ("sign-out-sheet", sign_out_sheet),
    ("signin", sign_in),
];
