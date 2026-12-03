//! What the host reports when the device answers or changes: the camera
//! refused, dictation's words, whether notifications are allowed, a route a
//! notification or a link opened, reduced motion, and the keyboard's motion
//! on a platform that reports only its duration.

use std::sync::Arc;

use super::remote::{RemotePairFailure, RemotePairStep};
use super::{Intent, PhoneState};
use crate::model::Camera;
use crate::platform::{DictationReport, DictationStop, PushPermission};
use crate::route::{Screen, parse_route};

// Why: what becomes of words the recogniser reports after a send ended
// dictation: they are dropped, so they never land in the next message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LateWords {
    Kept,
    Dropped,
}

// Why: the keyboard curve a host reports is read for its duration alone
// (the theme's keyboard spring); 0 is UIKit's ease-in-out, the standard
// curve Android's IME animation also follows.
const STANDARD_CURVE: u32 = 0;

impl PhoneState {
    // Why: the state after a session ends: a fresh one, so nothing of the
    // session (drafts, lists, the greeting, the paired desktop's pages) is
    // drawn for the next person. Only what is the device's carries over: its
    // client and remote join, its settings, the clock a test fixed, the
    // scroll cell the views share, and intents not yet handed on.
    pub(crate) fn forget_session(&mut self) {
        let mut next = Self::offline(self.viewport, Arc::clone(&self.platform));
        next.now = self.now;
        next.fixed_clock = self.fixed_clock;
        next.dark = self.dark;
        next.reduced_motion = self.reduced_motion;
        next.push_permission = self.push_permission;
        next.keyboard_motion = self.keyboard_motion;
        next.locale = self.locale;
        next.settings.look = self.settings.look.clone();
        next.scrolled = self.scrolled.clone();
        next.outbox = std::mem::take(&mut self.outbox);
        next.sent = std::mem::take(&mut self.sent);
        next.announcements = std::mem::take(&mut self.announcements);
        next.client = self.client.take();
        next.remote_join = self.remote_join.take();
        *self = next;
    }

    // Why: the keyboard's next animation as the host reports it before the
    // inset moves: `duration` in seconds and UIKit's `curve` raw value.
    // Docked bottoms then follow the keyboard on it.
    pub const fn set_keyboard_motion(&mut self, duration: f32, curve: u32) {
        let duration = if duration.is_finite() {
            duration.max(0.0)
        } else {
            0.0
        };
        self.keyboard_motion = Some((duration, curve));
    }

    // Why: the keyboard's next animation on a platform that reports its
    // duration and no curve (Android): it follows the standard curve.
    pub const fn set_keyboard_duration(&mut self, duration: f32) {
        self.set_keyboard_motion(duration, STANDARD_CURVE);
    }

    // Why: the device's reduced-motion setting; under it every movement lands
    // at once (`view::view` hands it to the runtime).
    pub const fn set_reduced_motion(&mut self, reduced: bool) {
        self.reduced_motion = reduced;
    }

    // Why: the system refused the camera: the code can only be typed. On
    // the remote pairing page the refusal is that page's failure.
    pub fn pairing_refused(&mut self) {
        if self.remote_pairing() {
            self.remote.step = RemotePairStep::Failed(RemotePairFailure::CameraDenied);
            return;
        }
        self.camera = Camera::Denied;
    }

    // Why: the pairing step's scan: the camera's reason first, then the scan.
    pub const fn scan_pairing(&mut self) {
        self.camera = Camera::Rationale;
    }

    pub fn allow_camera(&mut self) {
        self.camera = Camera::Scanning;
        self.platform.request_pairing_scan();
    }

    // Why: the scanner closed without a code (the person cancelled it), or
    // the person chose to type: the step that asked goes back to the field.
    pub fn type_pairing_code(&mut self) {
        if self.remote_pairing() {
            if self.remote.step == RemotePairStep::Reading {
                self.remote.step = RemotePairStep::Enter;
            }
            return;
        }
        self.camera = Camera::Off;
    }

    pub fn start_dictation(&mut self) {
        self.listening = true;
        self.late_words = LateWords::Kept;
        self.platform.start_dictation();
    }

    // Why: the mic is back at rest as soon as the person asks; the words
    // the recogniser settles on still arrive through `Self::dictation`.
    pub fn stop_dictation(&mut self) {
        self.listening = false;
        self.platform.stop_dictation();
    }

    // Why: a sent draft ends dictation, so later words cannot land in the
    // next message: the recogniser still reports what it settled on after
    // the stop, and that report is dropped.
    pub(super) fn end_dictation(&mut self) {
        self.late_words = LateWords::Dropped;
        if self.listening {
            self.stop_dictation();
        }
    }

    // Why: what the recogniser reported: settled words join the composer's
    // draft; a stop that leaves the person without dictation says why.
    pub fn dictation(&mut self, report: DictationReport) {
        let words = matches!(
            report,
            DictationReport::Listening { .. } | DictationReport::Heard { .. }
        );
        if words && self.late_words == LateWords::Dropped {
            self.listening = false;
            return;
        }
        self.listening = matches!(report, DictationReport::Listening { .. });
        match report {
            DictationReport::Listening { .. }
            | DictationReport::Stopped {
                reason: DictationStop::NothingHeard,
            } => {},
            DictationReport::Heard { words } => {
                let words = words.trim();
                if !words.is_empty() {
                    let draft = self.composer.text.trim_end();
                    let joined = if draft.is_empty() {
                        words.to_owned()
                    } else {
                        format!("{draft} {words}")
                    };
                    self.composer = systemprompt_ui_components::theme::rune::TextEdit::new(joined);
                }
            },
            DictationReport::Stopped {
                reason: DictationStop::NotAvailable,
            } => self.notice = Some("Dictation is not available on this phone.".to_owned()),
            DictationReport::Stopped {
                reason: DictationStop::NoPermission,
            } => {
                self.notice = Some(
                    "Dictation needs the microphone. Allow it in the phone's settings.".to_owned(),
                );
            },
        }
    }

    // Why: whether the app may post notifications, as the device says now. A
    // newly granted permission asks the device for its push token.
    pub fn push_permission(&mut self, permission: PushPermission) {
        let granted_now = permission == PushPermission::Granted
            && self.push_permission != Some(PushPermission::Granted);
        self.push_permission = Some(permission);
        if granted_now && self.admitted.inbox {
            self.platform.request_push_token();
        }
    }

    pub fn request_push_permission(&mut self) {
        self.platform.request_push_permission();
    }

    pub fn open_notification_settings(&mut self) {
        self.platform.open_notification_settings();
    }

    // Why: opens the route a notification or a link names, over its
    // destination so Back lands there. False when it names nothing this
    // phone can open now: signed out, unknown, or not admitted.
    pub fn open_route(&mut self, text: &str) -> bool {
        if self.routes.root() == &Screen::SignIn {
            return false;
        }
        let Some((root, page)) = parse_route(text) else {
            return false;
        };
        let admitted = match &root {
            Screen::Approvals | Screen::Approval(_) => self.admitted.approvals,
            Screen::Runs
            | Screen::Run(_)
            | Screen::StartRun
            | Screen::Schedules
            | Screen::NewSchedule
            | Screen::ScheduleCredentials
            | Screen::Schedule(_) => self.admitted.runs,
            Screen::Inbox => self.admitted.inbox,
            Screen::Documents
            | Screen::Document(_)
            | Screen::Library
            | Screen::LibraryDocument(_)
            | Screen::Knowledge
            | Screen::KnowledgeDocument(_) => self.admitted.documents,
            Screen::Preferences | Screen::Setting(_) => self.admitted.preferences,
            Screen::Chat => self.admitted.chat,
            Screen::Home | Screen::Remote => true,
            Screen::SignIn => false,
        };
        let chat = page == Some(Screen::Chat);
        if !admitted || (chat && !self.admitted.chat) {
            return false;
        }
        self.drawer.close();
        self.confirm_widening = None;
        self.confirm_cancel = false;
        self.routes.reset(root.clone());
        if root == Screen::Schedules {
            self.enter_schedules();
        }
        self.send(Intent::Refresh(root));
        if let Some(id) = text.trim().strip_prefix("inbox/notification/") {
            self.send(Intent::MarkRead(id.to_owned()));
        }
        match page {
            Some(Screen::Approval(id)) => self.open_approval(id),
            Some(Screen::Run(id)) => self.open_run(id),
            Some(Screen::Document(id)) => self.open_document(id),
            Some(Screen::Schedule(id)) => self.open_schedule(&id),
            Some(Screen::Chat) => self.pick_agent(),
            _ => {},
        }
        true
    }
}
