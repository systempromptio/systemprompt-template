// The inbox test host: the inbox model, the toast queue and the subject a
// notice opened. An opened session draws a stand-in header whose title
// carries the frame's shared title id, the one the row's title carries, so
// the open has somewhere to fly to.

use systemprompt_engine::store::{IdClock, SessionId};
use systemprompt_harness::client::screen::governance::Ago;
use systemprompt_harness::client::screen::sidebar::DayBucket;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col, row, text};
use systemprompt_ui_views::components::theme::{Embedded, Tokens};
use systemprompt_ui_views::components::toast::ToastQueue;
use systemprompt_ui_views::frame::{SizeClass, shared_title};
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::notifications::{
    InboxModel, Notice, NotificationIntent, Subject, inbox, toasts,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::tokens;

pub struct InboxApp {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub model: InboxModel,
    pub queue: ToastQueue,
    pub opened: Option<SessionId>,
    pub intents: Vec<NotificationIntent>,
}

fn notice(id: &str, title: &str, day: DayBucket, ago: Ago, subject: Subject) -> Notice {
    Notice {
        id: RowRef(id.to_owned()),
        title: title.to_owned(),
        body: format!("{title}: the details"),
        day,
        ago,
        unread: true,
        subject,
    }
}

pub fn model(load: PageLoad) -> InboxModel {
    let session = SessionId::mint(&IdClock::new());
    InboxModel {
        load,
        notices: vec![
            notice(
                "n1",
                "Run finished",
                DayBucket::Today,
                Ago::Minutes(4),
                Subject::Session(session),
            ),
            notice(
                "n2",
                "Approval needed",
                DayBucket::Today,
                Ago::Hours(1),
                Subject::Approval(RowRef("call-7".to_owned())),
            ),
            Notice {
                unread: false,
                ..notice(
                    "n3",
                    "Document shared",
                    DayBucket::Yesterday,
                    Ago::Days(1),
                    Subject::Document(RowRef("doc-2".to_owned())),
                )
            },
        ],
        unread: 2,
        capped: false,
        more: true,
    }
}

impl InboxApp {
    pub fn new(brand: Embedded, dark: bool, size: SizeClass) -> Self {
        Self {
            brand,
            dark,
            size,
            model: model(PageLoad::Ready),
            queue: ToastQueue::new(3),
            opened: None,
            intents: Vec::new(),
        }
    }

    pub fn tokens(&self) -> &'static Tokens {
        tokens(self.brand, self.dark)
    }
}

pub fn apply(app: &mut InboxApp, intent: NotificationIntent) {
    if let NotificationIntent::Open(id) = &intent
        && let Some(notice) = app.model.notices.iter().find(|n| n.id == *id)
        && let Subject::Session(session) = &notice.subject
    {
        app.opened = Some(session.clone());
    }
    app.intents.push(intent);
}

fn open_toast(app: &mut InboxApp, _: u64) {
    app.intents
        .push(NotificationIntent::Open(RowRef("toast".to_owned())));
}

pub fn view(app: &InboxApp, _: &mut Cx<InboxApp>) -> El {
    let t = app.tokens();
    let page = match &app.opened {
        Some(id) => col()
            .key("session")
            .w_full()
            .h_full()
            .fill(t.kit.c.layer_01)
            .padding(t.layout.space.md)
            .child(
                row().child(
                    text("Run finished")
                        .key("header-title")
                        .font(t.headings.heading)
                        .color(t.kit.c.text_base)
                        .matched(shared_title(id))
                        .matched_motion(
                            t.motion
                                .morph
                                .with_duration(t.motion.morph.duration * FLIGHT_SCALE),
                        ),
                ),
            ),
        None => inbox(t, &app.model, app.size, apply),
    };
    col()
        .key("inbox-host")
        .w_full()
        .h_full()
        .child(page)
        .child(toasts(
            t,
            &app.queue,
            |a: &mut InboxApp| &mut a.queue,
            open_toast,
        ))
}

// The session header is to take the same flight spring the row does
// (reported for the frame lane); this stand-in mirrors it.
const FLIGHT_SCALE: f32 = 2.0;
