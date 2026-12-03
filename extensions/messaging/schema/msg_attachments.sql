CREATE TABLE IF NOT EXISTS msg_attachments (
    message_id TEXT NOT NULL REFERENCES msg_messages(id) ON DELETE CASCADE,
    document_id TEXT NOT NULL,
    PRIMARY KEY (message_id, document_id)
);
CREATE INDEX IF NOT EXISTS idx_msg_attachments_document ON msg_attachments(document_id);
