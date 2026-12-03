-- Slack-lite messaging: public and private channels, agent members,
-- system and agent authors, and cards. Idempotent; the base schema files
-- carry the same final shape for a fresh install.
ALTER TABLE msg_conversations ADD COLUMN IF NOT EXISTS visibility TEXT NOT NULL DEFAULT 'private';
ALTER TABLE msg_conversations ADD COLUMN IF NOT EXISTS turn_budget INT NOT NULL DEFAULT 0;
ALTER TABLE msg_conversations DROP CONSTRAINT IF EXISTS msg_conversations_visibility_check;
ALTER TABLE msg_conversations ADD CONSTRAINT msg_conversations_visibility_check
    CHECK (visibility IN ('public', 'private'));
ALTER TABLE msg_conversations DROP CONSTRAINT IF EXISTS msg_conversations_turn_budget_check;
ALTER TABLE msg_conversations ADD CONSTRAINT msg_conversations_turn_budget_check
    CHECK (turn_budget BETWEEN 0 AND 20);

ALTER TABLE msg_members DROP CONSTRAINT IF EXISTS msg_members_user_id_fkey;
ALTER TABLE msg_members ADD COLUMN IF NOT EXISTS member_kind TEXT NOT NULL DEFAULT 'user';
ALTER TABLE msg_members DROP CONSTRAINT IF EXISTS msg_members_member_kind_check;
ALTER TABLE msg_members ADD CONSTRAINT msg_members_member_kind_check
    CHECK (member_kind IN ('user', 'agent'));

ALTER TABLE msg_messages DROP CONSTRAINT IF EXISTS msg_messages_author_id_fkey;
ALTER TABLE msg_messages ADD COLUMN IF NOT EXISTS author_kind TEXT NOT NULL DEFAULT 'user';
ALTER TABLE msg_messages ADD COLUMN IF NOT EXISTS card_kind TEXT;
ALTER TABLE msg_messages ADD COLUMN IF NOT EXISTS card_id TEXT;
ALTER TABLE msg_messages ADD COLUMN IF NOT EXISTS card_title TEXT;
ALTER TABLE msg_messages DROP CONSTRAINT IF EXISTS msg_messages_author_kind_check;
ALTER TABLE msg_messages ADD CONSTRAINT msg_messages_author_kind_check
    CHECK (author_kind IN ('user', 'agent', 'system'));
ALTER TABLE msg_messages DROP CONSTRAINT IF EXISTS msg_messages_card_check;
ALTER TABLE msg_messages ADD CONSTRAINT msg_messages_card_check CHECK (
    (card_kind IS NULL AND card_id IS NULL AND card_title IS NULL)
    OR (card_kind IN ('session', 'document', 'approval') AND card_id IS NOT NULL AND card_title IS NOT NULL)
);

UPDATE msg_conversations SET visibility = 'public' WHERE id = 'team' AND visibility <> 'public';
