-- The person an agent-only conversation's agents act for: whoever last
-- refilled its turn budget. Null until the first refill, when the creator
-- is used. Idempotent; the base schema carries the same column.
ALTER TABLE msg_conversations ADD COLUMN IF NOT EXISTS turn_owner TEXT;
