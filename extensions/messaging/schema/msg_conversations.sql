CREATE TABLE IF NOT EXISTS msg_conversations (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CONSTRAINT msg_conversations_kind_check CHECK (kind IN ('dm', 'channel')),
    name TEXT,
    dm_key TEXT,
    last_seq BIGINT NOT NULL DEFAULT 0,
    created_by TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    visibility TEXT NOT NULL DEFAULT 'private',
    turn_budget INT NOT NULL DEFAULT 0,
    turn_owner TEXT,
    agent_only BOOLEAN NOT NULL DEFAULT false,
    CONSTRAINT msg_conversations_dm_key_check CHECK ((kind = 'dm') = (dm_key IS NOT NULL)),
    CONSTRAINT msg_conversations_channel_name_check CHECK (kind = 'dm' OR name IS NOT NULL),
    CONSTRAINT msg_conversations_visibility_check CHECK (visibility IN ('public', 'private')),
    CONSTRAINT msg_conversations_turn_budget_check CHECK (turn_budget BETWEEN 0 AND 20)
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_msg_conversations_dm_key ON msg_conversations(dm_key) WHERE dm_key IS NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS uq_msg_conversations_channel_name ON msg_conversations(lower(name)) WHERE kind = 'channel';
CREATE INDEX IF NOT EXISTS idx_msg_conversations_created_by ON msg_conversations(created_by);
