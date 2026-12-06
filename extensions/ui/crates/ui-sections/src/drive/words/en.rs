//! What the Drive section says in English.

use super::DriveSay;

#[must_use]
pub(super) const fn text(key: DriveSay) -> &'static str {
    match key {
        DriveSay::NotChanged => "The change was not made",
        DriveSay::NotUploaded => "The file was not uploaded",
        DriveSay::NotOpened => "This could not be opened",
        DriveSay::NotShared => "The sharing was not changed",
        DriveSay::NotCommented => "The comment was not posted",
        DriveSay::NotRestored => "The revision was not restored",
        DriveSay::NotDownloaded => "The file was not downloaded",
        DriveSay::Unreachable => {
            "No instance is signed in to reach the Drive. Sign in again, then retry."
        },
        DriveSay::NameEmpty => "Give it a name.",
        DriveSay::NameSeparator => "A name cannot hold a slash. Remove it, then save again.",
        DriveSay::IntoItself => "A folder cannot be moved into itself. Choose another folder.",
        DriveSay::NotText => "This file is not text this app can show.",
        DriveSay::FileUnread => "The file picked could not be read. Pick it again.",
        DriveSay::NotSaved => "The file could not be written there. Choose another place.",
        DriveSay::MissingFile => {
            "This file's contents are missing on the instance. An administrator must restore it."
        },
        DriveSay::CopyOf => "Copy of {{name}}",
        DriveSay::WithheldHere => "{{what}} is not available on this device yet.",
        DriveSay::CanUpload => "Uploading a file",
        DriveSay::CanPageView => "The page view of an office document",
        DriveSay::CanNewDocument => "Creating a document",
        DriveSay::CanClipboard => "Copying to the clipboard",
        DriveSay::CanSharing => "Sharing",
        DriveSay::CanRevisions => "The revision history",
        DriveSay::CanComments | DriveSay::FactComments => "Comments",
        DriveSay::CanDownload => "Downloading a file",
        DriveSay::FactAccess => "Access",
        DriveSay::FactFolder => "Folder",
        DriveSay::FactUpdated => "Updated",
        DriveSay::CommentsCount => "{{open}} open, {{resolved}} resolved",
        DriveSay::LevelView => "Can view",
        DriveSay::LevelComment => "Can comment",
        DriveSay::LevelEdit => "Can edit",
        DriveSay::LevelShare => "Can share",
        DriveSay::LevelOwn => "Owner",
    }
}
