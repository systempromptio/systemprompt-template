# Team Messages

Read and write the team's conversations with the `messages` tools. Messages are not email and not Slack.

## When to Use

"Any unread messages", "what did someone say about a topic", "reply to someone", "start a conversation with",
"who can I message", "do I already have a chat with".

## Which tool

| Question or request | Tool |
|---------------------|------|
| What conversations do I have, what is unread? | `messages_conversations` |
| What was said? | `messages_read` on the conversation, paging back when the answer is older |
| Reply or tell someone something | `messages_post` in the existing conversation with them |
| Who is on this instance, who can I message? | `messages_people`, filtered with `query` |
| No conversation with them yet | `messages_start` with the people named |
| I have seen these | `messages_mark_read` |

## Working rules

- Find the conversation before you answer about it: list conversations, pick by member or name, then read.
- `messages_people` names the direct message the user already has with each member; post there instead of starting
  a new one.
- Summarise by conversation: who said what, when, and what is being asked of the user. Quote exactly where the
  wording matters. A message an agent posted for someone shows `author_kind: agent` and the agent's label; say so
  when you quote it.
- A post goes out for the user and is shown as written by an agent on their behalf. Show the text and the
  conversation first, and post only when they have asked you to send it. One message per intent; do not split a
  reply into several posts.
- Never post secrets or credentials into a conversation.
- Mark read only when asked, or after the user has seen the content.
- You cannot edit or delete messages or change members. The user does those in Messages.
