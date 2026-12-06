//! The Drive: the instance's documents and folders, as every host holds them.
//!
//! [`DriveState`] is the section: the scope and folder shown, the entries
//! last read, the search and the order, the selection, the one sheet open
//! (a row's menu, a name, a move, a trash confirmation, Share, comments,
//! revisions) and the open document. A view sends a [`DriveIntent`];
//! [`dispatch`] moves the state and hands the host a [`DriveRequest`]
//! through its [`DrivePort`]; the host carries it out its own way and gives
//! back a [`DriveAnswer`], which [`answer`] takes in. A request a host cannot
//! serve is answered `Refused` with [`DriveProblem::Withheld`], and the page
//! says so.

pub mod intent;
pub mod model;
pub mod port;
pub mod problem;
pub mod reduce;
pub mod sharing;
pub mod shown;
pub mod state;
pub mod words;

pub use intent::DriveIntent;
pub use port::{DriveAnswer, DriveAsked, DrivePort, DriveRequest};
pub use problem::{DriveCapability, DriveNotice, DriveNoticeTitle, DriveProblem};
pub use reduce::{answer, dispatch, enter, open_document};
pub use shown::{Filters, Layout, Upload, UploadStage};
pub use state::{
    DriveBody, DrivePage, DrivePending, DriveSheet, DriveState, MovePicker, NameAsk, NameForm,
    Reader, Ticket, TrashAsk, Trashed,
};
pub use words::DriveSay;

#[cfg(test)]
mod model_tests;
