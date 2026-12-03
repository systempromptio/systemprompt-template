CREATE TABLE IF NOT EXISTS msg_messages (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES msg_conversations(id) ON DELETE CASCADE,
    seq BIGINT NOT NULL,
    author_id TEXT NOT NULL,
    body TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    edited_at TIMESTAMPTZ,
    deleted_at TIMESTAMPTZ,
    author_kind TEXT NOT NULL DEFAULT 'user',
    card_kind TEXT,
    card_id TEXT,
    card_title TEXT,
    CONSTRAINT msg_messages_seq_unique UNIQUE (conversation_id, seq),
    CONSTRAINT msg_messages_body_check CHECK (deleted_at IS NOT NULL OR char_length(body) BETWEEN 1 AND 8000),
    CONSTRAINT msg_messages_author_kind_check CHECK (author_kind IN ('user', 'agent', 'system')),
    CONSTRAINT msg_messages_card_check CHECK (
        (card_kind IS NULL AND card_id IS NULL AND card_title IS NULL)
        OR (card_kind IN ('session', 'document', 'approval') AND card_id IS NOT NULL AND card_title IS NOT NULL)
    )
);
CREATE INDEX IF NOT EXISTS idx_msg_messages_author ON msg_messages(author_id);
