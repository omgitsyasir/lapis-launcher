//! `start_with_retry` over scripted attempts and the fake CLI of the parent module.

use super::*;

struct Nop;

impl Process for Nop {
    fn exited(&mut self) -> Fut<'_, Option<i32>> {
        Box::pin(std::future::pending())
    }
    fn kill(&mut self) -> Fut<'_, ()> {
        Box::pin(async {})
    }
    fn last_stderr(&self) -> Option<String> {
        None
    }
    fn pid(&self) -> Option<u32> {
        None
    }
}

fn started() -> Started {
    let info = StartedInfo {
        control_address: "pipe".to_owned(),
        device_id: "D".to_owned(),
        version: "v0.1.0".to_owned(),
    };
    Started {
        info,
        process: Box::new(Nop),
    }
}

fn exit(code: i32) -> Attempt {
    Attempt::Exited {
        code: Some(code),
        said: "boom".to_owned(),
    }
}

/// Runs `start_with_retry` over scripted attempts and returns the outcome and the attempt count.
async fn run(
    plan: &StartPlan,
    script: Vec<Result<Started, Attempt>>,
) -> (
    Result<Started, StartError>,
    usize,
    FakeCli,
    ConnectionRuntime,
) {
    let cli = FakeCli::with(&[("listen.addresses", four(11))]);
    let runtime = ConnectionRuntime::default();
    let queue = std::sync::Arc::new(Mutex::new(VecDeque::from(script)));
    let count = std::sync::Arc::new(Mutex::new(0usize));
    let result = start_with_retry(&cli, plan, &runtime, || {
        *count.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        let next = queue.lock().ok().and_then(|mut q| q.pop_front());
        Box::pin(async move { next.unwrap_or(Err(exit(1))) })
    })
    .await;
    let attempts = *count.lock().unwrap_or_else(|e| e.into_inner());
    (result, attempts, cli, runtime)
}

fn plan(ipv6: bool) -> StartPlan {
    StartPlan {
        ipv6_listeners: ipv6,
        port: Some(11),
        signature: StartSignature::from_settings(
            &ConnectionSettings::defaults(),
            listen_addresses(11, ipv6),
        ),
        warnings: Vec::new(),
        ipv6: Ipv6Runtime::Off,
    }
}

#[tokio::test]
async fn an_early_exit_with_v6_listeners_is_retried_once_without_them() {
    let (result, attempts, cli, runtime) =
        run(&plan(true), vec![Err(exit(1)), Ok(started())]).await;
    assert!(result.is_ok());
    assert_eq!(attempts, 2);
    assert_eq!(
        cli.value("listen.addresses"),
        json!(listen_addresses(11, false))
    );
    assert_eq!(
        runtime.ipv6(),
        Ipv6Runtime::Unavailable(Ipv6Unavailable::DaemonRefused)
    );
}

#[tokio::test]
async fn it_is_never_started_a_third_time() {
    let (result, attempts, ..) =
        run(&plan(true), vec![Err(exit(1)), Err(exit(1)), Ok(started())]).await;
    assert!(matches!(result, Err(StartError::Other(_))));
    assert_eq!(attempts, 2);
}

#[tokio::test]
async fn exit_7_and_a_plan_without_v6_are_not_retried() {
    let (result, attempts, ..) = run(&plan(true), vec![Err(exit(7)), Ok(started())]).await;
    assert!(matches!(result, Err(StartError::AlreadyRunning)));
    assert_eq!(attempts, 1);
    let (result, attempts, cli, _) = run(&plan(false), vec![Err(exit(1)), Ok(started())]).await;
    assert!(result.is_err());
    assert_eq!(attempts, 1);
    assert!(cli.sets().is_empty());
    let (result, ..) = run(&plan(true), vec![Err(exit(8)), Err(exit(8))]).await;
    assert!(
        matches!(result, Err(StartError::Failed(_))),
        "exit 8 retried once, then reported"
    );
}
