-- No template view reads a table core owns. `user_last_seen` and
-- `v_all_activity` had no reader. `user_groups` becomes the declarative
-- function `user_groups_of`, which derives `unassigned` from the people its
-- caller passes in. `skill_invocation_events` is redefined declaratively
-- over `analysis_skill_events` and needs nothing here.
DROP VIEW IF EXISTS user_last_seen;
DROP VIEW IF EXISTS v_all_activity;
DROP VIEW IF EXISTS user_groups;
