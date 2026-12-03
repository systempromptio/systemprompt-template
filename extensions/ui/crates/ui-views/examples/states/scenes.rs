//! The example's state and one named scene per state of the four views.

use std::sync::OnceLock;

use systemprompt_ui_views::components::drawer::DrawerState;
use systemprompt_ui_views::components::feedback::Tone;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::components::toast::{ToastQueue, ToastSpec};
use systemprompt_ui_views::composer::ComposerState;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::ColumnDrag;
use systemprompt_ui_views::governance::{GovernanceDetail, PageLoad};
use systemprompt_ui_views::notifications::FeedLoad;
use systemprompt_ui_views::notifications::InboxModel;
use systemprompt_ui_views::settings::{
    RuleDraft, SaveBook, SaveState, SettingsSection, ThemeChoice,
};
use systemprompt_ui_views::signin::{AddressProblem, SignInProblem, SignInStage};
use systemprompt_ui_views::transcript::{Load, TranscriptState};

use crate::data;
use crate::session::Sessions;

pub(crate) static CLASS: OnceLock<SizeClass> = OnceLock::new();
pub(crate) static WIDTH: OnceLock<f32> = OnceLock::new();

// Why: which of the four views the main area shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    SignIn,
    Settings,
    Inbox,
    Governance,
}

pub(crate) struct Demo {
    pub(crate) page: Page,
    pub(crate) stage: SignInStage,
    pub(crate) address: TextEdit,
    pub(crate) section: Option<SettingsSection>,
    pub(crate) settings_load: PageLoad,
    // Why: the inbox keeps its last notices offline; the frame says so.
    pub(crate) inbox_offline: bool,
    pub(crate) draft: RuleDraft,
    pub(crate) theme: ThemeChoice,
    pub(crate) saves: SaveBook,
    pub(crate) search: TextEdit,
    pub(crate) governance: GovernanceDetail,
    pub(crate) inbox: InboxModel,
    pub(crate) toasts: ToastQueue,
    pub(crate) drawer: DrawerState,
    pub(crate) columns: ColumnDrag,
    pub(crate) sessions: Sessions,
    pub(crate) transcript: TranscriptState,
    pub(crate) composer: ComposerState,
}

impl Default for Demo {
    fn default() -> Self {
        let sessions = Sessions::new();
        let compact = CLASS.get().is_some_and(|c| c.is_compact());
        Self {
            page: Page::SignIn,
            inbox: data::inbox(FeedLoad::Ready, sessions.open()),
            inbox_offline: false,
            stage: SignInStage::Welcome,
            address: TextEdit::default(),
            section: (!compact).then_some(SettingsSection::Account),
            settings_load: PageLoad::Ready,
            draft: RuleDraft::default(),
            theme: ThemeChoice::System,
            saves: SaveBook::default(),
            search: TextEdit::default(),
            governance: data::governance(PageLoad::Ready),
            toasts: ToastQueue::new(3),
            drawer: DrawerState::default(),
            columns: ColumnDrag::default(),
            sessions,
            transcript: TranscriptState {
                load: Load::Ready,
                ..TranscriptState::default()
            },
            composer: ComposerState {
                model: Some("Claude Sonnet".to_owned()),
                ..ComposerState::default()
            },
        }
    }
}

fn signin(s: &mut Demo, stage: SignInStage) {
    s.page = Page::SignIn;
    s.stage = stage;
}

fn problem(s: &mut Demo, p: SignInProblem) {
    signin(s, SignInStage::Problem(p));
}

const fn settings(s: &mut Demo, section: SettingsSection) {
    s.page = Page::Settings;
    s.section = Some(section);
}

fn inbox(s: &mut Demo, load: FeedLoad) {
    s.page = Page::Inbox;
    s.inbox.load = load;
}

fn governance(s: &mut Demo, load: PageLoad) {
    s.page = Page::Governance;
    s.governance.load = load;
}

pub(crate) type Scene = (&'static str, fn(&mut Demo));

pub(crate) const SCENES: &[Scene] = &[
    ("signin-welcome", |s| signin(s, SignInStage::Welcome)),
    ("signin-instance", |s| {
        signin(
            s,
            SignInStage::Instance {
                checking: false,
                problem: None,
            },
        );
    }),
    ("signin-instance-error", |s| {
        s.address = TextEdit::new("acme.example");
        signin(
            s,
            SignInStage::Instance {
                checking: false,
                problem: Some(AddressProblem::NotAnInstance),
            },
        );
    }),
    ("signin-browser", |s| {
        signin(
            s,
            SignInStage::Browser {
                instance: "Production".to_owned(),
                waiting: false,
                code: None,
            },
        );
    }),
    ("signin-waiting", |s| {
        signin(
            s,
            SignInStage::Browser {
                instance: "Production".to_owned(),
                waiting: true,
                code: Some("KQ7-4MZ".to_owned()),
            },
        );
    }),
    ("signin-success", |s| {
        signin(
            s,
            SignInStage::Success {
                instance: "Production".to_owned(),
            },
        );
    }),
    ("signin-unreachable", |s| {
        problem(
            s,
            SignInProblem::Unreachable {
                address: "acme.systemprompt.io".to_owned(),
            },
        );
    }),
    ("signin-refused", |s| problem(s, SignInProblem::Refused)),
    ("signin-expired", |s| problem(s, SignInProblem::CodeExpired)),
    ("signin-offline", |s| problem(s, SignInProblem::Offline)),
    ("signin-insecure", |s| problem(s, SignInProblem::Insecure)),
    ("signin-no-host", |s| {
        problem(s, SignInProblem::NoHarnessHost);
    }),
    ("signin-not-enabled", |s| {
        problem(s, SignInProblem::NotEnabled);
    }),
    ("settings-list", |s| {
        s.page = Page::Settings;
        s.section = None;
    }),
    ("settings-account", |s| {
        settings(s, SettingsSection::Account);
    }),
    ("settings-models", |s| settings(s, SettingsSection::Models)),
    ("settings-rules", |s| {
        settings(s, SettingsSection::Permissions);
    }),
    ("settings-rules-error", |s| {
        settings(s, SettingsSection::Permissions);
        s.draft.permission = TextEdit::new("web fetch");
        s.draft.tried = true;
    }),
    ("settings-saving", |s| {
        settings(s, SettingsSection::Appearance);
        s.theme = ThemeChoice::Dark;
        s.saves.set("scheme", SaveState::Saving);
    }),
    ("settings-rolled-back", |s| {
        settings(s, SettingsSection::Appearance);
        s.saves.set(
            "scheme",
            SaveState::Refused {
                cause: "The organisation policy fixes the colour scheme".to_owned(),
            },
        );
    }),
    ("settings-shortcuts", |s| {
        settings(s, SettingsSection::Shortcuts);
    }),
    ("settings-about", |s| settings(s, SettingsSection::About)),
    ("settings-loading", |s| {
        settings(s, SettingsSection::Account);
        s.settings_load = PageLoad::Loading;
    }),
    ("settings-failed", |s| {
        settings(s, SettingsSection::Account);
        s.settings_load = PageLoad::Failed {
            cause: "The instance did not answer".to_owned(),
        };
    }),
    ("settings-refused", |s| {
        settings(s, SettingsSection::Permissions);
        s.settings_load = PageLoad::Refused(data::refusal(
            "settings",
            "every setting on managed devices",
        ));
    }),
    ("governance-ready", |s| governance(s, PageLoad::Ready)),
    ("governance-loading", |s| governance(s, PageLoad::Loading)),
    ("governance-failed", |s| {
        governance(
            s,
            PageLoad::Failed {
                cause: "The audit log did not answer".to_owned(),
            },
        );
    }),
    ("governance-offline", |s| governance(s, PageLoad::Offline)),
    ("governance-refused", |s| {
        governance(
            s,
            PageLoad::Refused(data::refusal("audit", "the audit log of every session")),
        );
    }),
    ("inbox-ready", |s| inbox(s, FeedLoad::Ready)),
    ("inbox-loading", |s| inbox(s, FeedLoad::Loading)),
    ("inbox-empty", |s| {
        inbox(s, FeedLoad::Ready);
        s.inbox.notices.clear();
        s.inbox.unread = 0;
        s.inbox.more = false;
    }),
    ("inbox-failed", |s| {
        inbox(
            s,
            FeedLoad::Failed {
                cause: "The inbox did not answer".to_owned(),
            },
        );
    }),
    ("inbox-offline", |s| {
        inbox(s, FeedLoad::Ready);
        s.inbox_offline = true;
    }),
    ("inbox-refused", |s| {
        inbox(
            s,
            FeedLoad::Refused {
                reason: "Notifications are not available on this device.".to_owned(),
            },
        );
    }),
    ("inbox-toast", |s| {
        inbox(s, FeedLoad::Ready);
        s.toasts.push(
            ToastSpec::new(Tone::Warning, "Approval needed")
                .description("bash wants to run terraform apply in infra/")
                .undo("Open"),
            0.0,
        );
    }),
];
