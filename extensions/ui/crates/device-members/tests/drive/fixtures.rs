//! Answers the fake instance gives back for the Drive client tests.

use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::members::drive::support::{DOC, REV, USER};

pub(crate) const FOLDER: &str = "2a3b4c5d-6e7f-4a8b-9c0d-1e2f3a4b5c6d";
pub(crate) const CONTEXT: &str = "3b4c5d6e-7f8a-4b9c-8d1e-2f3a4b5c6d7e";
pub(crate) const COMMENT: &str = "4c5d6e7f-8a9b-4c0d-9e2f-3a4b5c6d7e8f";
pub(crate) const LINK: &str = "5d6e7f8a-9b0c-4d1e-8f3a-4b5c6d7e8f9a";
pub(crate) const INVITE: &str = "6e7f8a9b-0c1d-4e2f-9a4b-5c6d7e8f9a0b";
pub(crate) const OTHER: &str = "7f8a9b0c-1d2e-4f3a-8b5c-6d7e8f9a0b1c";

pub(crate) fn id<T: DeserializeOwned>(raw: &str) -> T {
    serde_json::from_value(json!(raw)).unwrap()
}

pub(crate) fn document() -> Value {
    json!({
        "id": DOC,
        "name": "Plan",
        "format": "markdown",
        "mime_type": "text/markdown",
        "head_revision_id": REV,
        "owner_user_id": USER,
        "created_at": "t",
        "updated_at": "t"
    })
}

pub(crate) fn folder() -> Value {
    json!({
        "id": FOLDER,
        "name": "Reports",
        "owner_user_id": USER,
        "created_at": "t",
        "updated_at": "t"
    })
}

pub(crate) fn revision() -> Value {
    json!({
        "id": REV,
        "document_id": DOC,
        "content_sha256": "abc",
        "author_user_id": USER,
        "actor_kind": "user",
        "origin_kind": "edit",
        "created_at": "t"
    })
}

pub(crate) fn comment() -> Value {
    json!({
        "id": COMMENT,
        "author_user_id": USER,
        "body": "looks right",
        "created_at": "t"
    })
}

pub(crate) fn person() -> Value {
    json!({ "user_id": USER, "name": "Ada", "email": "ada@example.com" })
}

pub(crate) fn link() -> Value {
    json!({
        "id": LINK,
        "document_id": DOC,
        "has_password": false,
        "expires_at": "t",
        "created_by": USER,
        "created_at": "t",
        "open_count": 0
    })
}

pub(crate) fn invite() -> Value {
    json!({
        "id": INVITE,
        "document_id": DOC,
        "email": "bob@example.com",
        "level": "comment",
        "invited_by": USER,
        "created_at": "t",
        "expires_at": "t"
    })
}
