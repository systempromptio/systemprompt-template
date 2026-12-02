// The credentials pane's test host: a held Git token, an expired MCP
// token, the managed sign-in, and two routines to grant one to.

use systemprompt_ui_views::components::theme::rune::{Cx, El};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::scheduled::credentials::{
    CredentialHealth, CredentialKind, CredentialsHost, CredentialsLoad, CredentialsPane,
    CredentialsRequest, GrantTarget, HeldCredential, credentials_pane,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::{BRAND, tokens};

pub(crate) struct CredentialsApp {
    pub pane: CredentialsPane,
    pub size: SizeClass,
    pub requests: Vec<CredentialsRequest>,
}

impl CredentialsHost for CredentialsApp {
    fn credentials_pane(&mut self) -> &mut CredentialsPane {
        &mut self.pane
    }

    fn credentials_request(&mut self, request: CredentialsRequest) {
        self.requests.push(request);
    }
}

fn held(id: &str, name: &str, kind: CredentialKind, health: CredentialHealth) -> HeldCredential {
    HeldCredential {
        id: RowRef(id.to_owned()),
        name: name.to_owned(),
        kind,
        health,
        managed: id == "managed",
        used_by: vec!["Weekly summary".to_owned()],
    }
}

pub(crate) fn pane() -> CredentialsPane {
    CredentialsPane {
        load: CredentialsLoad::Ready,
        items: vec![
            held(
                "managed",
                "sp-gateway",
                CredentialKind::Generic,
                CredentialHealth::Ready,
            ),
            held(
                "c1",
                "github",
                CredentialKind::GitToken,
                CredentialHealth::Ready,
            ),
            held(
                "c2",
                "old-mcp",
                CredentialKind::McpToken,
                CredentialHealth::Expired,
            ),
            held(
                "c3",
                "gone",
                CredentialKind::McpUrl,
                CredentialHealth::Missing,
            ),
        ],
        routines: vec![
            GrantTarget {
                id: RowRef("r1".to_owned()),
                name: "Weekly summary".to_owned(),
            },
            GrantTarget {
                id: RowRef("r2".to_owned()),
                name: "Nightly triage".to_owned(),
            },
        ],
        ..CredentialsPane::default()
    }
}

pub(crate) fn app(pane: CredentialsPane, size: SizeClass) -> CredentialsApp {
    CredentialsApp {
        pane,
        size,
        requests: Vec::new(),
    }
}

pub(crate) fn view(app: &CredentialsApp, _: &mut Cx<CredentialsApp>) -> El {
    let t = tokens(BRAND, false);
    let mut layer = Vec::new();
    let page = credentials_pane::<CredentialsApp>(t, &app.pane, app.size, &mut layer);
    root(page, layer)
}
