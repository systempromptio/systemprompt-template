-- How each message was posted: by its author in an app ('person'), or by an
-- agent acting for its author ('agent', labelled with the agent's name).
-- Every message written before this migration was posted in an app.
ALTER TABLE msg_messages ADD COLUMN IF NOT EXISTS author_kind TEXT NOT NULL DEFAULT 'person';
ALTER TABLE msg_messages ADD COLUMN IF NOT EXISTS agent_label TEXT;
ALTER TABLE msg_messages DROP CONSTRAINT IF EXISTS msg_messages_author_kind_check;
ALTER TABLE msg_messages ADD CONSTRAINT msg_messages_author_kind_check CHECK (
    author_kind IN ('person', 'agent')
    AND (author_kind = 'agent') = (agent_label IS NOT NULL)
    AND (agent_label IS NULL OR char_length(agent_label) BETWEEN 1 AND 64)
);
