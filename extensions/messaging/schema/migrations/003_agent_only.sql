-- Agent-only is a stored fact set when a conversation is created, never read
-- off its current members, so a private group whose people all leave stays
-- private. Backfills only channels the old rule created agent-only: public,
-- with turns left, at least one agent and no people. Pending document grants
-- record what a sharer still owes a member who joined or was added without
-- the sharer's bearer. Idempotent; the base schema carries the same shape.
ALTER TABLE msg_conversations ADD COLUMN IF NOT EXISTS agent_only BOOLEAN NOT NULL DEFAULT false;

UPDATE msg_conversations c
SET agent_only = true
WHERE NOT c.agent_only
  AND c.kind = 'channel'
  AND c.visibility = 'public'
  AND c.turn_budget > 0
  AND EXISTS (SELECT 1 FROM msg_members a WHERE a.conversation_id = c.id AND a.member_kind = 'agent')
  AND NOT EXISTS (SELECT 1 FROM msg_members p WHERE p.conversation_id = c.id AND p.member_kind = 'user');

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
