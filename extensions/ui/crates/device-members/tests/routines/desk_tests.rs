use std::sync::Arc;

use systemprompt::routines::proposals::ProposalDesk;
use systemprompt_device_members::routines::RoutinesExtension;

use crate::routines::context::{context, provide};

#[tokio::test]
async fn the_member_provides_the_desk_a_headless_run_answers_on() {
    let root = tempfile::tempdir().unwrap();
    let extension = Arc::new(RoutinesExtension::default());
    let resolved = provide(&extension, &context(root.path()));
    assert!(resolved.find::<Arc<ProposalDesk>>().is_some());
}
