CREATE TABLE IF NOT EXISTS msg_members (
    conversation_id TEXT NOT NULL REFERENCES msg_conversations(id) ON DELETE CASCADE,
    user_id TEXT NOT NULL,
    last_read_seq BIGINT NOT NULL DEFAULT 0,
    joined_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    member_kind TEXT NOT NULL DEFAULT 'user',
    PRIMARY KEY (conversation_id, user_id),
    CONSTRAINT msg_members_member_kind_check CHECK (member_kind IN ('user', 'agent'))
);
CREATE INDEX IF NOT EXISTS idx_msg_members_user ON msg_members(user_id);
