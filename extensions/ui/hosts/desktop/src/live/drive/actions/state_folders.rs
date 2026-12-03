//! The folders and owners the actions hold: the folders read under each
//! parent, the path to one, the choices a move offers, and who owns the
//! documents listed, named once and asked for once.

use systemprompt_identifiers::{DocumentFolderId, DocumentId, UserId};
use systemprompt_models::documents::AccessLevel;
use systemprompt_models::documents::client::{DriveDocument, DriveFolder, DrivePerson};

use super::abilities::DriveAbilities;
use super::state::DriveActions;

impl DriveActions {
    #[must_use]
    pub fn folders_under(&self, parent: Option<&DocumentFolderId>) -> &[DriveFolder] {
        self.folders
            .get(&parent.cloned())
            .map_or(&[][..], Vec::as_slice)
    }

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

    // Why: a folder takes a new name from its owner only, and the new name is
    // shown at once; the level read after the answer settles or puts it back.
    pub fn rename_folder(&mut self, id: &DocumentFolderId, name: &str) -> bool {
        let owner = self.find_folder(id).map(|f| f.owner_user_id.clone());
        if name.trim().is_empty() || !owner.is_some_and(|o| self.is_me(&o)) {
            return false;
        }
        for folder in self.folders.values_mut().flatten().filter(|f| &f.id == id) {
            name.clone_into(&mut folder.name);
        }
        true
    }

    #[must_use]
    pub fn find_folder(&self, id: &DocumentFolderId) -> Option<&DriveFolder> {
        self.folders.values().flatten().find(|f| &f.id == id)
    }

    // Why: the folders from the first under the root down to `id`; a folder
    // whose parent has not been read ends the path where it is known.
    #[must_use]
    pub fn folder_path(&self, id: &DocumentFolderId) -> Vec<&DriveFolder> {
        let mut path = Vec::new();
        let mut at = self.find_folder(id);
        while let Some(folder) = at {
            path.push(folder);
            at = folder.parent_id.as_ref().and_then(|p| self.find_folder(p));
            if path.len() > self.folders.values().map(Vec::len).sum() {
                break;
            }
        }
        path.reverse();
        path
    }

    // Why: every folder read, parents before their children, each at its
    // depth under the root, for the move picker.
    #[must_use]
    pub fn folder_choices(&self) -> Vec<(DocumentFolderId, String, u32)> {
        fn walk(
            actions: &DriveActions,
            parent: Option<&DocumentFolderId>,
            depth: u32,
            out: &mut Vec<(DocumentFolderId, String, u32)>,
        ) {
            for folder in actions.folders_under(parent) {
                out.push((folder.id.clone(), folder.name.clone(), depth));
                walk(actions, Some(&folder.id), depth.saturating_add(1), out);
            }
        }
        let mut out = Vec::new();
        walk(self, None, 0, &mut out);
        out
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
}
