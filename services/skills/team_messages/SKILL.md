# Team Messages

Read and write the team's conversations with the `messages` tools. Messages are not email and not Slack.

## When to Use

"Any unread messages", "what did someone say about a topic", "reply to someone", "start a conversation with".

## Which tool

| Question or request | Tool |
|---------------------|------|
| What conversations do I have, what is unread? | `messages_conversations` |
| What was said? | `messages_read` on the conversation, paging back when the answer is older |
| Reply or tell someone something | `messages_post` in the existing conversation with them |
| No conversation with them yet | `messages_start` with the people named |
| I have seen these | `messages_mark_read` |

## Working rules

- Find the conversation before you answer about it: list conversations, pick by member or name, then read.
- Summarise by conversation: who said what, when, and what is being asked of the user. Quote exactly where the
  wording matters.
- A post goes out under the user's name. Show the text and the conversation first, and post only when they have
  asked you to send it. One message per intent; do not split a reply into several posts.
- Never post secrets or credentials into a conversation.
- Mark read only when asked, or after the user has seen the content.
- You cannot edit or delete messages or change members. The user does those in Messages.
