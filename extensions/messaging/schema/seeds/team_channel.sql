-- The public '#team' channel, created once and owned by the earliest active admin.
--
-- Insert-if-absent, so a rename or a member change survives every boot. The
-- membership insert runs only while the channel has no members at all, so it
-- seeds the people present on the first boot after an admin exists and never
-- re-adds someone who left.
INSERT INTO msg_conversations (id, kind, name, created_by, visibility)
SELECT 'team', 'channel', 'team', u.id, 'public'
FROM users u
WHERE 'admin' = ANY(u.roles) AND u.status = 'active'
ORDER BY u.created_at
LIMIT 1
ON CONFLICT (id) DO NOTHING;

INSERT INTO msg_members (conversation_id, user_id, member_kind)
SELECT 'team', u.id, 'user'
FROM users u
WHERE u.status = 'active'
  AND u.account_kind = 'person'
  AND NOT u.is_bot
  AND EXISTS (SELECT 1 FROM msg_conversations c WHERE c.id = 'team')
  AND NOT EXISTS (SELECT 1 FROM msg_members m WHERE m.conversation_id = 'team')
ON CONFLICT (conversation_id, user_id) DO NOTHING;
