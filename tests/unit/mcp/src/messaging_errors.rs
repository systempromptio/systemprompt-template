//! `MessagingError`: the HTTP status and JSON body each variant answers with,
//! and its MCP error code.

use axum::body::to_bytes;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde_json::{Value, json};
use systemprompt_messaging::MessagingError;

async fn answer(error: MessagingError) -> (StatusCode, Value) {
    let response = error.into_response();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn a_conversation_the_caller_is_not_in_is_not_found() {
    let (status, body) = answer(MessagingError::ConversationNotFound).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        body,
        json!({"error": "conversation_not_found", "message": "conversation not found"})
    );
}

#[tokio::test]
async fn each_client_error_has_its_status_and_key() {
    let cases = [
        (
            MessagingError::MessageNotFound,
            StatusCode::NOT_FOUND,
            "message_not_found",
        ),
        (
            MessagingError::NotAuthor,
            StatusCode::FORBIDDEN,
            "not_author",
        ),
        (
            MessagingError::NotCreator,
            StatusCode::FORBIDDEN,
            "not_creator",
        ),
        (
            MessagingError::NotAChannel,
            StatusCode::CONFLICT,
            "not_a_channel",
        ),
        (
            MessagingError::ChannelExists,
            StatusCode::CONFLICT,
            "channel_exists",
        ),
        (
            MessagingError::Invalid("bad"),
            StatusCode::BAD_REQUEST,
            "invalid_params",
        ),
        (
            MessagingError::UnknownMember("nobody".to_owned()),
            StatusCode::BAD_REQUEST,
            "invalid_params",
        ),
        (
            MessagingError::NoBearer,
            StatusCode::UNAUTHORIZED,
            "step_up_required",
        ),
        (
            MessagingError::StepUpRequired,
            StatusCode::UNAUTHORIZED,
            "step_up_required",
        ),
    ];
    for (error, expected_status, expected_key) in cases {
        let message = error.to_string();
        let (status, body) = answer(error).await;
        assert_eq!(status, expected_status, "{expected_key}");
        assert_eq!(body["error"], expected_key);
        assert_eq!(body["message"], message);
    }
}

#[tokio::test]
async fn a_server_error_hides_its_cause() {
    let (status, body) = answer(MessagingError::Database(sqlx::Error::RowNotFound)).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body["error"], "internal");
    assert_eq!(body["message"], "The request could not be completed.");
}

#[test]
fn a_client_error_is_an_invalid_params_tool_error() {
    let error = rmcp::ErrorData::from(MessagingError::Invalid("a message needs a body"));
    assert_eq!(error.code, rmcp::model::ErrorCode::INVALID_PARAMS);
    assert_eq!(error.message, "a message needs a body");
}

#[test]
fn a_server_error_is_an_internal_tool_error_with_a_public_message() {
    let error = rmcp::ErrorData::from(MessagingError::Database(sqlx::Error::RowNotFound));
    assert_eq!(error.code, rmcp::model::ErrorCode::INTERNAL_ERROR);
    assert_eq!(error.message, "The request could not be completed.");
}
