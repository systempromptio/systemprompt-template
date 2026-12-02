//! Row builders shared by the DB-backed suites.
//!
//! The throwaway database is not empty: the installed migrations seed a
//! default department, marketplace plans, demonstration usage events, the
//! synthetic `system` user and demo organisations with roughly a thousand
//! `ai_requests`. Every id is therefore suffixed with a fresh UUID, and suites
//! assert on the rows they inserted and on deltas, never on absolute counts.

use std::path::Path;

use chrono::{DateTime, Duration, TimeZone, Utc};
use sqlx::PgPool;
use systemprompt::identifiers::{ContextId, UserId};
use systemprompt_web_admin::repositories::scope::SubjectScope;
use systemprompt_web_admin::util::time_range::{TimeRange, TimeRangePreset};

pub const LEGACY_CONTEXT_ID: &str = "00000000-0000-0000-0000-4c4547414359";

#[must_use]
pub fn unique(prefix: &str) -> String {
    format!("{prefix}-{}", uuid::Uuid::new_v4().simple())
}

// Why: the access-control API parses the user id it is handed, so a prefixed
// fixture id is rejected at the boundary the same way a real one would be.
#[must_use]
pub fn unique_user_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[must_use]
pub fn unclaimed_email(local: &str) -> String {
    format!("{local}@{}.example", uuid::Uuid::new_v4().simple())
}

#[must_use]
pub fn new_context_id() -> String {
    ContextId::generate().to_string()
}

#[must_use]
pub fn at(year: i32, month: u32, day: u32, hour: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(year, month, day, hour, 0, 0)
        .single()
        .expect("fixed timestamp is unambiguous")
}

#[must_use]
pub fn narrow_window() -> TimeRange {
    window(Duration::seconds(30))
}

#[must_use]
pub fn wide_window() -> TimeRange {
    window(Duration::hours(1))
}

fn window(back: Duration) -> TimeRange {
    let now = Utc::now();
    TimeRange {
        from: now - back,
        to: now + Duration::hours(1),
        preset: TimeRangePreset::Custom,
        rejected_bounds: false,
    }
}

pub async fn insert_user(pool: &PgPool, id: &str, email: &str) -> UserId {
    insert_user_full(pool, id, email, Some(email), &["user".to_owned()]).await
}

pub async fn insert_user_by_id(pool: &PgPool, id: &str) -> UserId {
    insert_user_with_roles(pool, id, &["user".to_owned()]).await
}

pub async fn insert_user_with_roles(pool: &PgPool, id: &str, roles: &[String]) -> UserId {
    let display_name = format!("User {id}");
    insert_user_full(
        pool,
        id,
        &format!("{id}@example.test"),
        Some(&display_name),
        roles,
    )
    .await
}

// Why: `users.name` is unique and `users.email` must already be lowercase and
// trimmed, so the email doubles as the name exactly as the production
// provisioning paths do.
pub async fn insert_user_full(
    pool: &PgPool,
    id: &str,
    email: &str,
    display_name: Option<&str>,
    roles: &[String],
) -> UserId {
    sqlx::query(
        "INSERT INTO users (id, name, email, display_name, status, email_verified, roles)
         VALUES ($1, $2, $2, $3, 'active', true, $4)",
    )
    .bind(id)
    .bind(email)
    .bind(display_name)
    .bind(roles)
    .execute(pool)
    .await
    .expect("insert user");
    UserId::new(id)
}

pub async fn insert_profile_ext(pool: &PgPool, user_id: &UserId, version: i32) {
    sqlx::query(
        "INSERT INTO user_profile_ext (user_id, share_token_version) VALUES ($1, $2)
         ON CONFLICT (user_id) DO UPDATE SET share_token_version = EXCLUDED.share_token_version",
    )
    .bind(user_id.as_str())
    .bind(version)
    .execute(pool)
    .await
    .expect("insert user_profile_ext");
}

pub async fn set_department(pool: &PgPool, user_id: &UserId, _department: &str) {
    sqlx::query(
        "INSERT INTO user_profile_ext (user_id) VALUES ($1) ON CONFLICT (user_id) DO NOTHING",
    )
    .bind(user_id.as_str())
    .execute(pool)
    .await
    .expect("create user profile");
}

pub async fn insert_session(pool: &PgPool, session_id: &str, user_id: &UserId) {
    sqlx::query("INSERT INTO user_sessions (session_id, user_id) VALUES ($1, $2)")
        .bind(session_id)
        .bind(user_id.as_str())
        .execute(pool)
        .await
        .expect("insert user session");
}

pub async fn insert_context(
    pool: &PgPool,
    context_id: &str,
    user_id: &UserId,
    session_id: Option<&str>,
    name: &str,
) {
    sqlx::query(
        "INSERT INTO user_contexts (context_id, user_id, session_id, name) VALUES ($1, $2, $3, $4)",
    )
    .bind(context_id)
    .bind(user_id.as_str())
    .bind(session_id)
    .bind(name)
    .execute(pool)
    .await
    .expect("insert user context");
}

#[derive(Debug)]
pub struct SummarySpec<'a> {
    pub session_id: &'a str,
    pub user_id: &'a UserId,
    pub started_at: Option<DateTime<Utc>>,
    pub ended_at: Option<DateTime<Utc>>,
    pub tool_uses: i64,
    pub prompts: i64,
    pub errors: i64,
    pub model: Option<&'a str>,
    pub status: Option<&'a str>,
    pub ai_title: Option<&'a str>,
}

impl<'a> SummarySpec<'a> {
    #[must_use]
    pub fn open(session_id: &'a str, user_id: &'a UserId) -> Self {
        Self {
            session_id,
            user_id,
            started_at: Some(Utc::now() - Duration::hours(1)),
            ended_at: None,
            tool_uses: 0,
            prompts: 0,
            errors: 0,
            model: None,
            status: None,
            ai_title: None,
        }
    }
}

pub async fn insert_summary(pool: &PgPool, spec: &SummarySpec<'_>) {
    sqlx::query(
        "INSERT INTO plugin_session_summaries
             (id, session_id, user_id, started_at, ended_at, tool_uses, prompts, errors,
              model, status, ai_title, total_events)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $6 + $7)",
    )
    .bind(unique("summary"))
    .bind(spec.session_id)
    .bind(spec.user_id.as_str())
    .bind(spec.started_at)
    .bind(spec.ended_at)
    .bind(spec.tool_uses)
    .bind(spec.prompts)
    .bind(spec.errors)
    .bind(spec.model)
    .bind(spec.status)
    .bind(spec.ai_title)
    .execute(pool)
    .await
    .expect("insert session summary");
}

#[derive(Debug)]
pub struct RequestSpec<'a> {
    pub id: String,
    pub user_id: &'a UserId,
    pub session_id: Option<&'a str>,
    pub trace_id: Option<&'a str>,
    pub context_id: Option<&'a str>,
    pub provider: &'a str,
    pub model: &'a str,
    pub status: &'a str,
    pub input_tokens: i32,
    pub output_tokens: i32,
    pub cache_read_tokens: i32,
    pub cost_microdollars: i64,
    pub latency_ms: i32,
    pub created_at: DateTime<Utc>,
}

impl<'a> RequestSpec<'a> {
    #[must_use]
    pub fn completed(id: &str, user_id: &'a UserId) -> Self {
        Self {
            id: id.to_owned(),
            user_id,
            session_id: None,
            trace_id: None,
            context_id: Some(LEGACY_CONTEXT_ID),
            provider: "anthropic",
            model: "claude-test-model",
            status: "completed",
            input_tokens: 100,
            output_tokens: 20,
            cache_read_tokens: 0,
            cost_microdollars: 5_000,
            latency_ms: 250,
            created_at: Utc::now(),
        }
    }
}

pub async fn insert_request(pool: &PgPool, spec: &RequestSpec<'_>) {
    sqlx::query(
        "INSERT INTO ai_requests (
             id, request_id, user_id, session_id, trace_id, context_id,
             provider, model, input_tokens, output_tokens, tokens_used, cache_read_tokens,
             cost_microdollars, latency_ms, status, actor_kind, actor_id,
             created_at, updated_at)
         VALUES ($1, $1, $2, $3, $4, COALESCE($5, $16), $6, $7, $8, $9, $10, $11, $12, $13, $14,
                 'user', $2, $15, $15)",
    )
    .bind(&spec.id)
    .bind(spec.user_id.as_str())
    .bind(spec.session_id)
    .bind(spec.trace_id)
    .bind(spec.context_id)
    .bind(spec.provider)
    .bind(spec.model)
    .bind(spec.input_tokens)
    .bind(spec.output_tokens)
    .bind(spec.input_tokens + spec.output_tokens)
    .bind(spec.cache_read_tokens)
    .bind(spec.cost_microdollars)
    .bind(spec.latency_ms)
    .bind(spec.status)
    .bind(spec.created_at)
    .bind(LEGACY_CONTEXT_ID)
    .execute(pool)
    .await
    .expect("insert ai_request");
}

#[derive(Debug)]
pub struct DecisionSpec<'a> {
    pub id: String,
    pub user_id: &'a UserId,
    pub session_id: &'a str,
    pub context_id: &'a str,
    pub tool_name: &'a str,
    pub agent_id: Option<&'a str>,
    pub agent_scope: Option<&'a str>,
    pub decision: &'a str,
    pub policy: &'a str,
    pub reason: &'a str,
    pub created_at: DateTime<Utc>,
}

impl<'a> DecisionSpec<'a> {
    #[must_use]
    pub fn allow(id: &str, user_id: &'a UserId, session_id: &'a str) -> Self {
        Self {
            id: id.to_owned(),
            user_id,
            session_id,
            context_id: LEGACY_CONTEXT_ID,
            tool_name: "Bash",
            agent_id: None,
            agent_scope: None,
            decision: "allow",
            policy: "scope_check",
            reason: "within scope",
            created_at: Utc::now(),
        }
    }
}

pub async fn insert_decision(pool: &PgPool, spec: &DecisionSpec<'_>) {
    sqlx::query(
        "INSERT INTO governance_decisions (
             id, user_id, session_id, context_id, tool_name, agent_id, agent_scope,
             decision, policy, reason, actor_kind, actor_id, created_at)
         VALUES ($1, $2, $3, $11, $4, $5, $6, $7, $8, $9, 'user', $2, $10)",
    )
    .bind(&spec.id)
    .bind(spec.user_id.as_str())
    .bind(spec.session_id)
    .bind(spec.tool_name)
    .bind(spec.agent_id)
    .bind(spec.agent_scope)
    .bind(spec.decision)
    .bind(spec.policy)
    .bind(spec.reason)
    .bind(spec.created_at)
    .bind(spec.context_id)
    .execute(pool)
    .await
    .expect("insert governance decision");
}

#[derive(Debug)]
pub struct EventSpec<'a> {
    pub id: String,
    pub user_id: &'a UserId,
    pub session_id: &'a str,
    pub event_type: &'a str,
    pub tool_name: Option<&'a str>,
    pub created_at: DateTime<Utc>,
}

impl<'a> EventSpec<'a> {
    #[must_use]
    pub fn tool_use(id: &str, user_id: &'a UserId, session_id: &'a str) -> Self {
        Self {
            id: id.to_owned(),
            user_id,
            session_id,
            event_type: "claude_code_PostToolUse",
            tool_name: Some("Bash"),
            created_at: Utc::now(),
        }
    }
}

pub async fn insert_event(pool: &PgPool, spec: &EventSpec<'_>) {
    sqlx::query(
        "INSERT INTO plugin_usage_events
             (id, user_id, session_id, event_type, tool_name, created_at)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(&spec.id)
    .bind(spec.user_id.as_str())
    .bind(spec.session_id)
    .bind(spec.event_type)
    .bind(spec.tool_name)
    .bind(spec.created_at)
    .execute(pool)
    .await
    .expect("insert plugin usage event");
}

pub async fn insert_activity(
    pool: &PgPool,
    id: &str,
    user_id: &UserId,
    category: &str,
    action: &str,
) {
    sqlx::query(
        "INSERT INTO user_activity (id, user_id, category, action, entity_name, description)
         VALUES ($1, $2, $3, $4, 'fixture-entity', 'fixture activity')",
    )
    .bind(id)
    .bind(user_id.as_str())
    .bind(category)
    .bind(action)
    .execute(pool)
    .await
    .expect("insert user activity");
}

#[derive(Debug, Clone, Copy)]
pub struct AclRuleSpec<'a> {
    pub entity_type: &'a str,
    pub entity_id: &'a str,
    pub rule_type: &'a str,
    pub rule_value: &'a str,
    pub access: &'a str,
}

impl<'a> AclRuleSpec<'a> {
    #[must_use]
    pub const fn allow(
        entity_type: &'a str,
        entity_id: &'a str,
        rule_type: &'a str,
        rule_value: &'a str,
    ) -> Self {
        Self {
            entity_type,
            entity_id,
            rule_type,
            rule_value,
            access: "allow",
        }
    }

    #[must_use]
    pub const fn deny(
        entity_type: &'a str,
        entity_id: &'a str,
        rule_type: &'a str,
        rule_value: &'a str,
    ) -> Self {
        Self {
            access: "deny",
            ..Self::allow(entity_type, entity_id, rule_type, rule_value)
        }
    }
}

pub async fn insert_acl_rule(pool: &PgPool, spec: &AclRuleSpec<'_>) {
    sqlx::query(
        "INSERT INTO access_control_entities (entity_type, entity_id, default_included, source)
         VALUES ($1, $2, false, 'console:fixture')
         ON CONFLICT (entity_type, entity_id) DO NOTHING",
    )
    .bind(spec.entity_type)
    .bind(spec.entity_id)
    .execute(pool)
    .await
    .expect("insert access control entity");

    sqlx::query(
        "INSERT INTO access_control_rules
             (id, entity_type, entity_id, rule_type, rule_value, access, source)
         VALUES ($1, $2, $3, $4, $5, $6, 'console:fixture')",
    )
    .bind(unique("rule"))
    .bind(spec.entity_type)
    .bind(spec.entity_id)
    .bind(spec.rule_type)
    .bind(spec.rule_value)
    .bind(spec.access)
    .execute(pool)
    .await
    .expect("insert access control rule");
}

pub async fn insert_acl_entity(pool: &PgPool, entity_type: &str, entity_id: &str, default: bool) {
    sqlx::query(
        "INSERT INTO access_control_entities (entity_type, entity_id, default_included, source)
         VALUES ($1, $2, $3, 'code:test')
         ON CONFLICT (entity_type, entity_id) DO UPDATE SET default_included = EXCLUDED.default_included",
    )
    .bind(entity_type)
    .bind(entity_id)
    .bind(default)
    .execute(pool)
    .await
    .expect("insert access-control entity");
}

pub async fn set_project(pool: &PgPool, user_id: &UserId, project: Option<&str>) {
    sqlx::query("DELETE FROM project_members WHERE user_id = $1")
        .bind(user_id.as_str())
        .execute(pool)
        .await
        .expect("clear project members");
    sqlx::query("DELETE FROM group_members WHERE user_id = $1")
        .bind(user_id.as_str())
        .execute(pool)
        .await
        .expect("clear group members");
    let Some(project) = project else {
        return;
    };
    insert_project(pool, project, project).await;
    insert_project_member(pool, project, user_id, "manual").await;
    insert_group(pool, project, project).await;
    insert_group_member(pool, project, user_id, "manual").await;
}

pub async fn project_scope(pool: &PgPool, project: &str) -> SubjectScope {
    let ids: Vec<String> =
        sqlx::query_scalar("SELECT user_id FROM project_members WHERE project_id = $1")
            .bind(project)
            .fetch_all(pool)
            .await
            .expect("project scope");
    SubjectScope::Users(ids)
}

pub async fn insert_group(pool: &PgPool, id: &str, name: &str) {
    sqlx::query(
        "INSERT INTO groups (id, name, source) VALUES ($1, $2, 'dashboard')
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(id)
    .bind(name)
    .execute(pool)
    .await
    .expect("insert group");
}

pub async fn insert_group_member(pool: &PgPool, group_id: &str, user_id: &UserId, source: &str) {
    sqlx::query(
        "INSERT INTO group_members (group_id, user_id, source) VALUES ($1, $2, $3)
         ON CONFLICT DO NOTHING",
    )
    .bind(group_id)
    .bind(user_id.as_str())
    .bind(source)
    .execute(pool)
    .await
    .expect("insert group member");
}

pub async fn insert_project(pool: &PgPool, id: &str, name: &str) {
    sqlx::query(
        "INSERT INTO projects (id, name, source) VALUES ($1, $2, 'dashboard')
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(id)
    .bind(name)
    .execute(pool)
    .await
    .expect("insert project");
}

pub async fn insert_project_member(
    pool: &PgPool,
    project_id: &str,
    user_id: &UserId,
    source: &str,
) {
    sqlx::query(
        "INSERT INTO project_members (project_id, user_id, source) VALUES ($1, $2, $3)
         ON CONFLICT DO NOTHING",
    )
    .bind(project_id)
    .bind(user_id.as_str())
    .bind(source)
    .execute(pool)
    .await
    .expect("insert project member");
}

#[derive(Debug, Clone, Copy)]
pub struct EnvVarSpec<'a> {
    pub user: &'a str,
    pub plugin: &'a str,
    pub name: &'a str,
    pub value: &'a str,
    pub secret: bool,
}

pub async fn insert_env_var(pool: &PgPool, spec: EnvVarSpec<'_>) -> String {
    let id = unique("env");
    sqlx::query(
        "INSERT INTO plugin_env_vars (id, user_id, plugin_id, var_name, var_value, is_secret)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(&id)
    .bind(spec.user)
    .bind(spec.plugin)
    .bind(spec.name)
    .bind(spec.value)
    .bind(spec.secret)
    .execute(pool)
    .await
    .expect("insert plugin env var");
    id
}

pub async fn count_rows(pool: &PgPool, sql: &'static str, arg: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(sql)
        .bind(arg)
        .fetch_one(pool)
        .await
        .expect("count rows")
}

pub fn write_services_file(dir: &Path, rel: &str, contents: &str) {
    let path = dir.join(rel);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("create services subdirectory");
    }
    std::fs::write(path, contents).expect("write services file");
}
