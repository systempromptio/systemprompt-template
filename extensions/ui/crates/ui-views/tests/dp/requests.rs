// The requests the dock tests raise: a permission request, a question with
// three options, and a session waiting on one approval.

use systemprompt_models::session::permission::PermissionRequest;
use systemprompt_models::session::run::{Question, QuestionOption};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::docks::PendingQuestion;

use crate::dp::{DpHost, fixture};

pub(crate) fn request(title: &str, pattern: &str, always: &[&str]) -> PermissionRequest {
    PermissionRequest {
        permission: "read".to_owned(),
        patterns: vec![pattern.to_owned()],
        always: always.iter().map(|s| (*s).to_owned()).collect(),
        title: title.to_owned(),
        metadata: systemprompt_models::session::JsonMap::new().into(),
    }
}

pub(crate) fn question(call: &str, multiple: bool) -> PendingQuestion {
    let opt = |label: &str, description: &str| QuestionOption {
        label: label.to_owned(),
        description: description.to_owned(),
    };
    PendingQuestion::new(
        call,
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
    )
}

impl DpHost {
    // A session waiting on one approval: the transcript holds its rows and
    // the dock holds the request.
    pub(crate) fn approval(brand: Embedded, dark: bool, size: (f32, f32)) -> (Self, String) {
        let (convo, state) = fixture::approval();
        let pending = &convo.approvals[0];
        let mut request = pending.request.clone();
        request.always = vec![".env".to_owned(), "*.env".to_owned()];
        let call = pending.call.clone();
        let mut host = Self::new(brand, dark, size);
        host.transcript = state;
        host.dock.push_approval(call.clone(), request);
        crate::dp::sync_held(&mut host);
        (host, call)
    }
}
