//! The messaging tables' own constraints, installed alone on an empty
//! database: one DM per member pair, the kind/key and channel-name checks, a
//! case-insensitive channel name, the body limit, one `seq` per conversation,
//! one membership row per person, and the cascade from a conversation.

use sqlx::PgPool;
use template_test_common::empty_db_or_skip;

const SCHEMA: [&str; 5] = [
    include_str!("../../../../extensions/messaging/schema/msg_conversations.sql"),
    include_str!("../../../../extensions/messaging/schema/msg_members.sql"),
    include_str!("../../../../extensions/messaging/schema/msg_messages.sql"),
    include_str!("../../../../extensions/messaging/schema/msg_attachments.sql"),
    include_str!("../../../../extensions/messaging/schema/msg_pending_grants.sql"),
];

async fn install(pool: &PgPool) {
    for sql in SCHEMA {
        sqlx::raw_sql(sql).execute(pool).await.unwrap();
    }
}

async fn conversation(
    pool: &PgPool,
    id: &str,
    kind: &str,
    name: Option<&str>,
    dm_key: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO msg_conversations (id, kind, name, dm_key, created_by) VALUES ($1, $2, $3, $4, 'u1')",
        id,
        kind,
        name,
        dm_key
    )
    .execute(pool)
        .await
        .map(|_| ())
}

async fn message(pool: &PgPool, id: &str, seq: i64, body: &str) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO msg_messages (id, conversation_id, seq, author_id, body) VALUES ($1, 'c1', $2, 'u1', $3)",
        id,
        seq,
        body
    )
    .execute(pool)
        .await
        .map(|_| ())
}

fn code(result: Result<(), sqlx::Error>) -> String {
    match result {
        Err(sqlx::Error::Database(error)) => error.code().unwrap_or_default().into_owned(),
        other => panic!("expected a database error, got {other:?}"),
    }
}

#[tokio::test]
async fn one_direct_message_per_member_pair() {
    let db = empty_db_or_skip!();
    install(&db.pool).await;
    conversation(&db.pool, "d1", "dm", None, Some("u1|u2"))
        .await
        .unwrap();
    assert_eq!(
        code(conversation(&db.pool, "d2", "dm", None, Some("u1|u2")).await),
        "23505"
    );
    conversation(&db.pool, "d3", "dm", None, Some("u1|u3"))
        .await
        .unwrap();
    db.cleanup().await;
}

#[tokio::test]
async fn kind_decides_key_and_name() {
    let db = empty_db_or_skip!();
    install(&db.pool).await;
    assert_eq!(
        code(conversation(&db.pool, "d1", "dm", None, None).await),
        "23514"
    );
    assert_eq!(
        code(conversation(&db.pool, "c1", "channel", Some("x"), Some("u1|u2")).await),
        "23514"
    );
    assert_eq!(
        code(conversation(&db.pool, "c2", "channel", None, None).await),
        "23514"
    );
    assert_eq!(
        code(conversation(&db.pool, "g1", "group", Some("x"), None).await),
        "23514"
    );
    db.cleanup().await;
}

#[tokio::test]
async fn channel_names_are_unique_ignoring_case() {
    let db = empty_db_or_skip!();
    install(&db.pool).await;
    conversation(&db.pool, "c1", "channel", Some("team"), None)
        .await
        .unwrap();
    assert_eq!(
        code(conversation(&db.pool, "c2", "channel", Some("Team"), None).await),
        "23505"
    );
    db.cleanup().await;
}

#[tokio::test]
async fn body_limit_and_seq_are_enforced() {
    let db = empty_db_or_skip!();
    install(&db.pool).await;
    conversation(&db.pool, "c1", "channel", Some("team"), None)
        .await
        .unwrap();
    message(&db.pool, "m1", 1, &"é".repeat(8000)).await.unwrap();
    assert_eq!(code(message(&db.pool, "m2", 2, "").await), "23514");
    assert_eq!(
        code(message(&db.pool, "m3", 3, &"a".repeat(8001)).await),
        "23514"
    );
    assert_eq!(code(message(&db.pool, "m4", 1, "again").await), "23505");
    sqlx::query!("UPDATE msg_messages SET body = '', deleted_at = now() WHERE id = 'm1'")
        .execute(&*db.pool)
        .await
        .unwrap();
    db.cleanup().await;
}

#[tokio::test]
async fn membership_is_one_row_and_cascades_with_the_conversation() {
    let db = empty_db_or_skip!();
    install(&db.pool).await;
    conversation(&db.pool, "c1", "channel", Some("team"), None)
        .await
        .unwrap();
    sqlx::query!("INSERT INTO msg_members (conversation_id, user_id) VALUES ('c1', 'u1')")
        .execute(&*db.pool)
        .await
        .unwrap();
    let again =
        sqlx::query!("INSERT INTO msg_members (conversation_id, user_id) VALUES ('c1', 'u1')")
            .execute(&*db.pool)
            .await
            .map(|_| ());
    assert_eq!(code(again), "23505");
    message(&db.pool, "m1", 1, "hello").await.unwrap();
    sqlx::query!("INSERT INTO msg_attachments (message_id, document_id) VALUES ('m1', 'doc-1')")
        .execute(&*db.pool)
        .await
        .unwrap();
    sqlx::query!("INSERT INTO msg_pending_grants (conversation_id, document_id, sharer_id, member_id) VALUES ('c1', 'doc-1', 'u1', 'u2')")
        .execute(&*db.pool)
        .await
        .unwrap();
    sqlx::query!("DELETE FROM msg_conversations WHERE id = 'c1'")
        .execute(&*db.pool)
        .await
        .unwrap();
    let left = [
        (
            "msg_members",
            sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM msg_members"#)
                .fetch_one(&*db.pool)
                .await,
        ),
        (
            "msg_messages",
            sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM msg_messages"#)
                .fetch_one(&*db.pool)
                .await,
        ),
        (
            "msg_attachments",
            sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM msg_attachments"#)
                .fetch_one(&*db.pool)
                .await,
        ),
        (
            "msg_pending_grants",
            sqlx::query_scalar!(r#"SELECT count(*) AS "count!" FROM msg_pending_grants"#)
                .fetch_one(&*db.pool)
                .await,
        ),
    ];
    for (table, count) in left {
        assert_eq!(count.unwrap(), 0, "{table}");
    }
    db.cleanup().await;
}
