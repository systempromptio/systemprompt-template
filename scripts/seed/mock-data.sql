-- Mock data for the admin console on a local database. Enough rows for every
-- dashboard panel (requests, costs, governance, tools, sessions, tasks, logs)
-- to draw something; all of it generated here with generate_series. NEVER run
-- against production. Columns follow tests/fixtures/schema/release-baseline-*.sql
-- plus the later core migrations (ai_requests status/traffic/usage_source,
-- logs.user_id NOT NULL, agent_tasks TASK_STATE_* states).
--
-- Idempotent: a second run finds the marker row and stops. Every id carries
-- the `mock-seed-` prefix except users.id, which stays a UUID because user
-- ids are parsed as one; users are `mock-user-N@mock.invalid`. Remove exactly
-- these rows with scripts/seed/mock-data-reset.sql. Timestamps spread over the
-- last 90 days (requests), 30 days (governance, tools, tasks) and 14 days (logs).
\set ON_ERROR_STOP on

SELECT EXISTS (SELECT 1 FROM ai_requests WHERE id = 'mock-seed-req-1') AS seeded \gset
\if :seeded
\echo 'mock-seed: already seeded, nothing to do'
\quit
\endif

BEGIN;

INSERT INTO users (id, name, email, display_name, status, email_verified, roles)
SELECT md5('mock-seed-user-' || g)::uuid::text,
       'mock-user-' || g,
       'mock-user-' || g || '@mock.invalid',
       'Mock User ' || g,
       'active', true,
       ARRAY['user']
FROM generate_series(1, 6) AS g
ON CONFLICT DO NOTHING;

CREATE TEMP TABLE mock_users AS
SELECT row_number() OVER (ORDER BY email) - 1 AS n, id
FROM users WHERE email LIKE 'mock-user-%@mock.invalid';
CREATE TEMP TABLE mock_n AS SELECT count(*)::int AS c FROM mock_users;

INSERT INTO user_sessions (session_id, user_id, started_at, last_activity_at,
    client_type, session_source, user_agent, device_type)
SELECT 'mock-seed-sess-' || g, u.id, ts, ts + interval '40 minutes',
       'firstparty', (ARRAY['bridge','web','cli'])[1 + g % 3],
       'mock-seed-agent/1.0', 'desktop'
FROM (SELECT g, now() - make_interval(secs => (random() * 30 * 86400)::int) AS ts
      FROM generate_series(0, 39) AS g) AS s
JOIN mock_users u ON u.n = s.g % (SELECT c FROM mock_n);

INSERT INTO user_contexts (context_id, user_id, session_id, name, kind)
SELECT 'mock-seed-ctx-' || g, u.id, 'mock-seed-sess-' || (g % 40),
       'Mock conversation ' || g, 'user'
FROM generate_series(0, 159) AS g
JOIN mock_users u ON u.n = g % (SELECT c FROM mock_n);

-- ~2,000 inference requests over 90 days: five models, mostly completed,
-- some failed, a few rejected by policy.
INSERT INTO ai_requests (
    id, request_id, user_id, session_id, context_id, gateway_conversation_id, trace_id,
    provider, served_provider, model, requested_model,
    input_tokens, output_tokens, tokens_used, cache_read_tokens, cache_hit,
    cost_microdollars, latency_ms, upstream_latency_ms, finish_reason,
    is_streaming, status, error_message, actor_kind, actor_id,
    client_kind, wire_protocol, client_attestation, has_offered_tools,
    created_at, updated_at, completed_at)
SELECT 'mock-seed-req-' || g, 'mock-seed-req-' || g, c.user_id, c.session_id,
       c.context_id, c.context_id, 'mock-seed-trace-' || g,
       CASE WHEN st = 'rejected' THEN NULL ELSE m.provider END,
       CASE WHEN st = 'rejected' THEN NULL ELSE m.provider END,
       CASE WHEN st = 'rejected' THEN NULL ELSE m.model END, m.model,
       it, ot, it + ot, it / 3, (g % 4 = 0),
       CASE WHEN st = 'completed' THEN (it * m.in_rate + ot * m.out_rate)::bigint ELSE 0 END,
       lat, lat - 40,
       CASE WHEN st = 'completed' THEN 'end_turn' END,
       (g % 3 <> 0), st,
       CASE st WHEN 'failed' THEN 'upstream 529 overloaded' WHEN 'rejected' THEN 'refused by policy' END,
       'user', c.user_id, 'claude-code', m.wire, 'declared', true,
       ts, ts, ts + make_interval(secs => lat / 1000.0)
FROM (
    SELECT g,
           now() - make_interval(secs => (random() * 90 * 86400)::int) AS ts,
           (500 + random() * 20000)::int AS it,
           (50 + random() * 4000)::int AS ot,
           (300 + random() * 9000)::int AS lat,
           CASE WHEN g % 50 = 0 THEN 'rejected' WHEN g % 33 = 0 THEN 'failed' ELSE 'completed' END AS st
    FROM generate_series(1, 2000) AS g
) AS r
JOIN user_contexts c ON c.context_id = 'mock-seed-ctx-' || (r.g % 160)
JOIN (VALUES
    (0, 'anthropic', 'claude-sonnet-5-5', 2.0, 10.0, 'anthropic.messages'),
    (1, 'anthropic', 'claude-opus-5-5', 4.0, 20.0, 'anthropic.messages'),
    (2, 'anthropic', 'claude-haiku-5-5', 0.1, 0.5, 'anthropic.messages'),
    (3, 'gemini', 'gemini-2.5-pro', 1.25, 10.0, 'anthropic.messages'),
    (4, 'openai', 'gpt-5-mini', 0.25, 2.0, 'openai.chat')
) AS m(k, provider, model, in_rate, out_rate, wire) ON m.k = (r.g * 7) % 5;

INSERT INTO ai_request_messages (request_id, role, content, sequence_number, created_at, updated_at)
SELECT r.id, x.role, x.content, x.seq, r.created_at, r.created_at
FROM ai_requests r
CROSS JOIN LATERAL (VALUES
    ('user', 'Mock prompt for ' || r.id || ': summarise the open pull requests.', 0),
    ('assistant', 'Mock reply: three pull requests are open and two need review.', 1)
) AS x(role, content, seq)
WHERE r.id LIKE 'mock-seed-req-%';

-- Governance decisions: mostly allow, some warn, a few deny.
INSERT INTO governance_decisions (
    id, user_id, session_id, context_id, tool_name, decision, policy, reason,
    plugin_id, actor_kind, actor_id, trace_id, created_at)
SELECT 'mock-seed-gov-' || g, c.user_id, 'mock-seed-sess-' || (g % 40), c.context_id,
       (ARRAY['Bash','Read','Edit','Write','WebFetch','mcp__systemprompt__list_agents'])[1 + g % 6],
       d.decision,
       (ARRAY['scope','secret_scan','blocklist','rate_limit'])[1 + g % 4],
       CASE d.decision WHEN 'allow' THEN 'within scope' WHEN 'warn' THEN 'warn mode: would block' ELSE 'blocked by policy' END,
       'systemprompt', 'user', c.user_id, 'mock-seed-gtrace-' || g,
       now() - make_interval(secs => (random() * 30 * 86400)::int)
FROM generate_series(1, 400) AS g
JOIN user_contexts c ON c.context_id = 'mock-seed-ctx-' || (g % 160)
CROSS JOIN LATERAL (SELECT CASE WHEN g % 20 = 0 THEN 'deny' WHEN g % 6 = 0 THEN 'warn' ELSE 'allow' END AS decision) AS d;

INSERT INTO mcp_tool_executions (
    mcp_execution_id, tool_name, server_name, started_at, completed_at, execution_time_ms,
    input, output, status, error_message, user_id, session_id, context_id, trace_id,
    actor_kind, actor_id, source, created_at)
SELECT md5('mock-seed-mcp-' || r.g)::uuid::text,
       t.tool, 'systemprompt', ts, ts + make_interval(secs => ms / 1000.0), ms,
       '{"mock":true}', CASE WHEN r.g % 15 = 0 THEN NULL ELSE '{"ok":true}' END,
       CASE WHEN r.g % 15 = 0 THEN 'failed' ELSE 'success' END,
       CASE WHEN r.g % 15 = 0 THEN 'mock tool failure' END,
       c.user_id, 'mock-seed-sess-' || (r.g % 40), c.context_id, 'mock-seed-mtrace-' || r.g,
       'user', c.user_id, 'in_process', ts
FROM (
    SELECT g, now() - make_interval(secs => (random() * 30 * 86400)::int) AS ts,
           (20 + random() * 3000)::int AS ms
    FROM generate_series(1, 300) AS g
) AS r
JOIN user_contexts c ON c.context_id = 'mock-seed-ctx-' || (r.g % 160)
JOIN (VALUES
    (0, 'list_agents'), (1, 'users_show'), (2, 'admin_cli'), (3, 'analytics_overview')
) AS t(k, tool) ON t.k = r.g % 4;

INSERT INTO agent_tasks (task_id, context_id, status, status_timestamp, user_id, session_id,
    trace_id, agent_name, started_at, completed_at, execution_time_ms, error_message,
    created_at, updated_at)
SELECT 'mock-seed-task-' || r.g, c.context_id, st, ts + make_interval(secs => ms / 1000.0),
       c.user_id, c.session_id, 'mock-seed-ttrace-' || r.g,
       (ARRAY['developer_agent','associate_agent'])[1 + r.g % 2],
       ts, CASE WHEN st = 'TASK_STATE_WORKING' THEN NULL ELSE ts + make_interval(secs => ms / 1000.0) END,
       CASE WHEN st = 'TASK_STATE_WORKING' THEN NULL ELSE ms END,
       CASE WHEN st = 'TASK_STATE_FAILED' THEN 'mock task failure' END,
       ts, ts
FROM (
    SELECT g, now() - make_interval(secs => (random() * 30 * 86400)::int) AS ts,
           (1000 + random() * 60000)::int AS ms,
           CASE WHEN g % 17 = 0 THEN 'TASK_STATE_FAILED' WHEN g % 29 = 0 THEN 'TASK_STATE_WORKING'
                ELSE 'TASK_STATE_COMPLETED' END AS st
    FROM generate_series(1, 120) AS g
) AS r
JOIN user_contexts c ON c.context_id = 'mock-seed-ctx-' || (r.g % 160);

INSERT INTO logs (id, "timestamp", level, module, message, user_id, trace_id)
SELECT 'mock-seed-log-' || g,
       now() - make_interval(secs => (random() * 14 * 86400)::int),
       CASE WHEN g % 40 = 0 THEN 'ERROR' WHEN g % 9 = 0 THEN 'WARN' WHEN g % 5 = 0 THEN 'DEBUG' ELSE 'INFO' END,
       (ARRAY['gateway','governance','mcp','scheduler','admin'])[1 + g % 5],
       'mock log line ' || g,
       u.id, 'mock-seed-trace-' || (1 + g % 2000)
FROM generate_series(1, 1000) AS g
JOIN mock_users u ON u.n = g % (SELECT c FROM mock_n);

COMMIT;

SELECT 'mock-seed: ' ||
       (SELECT count(*) FROM users WHERE email LIKE 'mock-user-%@mock.invalid') || ' users, ' ||
       (SELECT count(*) FROM user_sessions WHERE session_id LIKE 'mock-seed-%') || ' sessions, ' ||
       (SELECT count(*) FROM ai_requests WHERE id LIKE 'mock-seed-%') || ' ai_requests, ' ||
       (SELECT count(*) FROM ai_request_messages WHERE request_id LIKE 'mock-seed-%') || ' messages, ' ||
       (SELECT count(*) FROM governance_decisions WHERE id LIKE 'mock-seed-%') || ' governance_decisions, ' ||
       (SELECT count(*) FROM mcp_tool_executions WHERE trace_id LIKE 'mock-seed-%') || ' mcp_tool_executions, ' ||
       (SELECT count(*) FROM agent_tasks WHERE task_id LIKE 'mock-seed-%') || ' agent_tasks, ' ||
       (SELECT count(*) FROM logs WHERE id LIKE 'mock-seed-%') || ' logs' AS summary;
