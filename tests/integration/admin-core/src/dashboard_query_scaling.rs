//! Pagination and scope invariants while sharing conversation aggregation.
use chrono::{Duration, Utc};
use systemprompt_web_admin::repositories::analytics::conversation_rows::{
    ConversationFilter, ConversationPage, ConversationPageMode, ConversationSort,
};
use systemprompt_web_admin::repositories::scope::SubjectScope;
use systemprompt_web_admin::repositories::users::roster::{RosterFilter, RosterQuery, RosterSort};
use template_test_common::TempDb;
use template_test_common::seed::{
    RequestSpec, insert_request, insert_user, new_context_id, unclaimed_email, unique,
};

// 51 users, each with four two-turn conversations of rising cost.
async fn seed_paged_users(pool: &sqlx::PgPool) -> Vec<String> {
    let mut ids = Vec::new();
    for index in 0..51 {
        let user = insert_user(
            pool,
            &format!("page-user-{index:03}"),
            &unclaimed_email("pages"),
        )
        .await;
        ids.push(user.as_str().to_owned());
        for conversation in 0..4 {
            let context = new_context_id();
            for _ in 0..2 {
                let mut request = RequestSpec::completed(&unique("request"), &user);
                request.context_id = Some(&context);
                request.cost_microdollars = (index + 1) * 100;
                request.created_at = Utc::now() - Duration::days(conversation);
                insert_request(pool, &request).await;
            }
        }
    }
    ids
}

async fn later_pages_keep_totals(
    repos: &systemprompt_web_admin::repositories::AdminRepositories,
    filter: &ConversationFilter,
    page: ConversationPage,
) {
    let last = repos
        .analytics
        .load_conversation_page(
            filter,
            ConversationPage { offset: 50, ..page },
            ConversationPageMode::Users,
        )
        .await
        .unwrap();
    assert_eq!(last.user_summaries.len(), 1);
    assert_eq!(last.user_summaries[0].user_id.as_str(), "page-user-000");
    assert_eq!(last.totals.users, 51);
    let empty = repos
        .analytics
        .load_conversation_page(
            filter,
            ConversationPage {
                offset: 1000,
                ..page
            },
            ConversationPageMode::All,
        )
        .await
        .unwrap();
    assert!(empty.conversations.is_empty());
    assert!(empty.user_summaries.is_empty());
    assert_eq!(empty.totals.conversations, 204);
    let ascending = repos
        .analytics
        .load_conversation_page(
            filter,
            ConversationPage {
                descending: false,
                ..page
            },
            ConversationPageMode::Users,
        )
        .await
        .unwrap();
    assert_eq!(
        ascending.user_summaries[0].user_id.as_str(),
        "page-user-000"
    );
}

#[tokio::test]
async fn user_pages_have_three_previews_and_stable_complete_totals() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let repos = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool);
    let ids = seed_paged_users(&db.pool).await;
    let filter = ConversationFilter {
        subject_ids: Some(ids),
        ..Default::default()
    };
    let page = ConversationPage {
        sort: ConversationSort::Cost,
        ..Default::default()
    };
    let first = repos
        .analytics
        .load_conversation_page(&filter, page, ConversationPageMode::Users)
        .await
        .unwrap();
    assert_eq!(first.user_summaries.len(), 50);
    assert_eq!(first.conversations.len(), 150);
    assert_eq!(first.totals.users, 51);
    assert_eq!(first.totals.conversations, 204);
    assert_eq!(first.user_summaries[0].user_id.as_str(), "page-user-050");
    for summary in &first.user_summaries {
        assert_eq!(summary.conversation_count, 4);
        assert_eq!(summary.turn_count, 8);
        assert_eq!(summary.total_tokens, 960);
        assert_eq!(
            first
                .conversations
                .iter()
                .filter(|r| r.user_id.as_ref() == Some(&summary.user_id))
                .count(),
            3
        );
    }
    for sort in [ConversationSort::Turns, ConversationSort::Tokens] {
        let tied = repos
            .analytics
            .load_conversation_page(
                &filter,
                ConversationPage { sort, ..page },
                ConversationPageMode::Users,
            )
            .await
            .unwrap();
        assert_eq!(
            tied.user_summaries[0].user_id.as_str(),
            "page-user-000",
            "equal aggregate values use stable user ID ordering"
        );
    }
    later_pages_keep_totals(&repos, &filter, page).await;

    db.cleanup().await;
}

#[tokio::test]
async fn recent_contexts_keep_old_turns_and_latest_owner_scope() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let repos = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool);
    let old_owner = insert_user(&db.pool, &unique("old-owner"), &unclaimed_email("old")).await;
    let new_owner = insert_user(&db.pool, &unique("new-owner"), &unclaimed_email("new")).await;
    let context = new_context_id();
    let mut old = RequestSpec::completed(&unique("old-request"), &old_owner);
    old.context_id = Some(&context);
    old.created_at = Utc::now() - Duration::days(60);
    insert_request(&db.pool, &old).await;
    let mut recent = RequestSpec::completed(&unique("new-request"), &new_owner);
    recent.context_id = Some(&context);
    insert_request(&db.pool, &recent).await;
    let filter = ConversationFilter {
        user_id: Some(new_owner.clone()),
        since: Some(Utc::now() - Duration::days(30)),
        ..Default::default()
    };
    let result = repos
        .analytics
        .load_conversation_page(
            &filter,
            ConversationPage::default(),
            ConversationPageMode::All,
        )
        .await
        .unwrap();
    assert_eq!(
        result.totals.turns, 2,
        "old request is retained and makes this a two-turn thread"
    );
    assert_eq!(result.totals.total_cost_microdollars, 10_000);
    assert_eq!(result.conversations[0].user_id.as_ref(), Some(&new_owner));
    assert!(result.user_summaries.is_empty());
    let hidden = repos
        .analytics
        .load_conversation_page(
            &ConversationFilter {
                user_id: Some(old_owner),
                ..filter.clone()
            },
            ConversationPage::default(),
            ConversationPageMode::All,
        )
        .await
        .unwrap();
    assert_eq!(hidden.totals.conversations, 0);
    let none = repos
        .analytics
        .load_conversation_page(
            &ConversationFilter {
                subject_ids: Some(Vec::new()),
                ..filter
            },
            ConversationPage::default(),
            ConversationPageMode::All,
        )
        .await
        .unwrap();
    assert_eq!(none.totals.conversations, 0);
    db.cleanup().await;
}

#[tokio::test]
async fn roster_windows_and_empty_pages_keep_counts_and_ranking() {
    let Some(db) = TempDb::create().await else {
        return;
    };
    let repos = systemprompt_web_admin::repositories::AdminRepositories::new(&db.pool);
    let user = insert_user(&db.pool, &unique("roster"), &unclaimed_email("roster")).await;
    for days in [1, 31, 90] {
        let mut request = RequestSpec::completed(&unique("spend"), &user);
        request.created_at = Utc::now() - Duration::days(days);
        insert_request(&db.pool, &request).await;
    }
    let scope = SubjectScope::All;
    let stats = repos.users.get_roster_stats(&scope).await.unwrap();
    assert_eq!(stats.spend.cost_microdollars, 5000);
    assert_eq!(stats.spend.prior_cost_microdollars, 5000);
    let query = RosterQuery {
        filter: RosterFilter::None,
        role: None,
        search: Some(user.as_str().to_owned()),
        sort: RosterSort::default(),
        limit: 50,
        offset: 0,
    };
    let (rows, total) = repos.users.list_users_paged(&scope, &query).await.unwrap();
    assert_eq!(total, 1);
    assert_eq!(rows[0].cost_microdollars, 5000);
    let (rows, total) = repos
        .users
        .list_users_paged(
            &scope,
            &RosterQuery {
                offset: 50,
                ..query
            },
        )
        .await
        .unwrap();
    assert!(rows.is_empty());
    assert_eq!(total, 1);
    db.cleanup().await;
}
