use std::time::Duration;

use systemprompt_harness_shell::app::single_instance::{Instance, InstanceError, acquire, serve};
use systemprompt_harness_views::app::deeplink::LaunchRequest;
use systemprompt_traits::BackgroundTasks;

use crate::TestResult;

fn runtime() -> std::io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
}

#[test]
fn a_second_start_hands_its_link_to_the_first() -> TestResult {
    let dir = tempfile::tempdir()?;
    let scheme = systemprompt_harness_brand::identity().scheme();
    let link = format!("{scheme}://settings?page=about");
    let project = dir.path().join("work");
    let argument = project.to_string_lossy().into_owned();
    runtime()?.block_on(async {
        let Instance::Primary(guard) = acquire(dir.path(), Vec::new()).await? else {
            return Err("the first start must hold the lock".into());
        };
        let tasks = BackgroundTasks::new();
        let (sender, mut received) = tokio::sync::mpsc::unbounded_channel();
        serve(guard, scheme, &tasks, sender);
        let second = acquire(dir.path(), vec![link.clone(), argument]).await?;
        if !matches!(second, Instance::Forwarded) {
            return Err("the second start must hand off".into());
        }
        let expected = LaunchRequest {
            directory: Some(project),
            links: vec![link],
        };
        if received.recv().await != Some(expected) {
            return Err("the first start did not receive the hand-off".into());
        }
        if !tasks
            .shutdown_or_abort(Duration::from_secs(1))
            .await
            .is_drained()
        {
            return Err("the listener did not stop".into());
        }
        Ok(())
    })
}

#[test]
fn a_second_start_is_refused_when_the_first_does_not_answer() -> TestResult {
    let dir = tempfile::tempdir()?;
    runtime()?.block_on(async {
        let Instance::Primary(_guard) = acquire(dir.path(), Vec::new()).await? else {
            return Err("the first start must hold the lock".into());
        };
        let second = tokio::time::timeout(
            Duration::from_secs(15),
            acquire(dir.path(), vec!["/work".to_owned()]),
        )
        .await?;
        match second {
            Err(InstanceError::Unreachable { .. } | InstanceError::Rejected { .. }) => Ok(()),
            Ok(Instance::Primary(_)) => Err("a second start never becomes a second primary".into()),
            other => Err(format!("an unanswered hand-off must be refused, got {other:?}").into()),
        }
    })
}

#[test]
fn a_start_after_the_first_quits_becomes_the_primary() -> TestResult {
    let dir = tempfile::tempdir()?;
    runtime()?.block_on(async {
        let first = acquire(dir.path(), Vec::new()).await?;
        if !matches!(first, Instance::Primary(_)) {
            return Err("the first start must hold the lock".into());
        }
        drop(first);
        if !matches!(acquire(dir.path(), Vec::new()).await?, Instance::Primary(_)) {
            return Err("the lock outlived the first start".into());
        }
        Ok(())
    })
}
