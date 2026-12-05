-- `tool_activity` (46_tool_artifacts.sql) reads core's `tool_call_ledger`
-- view, and PostgreSQL refuses to drop a view another view reads. Core's mcp
-- migrations drop and re-create `tool_call_ledger` when they reshape the
-- columns under it, and they run before this member's dependent phase, so the
-- web view is dropped here, ahead of every migration, and 46_tool_artifacts.sql
-- lays it down again in the dependent phase of the same boot.
DROP VIEW IF EXISTS tool_activity;
