//! The folders and owners the actions hold: the folders read under each
//! parent, and who owns the documents listed, named once and asked for once.

use systemprompt_drive::view::DocumentItem;
use systemprompt_identifiers::{DocumentFolderId, DocumentId, UserId};
use systemprompt_models::documents::AccessLevel;
use systemprompt_models::documents::client::{DriveDocument, DriveFolder, DrivePerson};

use super::abilities::DriveAbilities;
use super::answer::DriveAnswer;
use super::state::{DriveActions, DriveVerb};

impl DriveActions {
    pub(super) fn keep_folders(
        &mut self,
        parent: Option<DocumentFolderId>,
        mut folders: Vec<DriveFolder>,
    ) {
        folders.sort_by_key(|f| f.name.to_lowercase());
        self.folders.insert(parent, folders);
    }

    // Why: a folder just made is drawn before the next read of its level.
    pub(super) fn add_folder(&mut self, folder: DriveFolder) {
        let level = self.folders.entry(folder.parent_id.clone()).or_default();
        if !level.iter().any(|f| f.id == folder.id) {
            level.push(folder);
            level.sort_by_key(|f| f.name.to_lowercase());
        }
    }

    #[must_use]
    pub fn find_folder(&self, id: &DocumentFolderId) -> Option<&DriveFolder> {
        self.folders.values().flatten().find(|f| &f.id == id)
    }

    pub(super) fn record_owners(&mut self, documents: &[DriveDocument], paged: bool) {
        if !paged {
            self.owners.clear();
        }
        for document in documents {
            self.owners
                .insert(document.id.clone(), document.owner_user_id.clone());
            let level = document.my_access.as_deref().map(DriveAbilities::stated);
            if level.and_then(|a| a.level) == Some(AccessLevel::Own) {
                self.me = Some(document.owner_user_id.clone());
            }
        }
    }

    #[must_use]
    pub fn is_me(&self, user: &UserId) -> bool {
        self.me.as_ref() == Some(user)
    }

    #[must_use]
    pub fn owner_of(&self, id: &DocumentId) -> Option<&UserId> {
        self.owners.get(id)
    }

    #[must_use]
    pub fn owner_name(&self, user: &UserId) -> Option<&str> {
        self.owner_names.get(user)?.as_deref()
    }

    // Why: each owner is asked for once; one whose answer failed is asked
    // for again by the next listing.
    pub fn unnamed_owners(&mut self) -> Vec<UserId> {
        let mut asking: Vec<UserId> = self
            .owners
            .values()
            .filter(|u| !self.owner_names.contains_key(*u) && self.me.as_ref() != Some(*u))
            .cloned()
            .collect();
        asking.sort();
        asking.dedup();
        for user in &asking {
            self.owner_names.insert(user.clone(), None);
        }
        asking
    }

    pub(super) fn keep_owner_names(&mut self, people: Vec<DrivePerson>) {
        for person in people {
            let name = person.name.or(person.email);
            self.owner_names.insert(person.user_id, name);
        }
    }

    pub(super) fn forget_unnamed(&mut self) {
        self.owner_names.retain(|_, name| name.is_some());
    }

    // Why: the answers that put a document in the listing; any other is handed
    // back.
    pub(super) fn on_created(&mut self, answer: DriveAnswer) -> Option<DriveAnswer> {
        match answer {
            DriveAnswer::DocumentCreated { result } => match result {
                Ok(created) => {
                    let item = DocumentItem::from(&created.document);
                    if item.folder_id == self.showing && !self.items.iter().any(|i| i.id == item.id)
                    {
                        self.items.insert(0, item);
                    }
                },
                Err(problem) => self.fault(DriveVerb::CreateDocument, problem),
            },
            DriveAnswer::Copied { result, .. } => match result {
                Ok(created) => {
                    let item = DocumentItem::from(&created.document);
                    if item.folder_id == self.showing {
                        self.items.push(item);
                    }
                },
                Err(problem) => self.fault(DriveVerb::Copy, problem),
            },
            other => return Some(other),
        }
        None
    }
}
