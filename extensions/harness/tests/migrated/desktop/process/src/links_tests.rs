//! Links and starts handed to the running app: queued until the window reads
//! them, delivered once and in order.

use systemprompt_harness_views::app::deeplink::{LaunchRequest, parse_args};

use crate::TestResult;

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|item| (*item).to_owned()).collect()
}

#[test]
fn links_given_at_launch_reach_the_app_once_and_in_order() -> TestResult {
    let scheme = systemprompt_harness_brand::identity().scheme();
    let first = format!("{scheme}://settings?page=about");
    let second = format!("{scheme}://new?prompt=hello");
    let request = parse_args(scheme, strings(&[&first, "/work", &second]))?;
    assert_eq!(request.links, vec![first, second]);
    assert_eq!(request.directory, Some("/work".into()));
    Ok(())
}

#[test]
fn a_start_handed_over_before_the_window_reads_it_waits_and_arrives_once() -> TestResult {
    use std::time::Duration;

    use systemprompt_harness_shell::app::single_instance::{Instance, acquire, serve};
    use systemprompt_traits::BackgroundTasks;

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let dir = tempfile::tempdir()?;
    let scheme = systemprompt_harness_brand::identity().scheme();
    let project = dir.path().join("work");
    let argument = project.to_string_lossy().into_owned();
    runtime.block_on(async {
        let Instance::Primary(guard) = acquire(dir.path(), Vec::new()).await? else {
            return Err("the first start must hold the lock".into());
        };
        let tasks = BackgroundTasks::new();
        let (sender, mut window) = tokio::sync::mpsc::unbounded_channel();
        serve(guard, scheme, &tasks, sender);
        let early = LaunchRequest {
            directory: None,
            links: vec![format!("{scheme}://settings")],
        };
        let later = LaunchRequest {
            directory: Some(project),
            links: vec![format!("{scheme}://new")],
        };
        let starts = [
            vec![format!("{scheme}://settings")],
            vec![format!("{scheme}://new"), argument],
        ];
        for arguments in starts {
            if !matches!(acquire(dir.path(), arguments).await?, Instance::Forwarded) {
                return Err("a later start must hand off".into());
            }
        }
        if window.recv().await != Some(early) || window.recv().await != Some(later) {
            return Err("the starts did not arrive in order".into());
        }
        if window.try_recv().is_ok() {
            return Err("a taken start is delivered again".into());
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
