//! Load only the active view; its rows and KPIs share one filtered aggregate.
use super::{ContextsPageInputs, PAGE_SIZE, view};
use crate::error::AdminResult;
use crate::repositories::AdminRepositories;
use crate::repositories::analytics::conversation_rows::{
    ConversationPage, ConversationPageMode, ConversationRow, ConversationTotals,
    UserConversationSummary,
};
use crate::repositories::scope::SubjectScope;

pub(super) struct ContextsPageData {
    pub(super) conversations: Vec<ConversationRow>,
    pub(super) total_conversations: i64,
    pub(super) user_summaries: Vec<UserConversationSummary>,
    pub(super) totals: ConversationTotals,
    pub(super) models: Vec<String>,
    pub(super) users_for_filter: Vec<crate::types::UserSummary>,
}

pub(super) async fn load_page_data(
    repos: &AdminRepositories,
    inputs: &ContextsPageInputs,
    user_scope: &SubjectScope,
) -> AdminResult<ContextsPageData> {
    let page = ConversationPage {
        sort: inputs.sort,
        descending: inputs.descending,
        limit: PAGE_SIZE,
        offset: view::page_offset(inputs.page),
    };
    let mode = if inputs.view_is_users {
        ConversationPageMode::Users
    } else {
        ConversationPageMode::All
    };
    let (result, models, users) = tokio::join!(
        repos
            .analytics
            .load_conversation_page(&inputs.filter, page, mode),
        repos.analytics.list_distinct_models(),
        repos.users.list_users(user_scope),
    );
    // Why: a failed primary read must not masquerade as an empty, successful page.
    let result = result?;
    Ok(ContextsPageData {
        total_conversations: result.totals.conversations,
        conversations: result.conversations,
        user_summaries: result.user_summaries,
        totals: result.totals,
        models: models?,
        users_for_filter: users?,
    })
}
