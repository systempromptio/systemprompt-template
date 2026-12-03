CREATE TABLE IF NOT EXISTS msg_pending_grants (
    conversation_id TEXT NOT NULL REFERENCES msg_conversations(id) ON DELETE CASCADE,
    document_id TEXT NOT NULL,
    sharer_id TEXT NOT NULL,
    member_id TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (conversation_id, document_id, sharer_id, member_id)
);
CREATE INDEX IF NOT EXISTS idx_msg_pending_grants_sharer ON msg_pending_grants(conversation_id, sharer_id);
CREATE INDEX IF NOT EXISTS idx_msg_pending_grants_member ON msg_pending_grants(member_id);
