//! Integration coverage for `systemprompt-mcp-shared`'s audit writers against a
//! live Postgres, focused on the fail-closed rejection path
//! (`record_mcp_access_rejected`): a rejection audit row is written only when a
//! reserved anonymous principal exists to attribute it to, and is silently
//! dropped (no row, no error) otherwise.
//!
//! Every test runs against its own throwaway database with the installed
//! schema, dropped on completion.

#[cfg(test)]
mod record_access;
#[cfg(test)]
mod rejection_fail_closed;

#[cfg(test)]
async fn mcp_rows(
    pool: &sqlx::PgPool,
    entity_name: &str,
) -> Vec<(String, String, Option<String>, String)> {
    sqlx::query_as::<_, (String, String, Option<String>, String)>(
        r"SELECT user_id, action, entity_type, description
          FROM user_activity
          WHERE category = 'mcp_access' AND entity_name = $1",
    )
    .bind(entity_name)
    .fetch_all(pool)
    .await
    .expect("query recorded activity")
}
