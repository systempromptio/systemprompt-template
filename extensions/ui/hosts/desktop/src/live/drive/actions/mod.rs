//! The Drive's actions as the host carries them out.
//!
//! Every Drive client call as a request and its answer, the optimistic
//! changes a write makes to the listing until it answers, the person's
//! abilities on a document, the uploads with their progress, and the watch's
//! cadence. Nothing here draws; the views read the state.

mod abilities;
mod answer;
mod call;
mod call_documents;
mod call_share;
mod optimism;
mod request;
mod run;
mod state;
mod state_answers;
mod state_folders;
mod state_uploads;
mod upload;
mod watch;

pub use abilities::{DriveAbilities, DriveAbility};
pub use answer::DriveAnswer;
pub use call::call;
pub use optimism::{OpTicket, Optimism};
pub use request::DriveRequest;
pub(crate) use run::{answered, uploaded};
pub use state::{DriveActions, DriveFault, DriveVerb};
pub use upload::{
    DriveUploadItem, DriveUploadJob, DriveUploads, UploadFault, UploadStage, UploadTicket, upload,
};
pub use watch::{DriveWatch, FOCUS_GAP, IDLE, LEAST_WAIT, PUSHED, WATCHED};
