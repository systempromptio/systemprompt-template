//! The members directory and each conversation's mode.
//!
//! The directory pages core's user list (a search when a query is given) in
//! its own order, keeping only the members [`can_see`] admits, and names the
//! direct message the caller already has with each. The cursor is the number
//! of accounts read so far; a search reaches the first 100 matches, the most
//! core returns for one.

use systemprompt::identifiers::UserId;
use systemprompt::users::User;

use super::MessagingService;
use crate::MessagingError;
use crate::authorship::{AuthorKind, RECENT_WINDOW, conversation_mode};
use crate::directory::{
    DEFAULT_PEOPLE_PAGE, MAX_PEOPLE_PAGE, Member, MemberPage, PeopleQuery, can_see, member_kind,
    parse_cursor,
};
use crate::models::ConversationView;
use crate::service::dm_key;

const SCAN_BATCH: i64 = 100;

impl MessagingService {
    pub(crate) async fn people(
        &self,
        caller: &UserId,
        query: &PeopleQuery,
    ) -> Result<MemberPage, MessagingError> {
        let viewer = self
            .users
            .find_by_id(caller)
            .await?
            .ok_or(MessagingError::Invalid("the caller must be an active user"))?;
        let limit = query
            .limit
            .unwrap_or(DEFAULT_PEOPLE_PAGE)
            .clamp(1, MAX_PEOPLE_PAGE);
        let search = query
            .query
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty());
        let mut offset = parse_cursor(query.cursor.as_deref())?;
        let mut seen: Vec<User> = Vec::new();
        let next_cursor = loop {
            let batch = self.scan(search, offset).await?;
            let exhausted = !i64::try_from(batch.len()).is_ok_and(|count| count >= SCAN_BATCH);
            let mut full = false;
            for user in batch {
                offset += 1;
                if can_see(&viewer, &user) {
                    seen.push(user);
                }
                if i64::try_from(seen.len()).is_ok_and(|count| count >= limit) {
                    full = true;
                    break;
                }
            }
            if full {
                break Some(offset.to_string());
            }
            if exhausted {
                break None;
            }
        };
        Ok(MemberPage {
            members: self.with_dms(caller, seen).await?,
            next_cursor,
        })
    }

    async fn scan(&self, search: Option<&str>, offset: i64) -> Result<Vec<User>, MessagingError> {
        let users = match search {
            None => {
                self.users
                    .list_including_anonymous(SCAN_BATCH, offset)
                    .await?
            },
            Some(text) => {
                let skip = usize::try_from(offset).unwrap_or(usize::MAX);
                self.users
                    .search_including_anonymous(text, offset.saturating_add(SCAN_BATCH))
                    .await?
                    .into_iter()
                    .skip(skip)
                    .collect()
            },
        };
        Ok(users)
    }

    async fn with_dms(
        &self,
        caller: &UserId,
        users: Vec<User>,
    ) -> Result<Vec<Member>, MessagingError> {
        let keys: Vec<String> = users.iter().map(|user| dm_key(caller, &user.id)).collect();
        let dms = self.directory.list_dms_by_keys(&keys).await?;
        Ok(users
            .into_iter()
            .map(|user| {
                let key = dm_key(caller, &user.id);
                let dm_conversation_id = if &user.id == caller {
                    None
                } else {
                    dms.iter()
                        .find(|dm| dm.dm_key == key)
                        .map(|dm| dm.id.clone())
                };
                Member {
                    kind: member_kind(&user),
                    id: user.id,
                    username: user.name,
                    display_name: user.display_name,
                    dm_conversation_id,
                }
            })
            .collect())
    }

    pub(super) async fn with_modes(
        &self,
        mut views: Vec<ConversationView>,
    ) -> Result<Vec<ConversationView>, MessagingError> {
        let ids: Vec<String> = views
            .iter()
            .map(|view| view.id.as_str().to_owned())
            .collect();
        let rows = self
            .directory
            .list_recent_sender_kinds(&ids, RECENT_WINDOW)
            .await?;
        for view in &mut views {
            if let Some(row) = rows.iter().find(|row| row.conversation_id == view.id) {
                let kinds: Vec<AuthorKind> = row
                    .kinds
                    .iter()
                    .map(|kind| AuthorKind::from_column(kind))
                    .collect();
                view.mode = conversation_mode(&kinds);
            }
        }
        Ok(views)
    }
}
