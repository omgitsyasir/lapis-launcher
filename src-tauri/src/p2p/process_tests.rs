use std::error::Error;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use super::*;

type Test = Result<(), Box<dyn Error>>;

fn sleeper() -> (PathBuf, Vec<String>) {
    let args = |parts: &[&str]| parts.iter().map(|p| (*p).to_owned()).collect();
    if cfg!(windows) {
        (
            PathBuf::from("cmd"),
            args(&["/C", "ping", "-n", "30", "127.0.0.1"]),
        )
    } else {
        (PathBuf::from("sleep"), args(&["30"]))
    }
}

fn alive(pid: u32) -> bool {
    if cfg!(windows) {
        std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).contains(&format!(" {pid} ")))
            .unwrap_or(false)
    } else {
        std::process::Command::new("kill")
            .args(["-0", &pid.to_string()])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
}

/// The processes a process has started, found through their parent pid.
fn children_of(parent: u32) -> Vec<u32> {
    let output = if cfg!(windows) {
        let script =
            format!("(Get-CimInstance Win32_Process -Filter 'ParentProcessId={parent}').ProcessId");
        std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .output()
    } else {
        std::process::Command::new("pgrep")
            .args(["-P", &parent.to_string()])
            .output()
    };
    output
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .split_whitespace()
                .filter_map(|n| n.parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

async fn wait_gone(pids: &[u32]) -> bool {
    let end = Instant::now() + Duration::from_secs(3);
    while Instant::now() < end {
        if pids.iter().all(|pid| !alive(*pid)) {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    false
}

#[tokio::test]
async fn dropping_the_guard_kills_the_process_tree() -> Test {
    let home = std::env::temp_dir().join(format!("lapis-p2p-proc-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&home)?;
    let (bin, args) = sleeper();
    let guard = spawn_daemon(&bin, &home, &args)?;
    let pid = guard.pid().ok_or("no pid")?;
    let mut tree = vec![pid];
    if cfg!(windows) {
        let end = Instant::now() + Duration::from_secs(5);
        while tree.len() == 1 && Instant::now() < end {
            tokio::time::sleep(Duration::from_millis(200)).await;
            tree.extend(children_of(pid));
        }
        assert!(tree.len() > 1, "the ping grandchild never appeared");
    }
    assert!(tree.iter().all(|p| alive(*p)));
    drop(guard);
    let gone = wait_gone(&tree).await;
    let _ = std::fs::remove_dir_all(&home);
    assert!(gone, "{tree:?} still alive after the guard was dropped");
    Ok(())
}

/// A child that starts grandchildren at once, with no delay of its own.
fn forker() -> (PathBuf, Vec<String>) {
    let args = |parts: &[&str]| parts.iter().map(|p| (*p).to_owned()).collect();
    if cfg!(windows) {
        (
            PathBuf::from("cmd"),
            args(&["/C", "start /b ping -n 60 127.0.0.1 & ping -n 60 127.0.0.1"]),
        )
    } else {
        (
            PathBuf::from("sh"),
            args(&["-c", "sleep 60 & sleep 60; true"]),
        )
    }
}

/// Every descendant of `pid` that exists once the child has forked, polled with a bound.
async fn descendants(pid: u32) -> Vec<u32> {
    let end = Instant::now() + Duration::from_secs(20);
    let mut tree = Vec::new();
    while Instant::now() < end {
        tree = children_of(pid);
        if tree.len() >= 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    tree
}

#[tokio::test]
async fn dropping_the_guard_kills_grandchildren_started_at_once() -> Test {
    let home = std::env::temp_dir().join(format!("lapis-p2p-proc-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&home)?;
    let (bin, args) = forker();
    // The child gets a head start before the guards are applied: a guard that is applied
    // after the child runs loses whatever the child started in the meantime.
    let head_start = || std::thread::sleep(Duration::from_millis(1500));
    let guard = spawn_daemon_after(&bin, &home, &args, head_start)?;
    let pid = guard.pid().ok_or("no pid")?;
    let mut tree = vec![pid];
    tree.extend(descendants(pid).await);
    assert!(tree.len() > 2, "the grandchildren never appeared: {tree:?}");
    drop(guard);
    let gone = wait_gone(&tree).await;
    let _ = std::fs::remove_dir_all(&home);
    assert!(gone, "{tree:?} still alive after the guard was dropped");
    Ok(())
}

#[tokio::test]
async fn run_cli_kills_a_command_that_takes_too_long() -> Test {
    let home = std::env::temp_dir();
    let (bin, args) = sleeper();
    let started = Instant::now();
    let result = run_cli(&bin, &home, &args, Duration::from_millis(300)).await;
    assert!(result.is_err_and(|e| e.kind() == std::io::ErrorKind::TimedOut));
    assert!(started.elapsed() < Duration::from_secs(5));
    Ok(())
}

#[tokio::test]
async fn a_process_that_ends_first_reports_its_exit_code() -> Test {
    let home = std::env::temp_dir();
    let (bin, args) = if cfg!(windows) {
        (
            PathBuf::from("cmd"),
            vec!["/C".to_owned(), "exit 7".to_owned()],
        )
    } else {
        (
            PathBuf::from("sh"),
            vec!["-c".to_owned(), "exit 7".to_owned()],
        )
    };
    let mut guard = spawn_daemon(&bin, &home, &args)?;
    let result = tokio::time::timeout(Duration::from_secs(5), guard.wait_started()).await?;
    assert_eq!(result, Err(Exited::Code(Some(7))));
    Ok(())
}
