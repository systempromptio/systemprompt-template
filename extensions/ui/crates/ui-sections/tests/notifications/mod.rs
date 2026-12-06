// Notifications' reducer under a recording port: every request the section
// hands its host is kept in order, and nothing is carried out.

mod answers;
mod intents;

use systemprompt_ui_components::locale::Elapsed;
use systemprompt_ui_sections::notifications::model::{Notice, NoticeDay, NoticeMark, Subject};
use systemprompt_ui_sections::notifications::{
    Feed, FeedStanding, NoticesProblem, NotificationIntent, NotificationsAnswer,
    NotificationsAsked, NotificationsPort, NotificationsRequest, NotificationsState, Provenance,
    answer, dispatch,
};
use systemprompt_ui_sections::row::RowRef;

#[derive(Debug, Default)]
pub(crate) struct Fake {
    pub state: NotificationsState,
    pub asked: Vec<NotificationsRequest>,
    // A host that refuses every mark and push press from inside the request,
    // as one that cannot serve it does.
    pub refuses: Option<NoticesProblem>,
}

impl NotificationsPort for Fake {
    fn notifications(&mut self) -> &mut NotificationsState {
        &mut self.state
    }

    fn request(&mut self, request: NotificationsRequest) {
        let asked = match &request {
            NotificationsRequest::Mark(scope) => Some(NotificationsAsked::Mark(scope.clone())),
            NotificationsRequest::Push(ask) => Some(NotificationsAsked::Push(*ask)),
            _ => None,
        };
        self.asked.push(request);
        if let Some((problem, asked)) = self.refuses.clone().zip(asked) {
            answer(self, NotificationsAnswer::Refused { asked, problem });
        }
    }
}

impl Fake {
    // A section whose first read answered with these notices: (id, unread).
    pub(crate) fn read(notices: &[(&str, bool)]) -> Self {
        let mut fake = Self::default();
        fake.hear(NotificationsAnswer::Feed(Box::new(feed(notices))));
        fake
    }

    pub(crate) fn press(&mut self, intent: NotificationIntent) -> Vec<NotificationsRequest> {
        dispatch(self, intent);
        std::mem::take(&mut self.asked)
    }

    pub(crate) fn hear(&mut self, heard: NotificationsAnswer) -> Vec<NotificationsRequest> {
        answer(self, heard);
        std::mem::take(&mut self.asked)
    }

    pub(crate) fn mark(&self, id: &str) -> NoticeMark {
        self.state.mark(&at(id))
    }
}

pub(crate) fn at(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

pub(crate) fn notice(id: &str, unread: bool) -> Notice {
    Notice {
        id: at(id),
        title: format!("Notice {id}"),
        body: "It finished.".to_owned(),
        day: NoticeDay::Today,
        ago: Elapsed::Minutes(3),
        unread,
        subject: Subject::Feed,
        from: Provenance::default(),
    }
}

pub(crate) fn feed(notices: &[(&str, bool)]) -> Feed {
    Feed {
        notices: notices
            .iter()
            .map(|(id, unread)| notice(id, *unread))
            .collect(),
        unread: u64::try_from(notices.iter().filter(|(_, unread)| *unread).count())
            .unwrap_or(u64::MAX),
        capped: false,
        more: false,
        standing: FeedStanding::Live,
    }
}

pub(crate) fn said(words: &str) -> NoticesProblem {
    NoticesProblem::Said(words.to_owned())
}
