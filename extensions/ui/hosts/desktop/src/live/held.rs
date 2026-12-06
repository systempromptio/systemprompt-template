//! What the host keeps beside the services for as long as they run: the
//! instance ledger once it opened, each document's live channel, the PDF
//! render thread and the farm watch of the applied instance.

use std::sync::Mutex;

use systemprompt_harness::client::instances::InstanceBook;
use systemprompt_identifiers::DocumentId;
use systemprompt_traits::OwnedTask;

use super::scheduled::runs::RunsService;
use crate::platform::pdf::worker::PdfWorker;

#[derive(Default)]
// Why: lint-ok: core-duplicate the desktop app's held workers and ledger, not the Held trait type
pub(crate) struct Held {
    // Why: none until the ledger first opens; a failed open is tried again
    // on the next read.
    pub(super) book: Mutex<Option<InstanceBook>>,
    pub(super) channels: Mutex<Vec<(DocumentId, OwnedTask<()>)>>,
    // Why: one render thread, started on the first PDF page asked.
    pub(super) pdf: Mutex<Option<PdfWorker>>,
    // Why: kept with the instance it was made for.
    pub(super) runs: Mutex<Option<(u64, RunsService)>>,
}
