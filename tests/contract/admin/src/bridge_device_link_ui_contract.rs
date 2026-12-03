//! The device-link page when the desktop also asks for the person's UI
//! session (the five `ui_*` parameters).
//!
//! An instance that declares no `person_ui` client by the asked id keeps
//! today's flow exactly: the page carries no `ui_*` field into its form, and
//! approving still redirects with a plain exchange code, so a desktop that
//! asks signs in all the same. The declared path is core's
//! `issue_device_link_code`, covered by core's own device-link tests.

use axum::http::StatusCode;

use crate::app::{App, Call};
use crate::principal::Principal;
use crate::{globals, principal};
use template_test_common::TempDb;

const PAGE: &str = "/bridge-auth/device-link";
const APPROVE: &str = "/bridge-auth/device-link/approve";
const FORM: &str = "application/x-www-form-urlencoded";
const CALLBACK: &str = "http%3A%2F%2F127.0.0.1%3A9876%2Fcallback";
const UI: &str = "ui_client_id=undeclared-person-ui\
    &ui_redirect_uri=http%3A%2F%2F127.0.0.1%2Fperson-ui%2Fcallback\
    &ui_scope=user&ui_code_challenge=abc&ui_code_challenge_method=S256";

#[tokio::test]
async fn an_undeclared_person_ui_client_leaves_the_page_and_the_code_as_they_were() {
    if !globals::init() {
        return;
    }
    let Some(db) = TempDb::create().await else {
        return;
    };
    let credentials = principal::provision(&db.pool).await;
    let app = App::new(&db.pool, credentials);

    let path = format!("{PAGE}?redirect={CALLBACK}&{UI}");
    let (status, body) = app.call(Call::get(&path, Principal::Admin)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(
        !body.contains("ui_client_id"),
        "no UI-session field is carried for a client this instance does not declare"
    );

    let form = format!("redirect={CALLBACK}&{UI}");
    let (status, location) = app
        .redirect_of(Call {
            method: "post",
            path: APPROVE,
            principal: Principal::Admin,
            content_type: Some(FORM),
            body: Some(&form),
        })
        .await;
    assert!(status.is_redirection(), "approve redirects, got {status}");
    assert!(
        location.starts_with("http://127.0.0.1:9876/callback?code="),
        "the plain exchange code is issued, got {location}"
    );

    db.cleanup().await;
}
