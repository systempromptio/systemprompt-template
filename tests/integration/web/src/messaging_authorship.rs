//! The messaging migrations over the base tables on an empty database: every
//! existing message reads as posted by a person, an agent post must carry a
//! short label and a person post must not, and the migration replays cleanly.

use sqlx::{PgPool, Row};
use template_test_common::empty_db_or_skip;

const SCHEMA: [&str; 4] = [
    include_str!("../../../../extensions/messaging/schema/msg_conversations.sql"),
    include_str!("../../../../extensions/messaging/schema/msg_members.sql"),
    include_str!("../../../../extensions/messaging/schema/msg_messages.sql"),
    include_str!("../../../../extensions/messaging/schema/msg_attachments.sql"),
];
const AUTHOR_KIND: &str =
    include_str!("../../../../extensions/messaging/schema/migrations/001_message_author_kind.sql");
const CHANNEL: &str = "INSERT INTO msg_conversations (id, kind, name, created_by) VALUES ('c1', 'channel', 'team', 'u1')";
const LEGACY_POST: &str = "INSERT INTO msg_messages (id, conversation_id, seq, author_id, body) VALUES ('m1', 'c1', 1, 'u1', 'hi')";
const AGENT_POST: &str = "INSERT INTO msg_messages (id, conversation_id, seq, author_id, body, author_kind, agent_label) VALUES ('m2', 'c1', 2, 'u1', 'hi', 'agent', 'claude-code')";
const PERSON_POST: &str = "INSERT INTO msg_messages (id, conversation_id, seq, author_id, body, author_kind) VALUES ('m3', 'c1', 3, 'u1', 'hi', 'person')";
const REFUSED: [&str; 5] = [
    "INSERT INTO msg_messages (id, conversation_id, seq, author_id, body, author_kind) VALUES ('x1', 'c1', 11, 'u1', 'hi', 'agent')",
    "INSERT INTO msg_messages (id, conversation_id, seq, author_id, body, author_kind, agent_label) VALUES ('x2', 'c1', 12, 'u1', 'hi', 'person', 'claude-code')",
    "INSERT INTO msg_messages (id, conversation_id, seq, author_id, body, author_kind, agent_label) VALUES ('x3', 'c1', 13, 'u1', 'hi', 'agent', repeat('a', 65))",
    "INSERT INTO msg_messages (id, conversation_id, seq, author_id, body, author_kind, agent_label) VALUES ('x4', 'c1', 14, 'u1', 'hi', 'agent', '')",
    "INSERT INTO msg_messages (id, conversation_id, seq, author_id, body, author_kind) VALUES ('x5', 'c1', 15, 'u1', 'hi', 'bot')",
];

async fn run(pool: &PgPool, sql: &'static str) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(sql).execute(pool).await.map(|_| ())
}

async fn install(pool: &PgPool) {
    for sql in SCHEMA {
        run(pool, sql).await.unwrap();
    }
    run(pool, CHANNEL).await.unwrap();
}

fn code(result: Result<(), sqlx::Error>) -> String {
    match result {
        Err(sqlx::Error::Database(error)) => error.code().unwrap_or_default().into_owned(),
        other => panic!("expected a database error, got {other:?}"),
    }
}

#[tokio::test]
async fn messages_written_before_the_migration_read_as_a_person() {
    let db = empty_db_or_skip!();
    install(&db.pool).await;
    run(&db.pool, LEGACY_POST).await.unwrap();
    run(&db.pool, AUTHOR_KIND).await.unwrap();
    let row = sqlx::raw_sql("SELECT author_kind, agent_label FROM msg_messages WHERE id = 'm1'")
        .fetch_one(&*db.pool)
        .await
        .unwrap();
    assert_eq!(row.get::<String, _>("author_kind"), "person");
    assert_eq!(row.get::<Option<String>, _>("agent_label"), None);
    run(&db.pool, AUTHOR_KIND).await.unwrap();
    db.cleanup().await;
}

#[tokio::test]
async fn an_agent_post_carries_a_short_label_and_a_person_post_none() {
    let db = empty_db_or_skip!();
    install(&db.pool).await;
    run(&db.pool, AUTHOR_KIND).await.unwrap();
    run(&db.pool, AGENT_POST).await.unwrap();
    run(&db.pool, PERSON_POST).await.unwrap();
    for sql in REFUSED {
        assert_eq!(code(run(&db.pool, sql).await), "23514", "{sql}");
    }
    db.cleanup().await;
}
