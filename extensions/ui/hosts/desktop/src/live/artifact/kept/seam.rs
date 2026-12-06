//! The calls a kept artifact makes, each one future, so the Drive client and
//! the live-page routes answer through one seam in the window and a fake
//! answers in tests. Ids travel as plain strings and are checked at the
//! wire. Every live-page call names the chat's owned context.

use std::future::Future;
use std::pin::Pin;

// JSON: MCP-protocol boundary, a tool's input and result are schema-less.
use serde_json::Value;
use systemprompt_models::documents::live_pages::{
    Capabilities, LivePageManifestView, LivePagePermissions,
};

use super::broker::{PutFault, Refusal};

pub(crate) type Fut<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

// Why: a live-page call's document and the chat's owned context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct On {
    pub document: String,
    pub context: Option<String>,
}

pub(crate) trait KeptSeam: Send + Sync {
    // Why: (id, name) of each folder under the parent, or at the top.
    fn folders(&self, parent: Option<String>) -> Fut<'_, Result<Vec<(String, String)>, Refusal>>;
    fn create_folder(
        &self,
        name: String,
        parent: Option<String>,
    ) -> Fut<'_, Result<String, Refusal>>;
    fn create_context(&self, name: String) -> Fut<'_, Result<String, Refusal>>;
    // Why: answers the document id and its head revision.
    fn import_html(
        &self,
        name: String,
        html: String,
        folder: String,
        context: Option<String>,
    ) -> Fut<'_, Result<(String, String), Refusal>>;
    // Why: the HTML documents written under the context.
    fn list_context(&self, context: String) -> Fut<'_, Result<Vec<String>, Refusal>>;
    fn read_html(&self, document: String) -> Fut<'_, Result<(String, Option<String>), Refusal>>;
    fn put_content(
        &self,
        document: String,
        base: String,
        html: String,
        context: Option<String>,
    ) -> Fut<'_, Result<String, PutFault>>;
    fn manifest(&self, on: On) -> Fut<'_, Result<LivePageManifestView, Refusal>>;
    fn declare(
        &self,
        on: On,
        capabilities: Capabilities,
    ) -> Fut<'_, Result<LivePageManifestView, Refusal>>;
    fn permissions(&self, on: On) -> Fut<'_, Result<LivePagePermissions, Refusal>>;
    fn decide(
        &self,
        on: On,
        server: String,
        allow: bool,
    ) -> Fut<'_, Result<LivePagePermissions, Refusal>>;
    // Why: a call with no approval; core serves it only as an operator's
    // pinned read and otherwise answers approval_required.
    // JSON: an MCP tool's input and result are free-form JSON.
    fn call(
        &self,
        on: On,
        server: String,
        tool: String,
        input: Value,
    ) -> Fut<'_, Result<Value, Refusal>>;
    // JSON: an MCP tool's input and result are free-form JSON.
    fn approve_and_call(
        &self,
        on: On,
        server: String,
        tool: String,
        input: Value,
    ) -> Fut<'_, Result<Value, Refusal>>;
}
