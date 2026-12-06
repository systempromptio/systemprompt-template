// The inbox test host: the inbox model, the toast queue and the subject a
// notice opened. An opened session draws a stand-in header in place of the
// inbox, at once.

use systemprompt_ui_views::components::locale::Elapsed;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col, row, text};
use systemprompt_ui_views::components::theme::{Embedded, Tokens};
use systemprompt_ui_views::components::toast::ToastQueue;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::notifications::{
    FeedLoad, InboxModel, Notice, NoticeDay, NotificationIntent, Subject, inbox, toasts,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::tokens;

pub(crate) struct InboxApp {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub model: InboxModel,
    pub queue: ToastQueue,
    pub opened: Option<RowRef>,
    pub intents: Vec<NotificationIntent>,
}

fn notice(id: &str, title: &str, day: NoticeDay, ago: Elapsed, subject: Subject) -> Notice {
    Notice {
        id: RowRef(id.to_owned()),
        title: title.to_owned(),
        body: format!("{title}: the details"),
        day,
        ago,
        unread: true,
        subject,
        from: systemprompt_ui_views::notifications::Provenance::default(),
    }
}

pub(crate) fn model(load: FeedLoad) -> InboxModel {
    let session = RowRef("ses_run".to_owned());
    InboxModel {
        load,
        notices: vec![
            notice(
                "n1",
                "Run finished",
                NoticeDay::Today,
                Elapsed::Minutes(4),
                Subject::Session(session),
            ),
            notice(
                "n2",
                "Approval needed",
                NoticeDay::Today,
                Elapsed::Hours(1),
                Subject::Approval(RowRef("call-7".to_owned())),
            ),
            Notice {
                unread: false,
                ..notice(
                    "n3",
                    "Document shared",
                    NoticeDay::Yesterday,
                    Elapsed::Days(1),
                    Subject::Document(RowRef("doc-2".to_owned())),
                )
            },
        ],
        unread: 2,
        capped: false,
        more: true,
        ..InboxModel::default()
    }
}

impl InboxApp {
    pub(crate) fn new(brand: Embedded, dark: bool, size: SizeClass) -> Self {
        Self {
            brand,
            dark,
            size,
            model: model(FeedLoad::Ready),
            queue: ToastQueue::new(3),
            opened: None,
            intents: Vec::new(),
        }
    }

    pub(crate) fn tokens(&self) -> &'static Tokens {
        tokens(self.brand, self.dark)
    }
}

pub(crate) fn apply(app: &mut InboxApp, intent: NotificationIntent) {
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

pub(crate) fn view(app: &InboxApp, _: &mut Cx<InboxApp>) -> El {
    let t = app.tokens();
    let page = match &app.opened {
        Some(_) => col()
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
                        .color(t.kit.c.text_base),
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
