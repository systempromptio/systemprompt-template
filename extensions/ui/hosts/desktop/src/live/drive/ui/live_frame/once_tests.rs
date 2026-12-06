//! Consent asked once: a page allowed once asks again when another page opens.

use systemprompt_identifiers::DocumentId;
use systemprompt_models::documents::live_pages::ConsentDecision;
use systemprompt_ui_views::drive::live_page::LiveIntent;

use super::super::super::super::tests::signed_in;
use super::super::super::super::{Effect, LiveApp};
use super::super::DriveUiEffect;
use super::flow::{intent, opened};
use super::{LiveCall, LiveConsent};

fn calls(app: &mut LiveApp) -> Vec<LiveCall> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::DriveUi(DriveUiEffect::Live(call)) => Some(call),
            _ => None,
        })
        .collect()
}

#[test]
fn allow_once_is_recorded_for_the_opening_and_forgotten_when_another_page_opens() {
    let mut app = signed_in();
    opened(&mut app, DocumentId::new("doc-once"));
    calls(&mut app);
    app.drive.ui.live.consent = LiveConsent::Asking;
    intent(&mut app, LiveIntent::AllowOnce);
    assert_eq!(app.drive.ui.live.consent, LiveConsent::Once);
    assert!(calls(&mut app).iter().any(|c| matches!(
        c,
        LiveCall::Decide {
            decision: ConsentDecision::Granted,
            ..
        }
    )));
    opened(&mut app, DocumentId::new("doc-next"));
    assert!(calls(&mut app).iter().any(|c| matches!(
        c,
        LiveCall::Revoke { document, scope } if document.as_str() == "doc-once" && scope == "mcp"
    )));
}

#[test]
fn allow_always_is_kept_when_another_page_opens() {
    let mut app = signed_in();
    opened(&mut app, DocumentId::new("doc-always"));
    calls(&mut app);
    app.drive.ui.live.consent = LiveConsent::Asking;
    intent(&mut app, LiveIntent::AllowAlways);
    calls(&mut app);
    opened(&mut app, DocumentId::new("doc-next"));
    assert!(
        !calls(&mut app)
            .iter()
            .any(|c| matches!(c, LiveCall::Revoke { .. }))
    );
}
