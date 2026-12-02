//! The server-rendered pages, driven against a database that has rows in it.
//!
//! [`crate::handler_variants`] runs every page over a database seeded with
//! nothing but the two principals, which pins each template's *empty* branch.
//! That is half the contract. The other half — the branch that renders a row —
//! is where the joins, the formatters, and the per-row partials live, and a
//! page can render its empty state perfectly while the populated one has been
//! broken since a column was renamed.
//!
//! Two shapes of case:
//!
//! - **Detail pages**, which are a lookup and therefore have exactly two
//!   outcomes. A seeded id must render and carry that id in the body; an id
//!   that matches nothing must be a `404` naming what was not found, not a
//!   `500` and not a blank page that reads as "this record was deleted".
//! - **List pages**, driven again now that their lists are non-empty, so the
//!   row markup is asserted rather than the "nothing here" message.

use axum::http::StatusCode;
use sqlx::PgPool;
use systemprompt::identifiers::UserId;

use crate::app::{App, Call};
use crate::principal::Principal;
use crate::{globals, principal};
use template_test_common::{TempDb, seed};

// Everything one seeded activity trail is keyed on. The pages cross-link, so
// the same session must carry the requests, the decisions, the context, and
// the hook events for the joins to have anything to join.
struct Trail {
    user: UserId,
    session: String,
    context: String,
    trace: String,
    request: String,
}

async fn seed_trail(pool: &PgPool) -> Trail {
    let user_id_str = seed::unique("trail-user");
    let user_id =
        seed::insert_user(pool, &user_id_str, &format!("{user_id_str}@contract.test")).await;

    let session_id = seed::unique("trail-session");
    seed::insert_session(pool, &session_id, &user_id).await;

    // `ContextId` parses as a UUID and the detail page rejects anything else
    // before it reaches the database, so this id cannot use the `unique`
    // prefix form the others do.
    let context_id = uuid::Uuid::new_v4().to_string();
    seed::insert_context(
        pool,
        &context_id,
        &user_id,
        Some(&session_id),
        "Contract conversation",
    )
    .await;

    let trail = Trail {
        user: user_id,
        session: session_id,
        context: context_id,
        trace: seed::unique("trail-trace"),
        request: seed::unique("trail-request"),
    };
    seed_activity(pool, &trail).await;
    trail
}

async fn seed_activity(pool: &PgPool, trail: &Trail) {
    seed::insert_request(
        pool,
        &seed::RequestSpec {
            session_id: Some(&trail.session),
            trace_id: Some(&trail.trace),
            context_id: Some(trail.context.as_str()),
            model: "claude-contract-model",
            ..seed::RequestSpec::completed(&trail.request, &trail.user)
        },
    )
    .await;
    // A second request in the same trail, failed, so the error-count and
    // failed-status branches of every rollup have something to count.
    seed::insert_request(
        pool,
        &seed::RequestSpec {
            session_id: Some(&trail.session),
            trace_id: Some(&trail.trace),
            context_id: Some(trail.context.as_str()),
            status: "failed",
            model: "claude-contract-model",
            ..seed::RequestSpec::completed(&seed::unique("trail-request-failed"), &trail.user)
        },
    )
    .await;

    seed::insert_decision(
        pool,
        &seed::DecisionSpec {
            context_id: &trail.context,
            decision: "allow",
            policy: "scope_check",
            tool_name: "Read",
            ..seed::DecisionSpec::allow(&seed::unique("trail-allow"), &trail.user, &trail.session)
        },
    )
    .await;
    seed::insert_decision(
        pool,
        &seed::DecisionSpec {
            context_id: &trail.context,
            decision: "deny",
            policy: "blocklist",
            tool_name: "Bash",
            ..seed::DecisionSpec::allow(&seed::unique("trail-deny"), &trail.user, &trail.session)
        },
    )
    .await;

    seed::insert_summary(
        pool,
        &seed::SummarySpec {
            tool_uses: 3,
            prompts: 2,
            model: Some("claude-contract-model"),
            status: Some("active"),
            ai_title: Some("Contract session"),
            ..seed::SummarySpec::open(&trail.session, &trail.user)
        },
    )
    .await;
    seed::insert_event(
        pool,
        &seed::EventSpec {
            tool_name: Some("Read"),
            ..seed::EventSpec::tool_use(&seed::unique("event"), &trail.user, &trail.session)
        },
    )
    .await;
    seed::insert_event(
        pool,
        &seed::EventSpec {
            tool_name: Some("Bash"),
            ..seed::EventSpec::tool_use(&seed::unique("event"), &trail.user, &trail.session)
        },
    )
    .await;
}

fn found_pages(trail: &Trail) -> [(&'static str, String, String); 6] {
    [
        (
            "the session detail page",
            format!("/admin/sessions/{}", trail.session),
            trail.session.clone(),
        ),
        (
            "the context detail page",
            format!("/admin/contexts/{}", trail.context),
            trail.context.clone(),
        ),
        (
            "the trace detail page, addressed by trace id",
            format!("/admin/traces/{}", trail.trace),
            "Waterfall".to_owned(),
        ),
        // The same page resolves a session id too — a caller holding either
        // half of the pair must land somewhere useful.
        (
            "the trace detail page, addressed by session id",
            format!("/admin/traces/{}", trail.session),
            "Waterfall".to_owned(),
        ),
        (
            "the governance audit chain for a request",
            format!("/admin/requests/{}", trail.request),
            "Policy chain".to_owned(),
        ),
        (
            "the per-user page",
            format!("/admin/users/{}", trail.user.as_str()),
            trail.user.as_str().to_owned(),
        ),
    ]
}

fn missing_pages() -> [(&'static str, String); 5] {
    [
        (
            "a session id in no table",
            "/admin/sessions/no-such-session".to_owned(),
        ),
        (
            "a context id that is a well-formed UUID but matches nothing",
            format!("/admin/contexts/{}", uuid::Uuid::new_v4()),
        ),
        // The context id segment is parsed as a UUID before any query runs, so
        // a non-UUID is a miss rather than a parser panic.
        (
            "a context id that is not a UUID at all",
            "/admin/contexts/not-a-uuid".to_owned(),
        ),
        (
            "a trace id in no table",
            "/admin/traces/no-such-trace".to_owned(),
        ),
        (
            "a request id in no table",
            "/admin/requests/no-such-request".to_owned(),
        ),
    ]
}

// A detail page for a record that exists renders it; one for a record that
// does not is a 404 that says so.
#[tokio::test(flavor = "multi_thread")]
async fn seeded_detail_pages_render_the_record_and_miss_cleanly() {
    if !globals::init() {
        return;
    }
    let Some(db) = TempDb::create().await else {
        return;
    };

    let credentials = principal::provision(&db.pool).await;
    let app = App::new(&db.pool, credentials);
    let trail = seed_trail(&db.pool).await;

    // (label, path, a substring the rendered page must carry)
    let found = found_pages(&trail);

    let mut failures = Vec::new();
    for (label, path, marker) in found {
        let (status, body) = app.call(Call::get(&path, Principal::Admin)).await;
        if status != StatusCode::OK {
            failures.push(format!(
                "  {label} -> {} (expected 200): {}",
                status.as_u16(),
                body.chars().take(240).collect::<String>()
            ));
            continue;
        }
        if !body.contains(&marker) {
            failures.push(format!(
                "  {label} -> 200 but the body never carried {marker:?} — the page rendered \
                 without the record it was asked for"
            ));
        }
    }

    // The miss half. A detail page for an id in no table owes a 404: a 200 with
    // an empty shell is indistinguishable from a record that was deleted.
    let missing = missing_pages();
    for (label, path) in missing {
        let (status, body) = app.call(Call::get(&path, Principal::Admin)).await;
        if status != StatusCode::NOT_FOUND {
            failures.push(format!(
                "  {label} -> {} (expected 404): {}",
                status.as_u16(),
                body.chars().take(200).collect::<String>()
            ));
        }
    }

    // The same pages under a non-admin principal are refused rather than
    // rendered — these carry another customer's conversation content.
    for path in [
        format!("/admin/sessions/{}", trail.session),
        format!("/admin/contexts/{}", trail.context),
        format!("/admin/traces/{}", trail.trace),
        format!("/admin/requests/{}", trail.request),
    ] {
        let (status, _) = app.call(Call::get(&path, Principal::NonAdmin)).await;
        if !(status == StatusCode::FORBIDDEN || status.is_redirection()) {
            failures.push(format!(
                "  {path} as a non-admin -> {} (expected a refusal)",
                status.as_u16()
            ));
        }
    }

    db.cleanup().await;
    assert!(
        failures.is_empty(),
        "{} seeded detail-page case(s) failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

fn list_cases(trail: &Trail) -> [(&'static str, String, String, Option<&'static str>); 10] {
    [
        (
            "the trace explorer",
            "/admin/traces".to_owned(),
            trail.session.clone(),
            Some("No traces in the selected window."),
        ),
        (
            "the trace explorer filtered to denials",
            "/admin/traces?deny_only=true".to_owned(),
            trail.session.clone(),
            None,
        ),
        (
            "the trace explorer filtered to errors",
            "/admin/traces?error_only=true".to_owned(),
            trail.session.clone(),
            None,
        ),
        (
            "the trace explorer filtered by policy and decision",
            "/admin/traces?policy=blocklist&decision=deny".to_owned(),
            trail.session.clone(),
            None,
        ),
        (
            "the trace explorer sorted by cost",
            "/admin/traces?sort=cost&dir=asc".to_owned(),
            trail.session.clone(),
            None,
        ),
        (
            "the contexts list",
            "/admin/contexts".to_owned(),
            "Contract conversation".to_owned(),
            Some("No conversation contexts match your filters."),
        ),
        (
            "the contexts list grouped by user",
            "/admin/contexts?view=users".to_owned(),
            trail.user.as_str().to_owned(),
            Some("No users with conversation contexts match your filters."),
        ),
        (
            "the contexts list searched for the seeded name",
            "/admin/contexts?q=Contract".to_owned(),
            "Contract conversation".to_owned(),
            None,
        ),
        // The canonical sessions list links each conversation to its reader.
        (
            "the sessions list",
            "/admin/sessions".to_owned(),
            trail.context.clone(),
            None,
        ),
        (
            "the roster",
            "/admin/users".to_owned(),
            trail.user.as_str().to_owned(),
            None,
        ),
    ]
}

// The list pages, re-driven now that their lists have rows.
#[tokio::test(flavor = "multi_thread")]
async fn seeded_list_pages_render_rows_rather_than_the_empty_state() {
    if !globals::init() {
        return;
    }
    let Some(db) = TempDb::create().await else {
        return;
    };

    let credentials = principal::provision(&db.pool).await;
    let app = App::new(&db.pool, credentials);
    let trail = seed_trail(&db.pool).await;

    // (label, path, marker the populated branch emits, marker it must NOT emit)
    let cases = list_cases(&trail);

    let mut failures = Vec::new();
    for (label, path, marker, forbidden) in cases {
        let (status, body) = app.call(Call::get(&path, Principal::Admin)).await;
        if status != StatusCode::OK {
            failures.push(format!(
                "  {label} -> {} (expected 200): {}",
                status.as_u16(),
                body.chars().take(240).collect::<String>()
            ));
            continue;
        }
        if !body.contains(&marker) {
            failures.push(format!(
                "  {label} -> 200 but never rendered {marker:?}, so the seeded row did not \
                 reach the template"
            ));
        }
        if let Some(empty_message) = forbidden
            && body.contains(empty_message)
        {
            failures.push(format!(
                "  {label} -> rendered the empty state {empty_message:?} despite having rows"
            ));
        }
    }

    db.cleanup().await;
    assert!(
        failures.is_empty(),
        "{} seeded list-page case(s) failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// The analytics pages, driven over a window that contains the seeded trail.
#[tokio::test(flavor = "multi_thread")]
async fn analytics_pages_aggregate_the_seeded_trail() {
    if !globals::init() {
        return;
    }
    let Some(db) = TempDb::create().await else {
        return;
    };

    let credentials = principal::provision(&db.pool).await;
    let app = App::new(&db.pool, credentials);
    let trail = seed_trail(&db.pool).await;

    let mut failures = Vec::new();
    let paths: [(&str, String); 8] = [
        (
            "the requests log filtered to the seeded model",
            "/admin/requests?tab=log&model=claude-contract-model".to_owned(),
        ),
        (
            "the requests log filtered to failures",
            "/admin/requests?tab=log&status=error".to_owned(),
        ),
        (
            "the requests log searched for the seeded session",
            format!("/admin/requests?tab=log&q={}", trail.session),
        ),
        (
            "the model breakdown",
            "/admin/requests?tab=models".to_owned(),
        ),
        (
            "the provider breakdown",
            "/admin/requests?tab=providers".to_owned(),
        ),
        ("the outcome mix", "/admin/requests?tab=status".to_owned()),
        (
            "the governance decisions log",
            "/admin/governance?tab=decisions".to_owned(),
        ),
        (
            "the governance hook activity page",
            "/admin/governance?tab=hooks".to_owned(),
        ),
    ];
    for (label, path) in paths {
        let (status, body) = app.call(Call::get(&path, Principal::Admin)).await;
        if status != StatusCode::OK {
            failures.push(format!(
                "  {label} -> {} (expected 200): {}",
                status.as_u16(),
                body.chars().take(240).collect::<String>()
            ));
        }
    }

    // The one assertion that proves an aggregate ran rather than merely
    // rendering: the seeded model must appear in the model breakdown.
    let (_, body) = app
        .call(Call::get("/admin/requests?tab=models", Principal::Admin))
        .await;
    if !body.contains("claude-contract-model") {
        failures.push(
            "  the model breakdown never named the seeded model — the rollup query \
             returned nothing"
                .to_owned(),
        );
    }

    db.cleanup().await;
    assert!(
        failures.is_empty(),
        "{} analytics page case(s) failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
