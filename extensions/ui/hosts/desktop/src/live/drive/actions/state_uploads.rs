//! Two answers the actions keep on their own: a finished upload put in the
//! listing it was sent to, and a thumbnail kept for the browser's cards.

use systemprompt_drive::client::DriveThumbnail;
use systemprompt_drive::view::DocumentItem;
use systemprompt_identifiers::DocumentId;
use systemprompt_models::documents::client::ThumbnailSize;

use super::state::{DriveActions, DriveVerb};
use super::upload::UploadFault;
use crate::live::destinations::drive::DriveProblem;

impl DriveActions {
    pub(super) fn uploaded(
        &mut self,
        ticket: super::upload::UploadTicket,
        result: Result<Box<systemprompt_models::documents::client::DriveCreated>, UploadFault>,
    ) {
        match result {
            Ok(created) => {
                let item = DocumentItem::from(&created.document);
                self.uploads.finished(ticket, Ok(item.id.clone()));
                if item.folder_id == self.showing && !self.items.iter().any(|i| i.id == item.id) {
                    self.items.insert(0, item);
                }
            },
            Err(fault) => {
                if let UploadFault::Problem(problem) = fault {
                    self.fault(DriveVerb::Upload, problem);
                }
                self.uploads.finished(ticket, Err(fault));
            },
        }
    }

    pub(super) fn thumbnail(
        &mut self,
        id: DocumentId,
        size: ThumbnailSize,
        result: Result<Box<DriveThumbnail>, DriveProblem>,
    ) {
        match result {
            Ok(thumb) => self.keep_thumbnail(id, size, *thumb),
            Err(problem) => self.fault(DriveVerb::Thumbnail, problem),
        }
    }

}
