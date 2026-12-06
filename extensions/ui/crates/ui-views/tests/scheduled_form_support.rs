// The routine form's test host: the form, the size it is drawn at, and
// what it asked the host to do.

use chrono::{DateTime, TimeZone, Utc};
use systemprompt_ui_views::components::theme::rune::{Cx, El};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::scheduled::credentials::{CredentialHealth, CredentialKind};
use systemprompt_ui_views::scheduled::form::{
    CloudFarm, FormAgent, FormChoices, FormCredential, OptionChoices, RoutineForm, RoutineFormHost,
    RoutineFormRequest, routine_form,
};

use crate::views_support::{BRAND, tokens};

pub(crate) struct FormApp {
    pub form: RoutineForm,
    pub size: SizeClass,
    pub dark: bool,
    pub requests: Vec<RoutineFormRequest>,
}

impl RoutineFormHost for FormApp {
    fn routine_form(&mut self) -> &mut RoutineForm {
        &mut self.form
    }

    fn routine_form_request(&mut self, request: RoutineFormRequest) {
        self.requests.push(request);
    }
}

pub(crate) fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 2, 8, 30, 0)
        .single()
        .unwrap_or_default()
}

pub(crate) fn choices() -> FormChoices {
    FormChoices {
        agents: vec![
            FormAgent {
                id: "developer".to_owned(),
                name: "Developer".to_owned(),
            },
            FormAgent {
                id: "writer".to_owned(),
                name: "Writer".to_owned(),
            },
        ],
        agent_required: false,
        models: vec!["claude-opus".to_owned(), "claude-haiku".to_owned()],
        credentials: vec![
            FormCredential {
                name: "github".to_owned(),
                kind: CredentialKind::GitToken,
                health: CredentialHealth::Ready,
                attached: false,
            },
            FormCredential {
                name: "old-mcp".to_owned(),
                kind: CredentialKind::McpToken,
                health: CredentialHealth::Expired,
                attached: false,
            },
        ],
        cloud: CloudFarm::Available,
        max_rows: 8,
        options: OptionChoices::default(),
    }
}

pub(crate) fn fresh() -> RoutineForm {
    RoutineForm::create(choices(), "Europe/Amsterdam", now(), 5)
}

pub(crate) fn app(form: RoutineForm, size: SizeClass) -> FormApp {
    FormApp {
        form,
        size,
        dark: false,
        requests: Vec::new(),
    }
}

pub(crate) fn view(app: &FormApp, _: &mut Cx<FormApp>) -> El {
    let t = tokens(BRAND, app.dark);
    let mut layer = Vec::new();
    let page = routine_form::<FormApp>(t, &app.form, app.size, &mut layer);
    root(page, layer)
}
