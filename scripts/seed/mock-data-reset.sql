-- Remove exactly the rows scripts/seed/mock-data.sql inserted: children
-- before parents, every predicate anchored to the `mock-seed-` prefix or the
-- `@mock.invalid` mock users. Never TRUNCATE: the database may hold real rows.
\set ON_ERROR_STOP on

BEGIN;
DELETE FROM logs WHERE id LIKE 'mock-seed-%';
DELETE FROM mcp_tool_executions WHERE trace_id LIKE 'mock-seed-%';
DELETE FROM governance_decisions WHERE id LIKE 'mock-seed-%';
DELETE FROM agent_tasks WHERE task_id LIKE 'mock-seed-%';
DELETE FROM ai_request_messages WHERE request_id LIKE 'mock-seed-%';
DELETE FROM ai_requests WHERE id LIKE 'mock-seed-%';
DELETE FROM user_contexts WHERE context_id LIKE 'mock-seed-%';
DELETE FROM user_sessions WHERE session_id LIKE 'mock-seed-%';
DELETE FROM users WHERE email LIKE 'mock-user-%@mock.invalid';
COMMIT;

SELECT 'mock-seed: removed; ' ||
       (SELECT count(*) FROM ai_requests WHERE id LIKE 'mock-seed-%') || ' ai_requests and ' ||
       (SELECT count(*) FROM users WHERE email LIKE 'mock-user-%@mock.invalid') || ' users remain' AS summary;
