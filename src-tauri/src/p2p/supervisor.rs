//! Keeps the daemon running exactly while it is allowed to: checks, start, health, restart
//! with 1/5/30 s delays, stop. One task owns all state; everything else talks to it.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex as StdMutex};

use serde_json::json;
use tokio::sync::{mpsc, watch};

use super::checks::Target;
pub use super::supervisor_handle::{Command, Supervisor};
use super::supervisor_start::{attempt, Env, Mode};
use super::supervisor_types::*;

pub(super) struct Actor {
    env: Env,
    commands: mpsc::UnboundedReceiver<Command>,
    queued: VecDeque<Command>,
    status: watch::Sender<Status>,
    link: Arc<StdMutex<Option<Arc<dyn Link>>>>,
    target: Option<Target>,
    failures: u32,
    mode: Mode,
}

impl Actor {
    pub(super) fn new(
        env: Env,
        commands: mpsc::UnboundedReceiver<Command>,
        status: watch::Sender<Status>,
        link: Arc<StdMutex<Option<Arc<dyn Link>>>>,
    ) -> Self {
        Self {
            env,
            commands,
            queued: VecDeque::new(),
            status,
            link,
            target: None,
            failures: 0,
            mode: Mode::Idle,
        }
    }

    pub(super) async fn run(mut self) {
        loop {
            if let Some(command) = self.queued.pop_front() {
                if self.command(command).await {
                    return;
                }
                continue;
            }
            match &mut self.mode {
                Mode::Idle | Mode::Stuck => match self.commands.recv().await {
                    Some(command) => self.queued.push_back(command),
                    None => return,
                },
                Mode::Backoff(delay) => {
                    let wait = self.env.clock.sleep(*delay);
                    tokio::select! {
                        command = self.commands.recv() => match command {
                            Some(command) => self.queued.push_back(command),
                            None => return,
                        },
                        () = wait => self.begin().await,
                    }
                }
                Mode::Running(_) => self.running_step().await,
            }
        }
    }

    fn set(&self, state: State, detail: Option<String>) {
        self.status.send_replace(Status::new(state, detail));
    }

    fn set_link(&self, link: Option<Arc<dyn Link>>) {
        if let Ok(mut slot) = self.link.lock() {
            *slot = link;
        }
    }

    /// Returns true when the task should end.
    async fn command(&mut self, command: Command) -> bool {
        match command {
            Command::Reconcile(target) => {
                if target == self.target {
                    return false;
                }
                self.stop_running().await;
                self.failures = 0;
                self.target = target;
                match self.target {
                    Some(_) => self.begin().await,
                    None => {
                        self.mode = Mode::Idle;
                        self.set(State::Unavailable, None);
                    }
                }
            }
            Command::Retry => {
                if self.target.is_some() && !matches!(self.mode, Mode::Running(_)) {
                    self.failures = 0;
                    self.begin().await;
                }
            }
            Command::Restart => {
                if self.target.is_some() {
                    self.stop_running().await;
                    self.failures = 0;
                    self.begin().await;
                }
            }
            Command::DeviceName(name) => {
                self.status.send_modify(|s| s.device_name = Some(name));
            }
            Command::Shutdown(done) => {
                self.stop_running().await;
                self.target = None;
                self.mode = Mode::Idle;
                self.set(State::Unavailable, None);
                let _ = done.send(());
                return true;
            }
        }
        false
    }

    /// One start attempt. A command that changes what should run ends it early.
    async fn begin(&mut self) {
        let Some(target) = self.target.clone() else {
            return;
        };
        self.mode = Mode::Idle;
        self.set(State::Starting, None);
        let env = self.env.clone();
        let mut attempt = Box::pin(attempt(env, target));
        let result = loop {
            tokio::select! {
                biased;
                command = self.commands.recv() => match command {
                    Some(Command::Reconcile(t)) if t == self.target => {}
                    Some(Command::Retry | Command::DeviceName(_)) => {}
                    Some(other) => {
                        self.queued.push_back(other);
                        drop(attempt);
                        self.cleanup().await;
                        return;
                    }
                    None => return,
                },
                result = &mut attempt => break result,
            }
        };
        match result {
            Ok(run) => {
                self.status.send_replace(run.status.clone());
                self.set_link(Some(Arc::clone(&run.running.link)));
                self.mode = Mode::Running(Box::new(run.running));
            }
            Err(error) => {
                self.cleanup().await;
                self.start_failed(error);
            }
        }
    }

    fn start_failed(&mut self, error: StartError) {
        match error {
            StartError::Incompatible(m) => self.stuck(State::Incompatible, m),
            StartError::Failed(m) => self.stuck(State::Failed, m),
            StartError::AlreadyRunning => {
                let m = "another lapis-p2p daemon already holds this profile".to_owned();
                self.stuck(State::Failed, m);
            }
            StartError::Other(m) => self.count_failure(m, None),
        }
    }

    fn stuck(&mut self, state: State, detail: String) {
        self.mode = Mode::Stuck;
        self.set(state, Some(detail));
    }

    /// A restart delay for each of the first three consecutive failures, then failed.
    fn count_failure(&mut self, reason: String, stderr: Option<String>) {
        self.failures += 1;
        match RESTART_DELAYS.get(self.failures as usize - 1) {
            Some(delay) => {
                self.mode = Mode::Backoff(*delay);
                self.set(State::Starting, Some(format!("restarting: {reason}")));
            }
            None => self.stuck(State::Failed, stderr.unwrap_or(reason)),
        }
    }

    fn cleanup(&self) -> impl std::future::Future<Output = ()> + Send + 'static {
        let hooks = Arc::clone(&self.env.hooks);
        let slot = Arc::clone(&self.link);
        async move {
            hooks.delete_daemon_file().await;
            hooks.set_available(false).await;
            hooks.gone();
            if let Ok(mut slot) = slot.lock() {
                *slot = None;
            }
        }
    }

    /// Waits for the next thing that matters to a running daemon.
    async fn running_step(&mut self) {
        let clock = Arc::clone(&self.env.clock);
        let Mode::Running(run) = &mut self.mode else {
            return;
        };
        let wait = run.next_health.saturating_sub(clock.now());
        let sleep = clock.sleep(wait);
        enum Event {
            Command(Option<Command>),
            Exited(Option<i32>),
            Health,
        }
        let event = tokio::select! {
            command = self.commands.recv() => Event::Command(command),
            code = run.process.exited() => Event::Exited(code),
            () = sleep => Event::Health,
        };
        match event {
            Event::Command(Some(command)) => self.queued.push_back(command),
            Event::Command(None) => self.mode = Mode::Idle,
            Event::Exited(code) => self.crashed(format!("the daemon exited ({code:?})")).await,
            Event::Health => self.health().await,
        }
    }

    async fn health(&mut self) {
        let now = self.env.clock.now();
        let Mode::Running(run) = &mut self.mode else {
            return;
        };
        run.next_health = now + HEALTH_EVERY;
        match run.link.call("v1.status", json!({}), HEALTH_TIMEOUT).await {
            Ok(_) => run.health_failures = 0,
            Err(error) => {
                run.health_failures += 1;
                if run.health_failures >= 2 {
                    self.crashed(format!("health checks failed: {}", error.message))
                        .await;
                }
            }
        }
    }

    /// The daemon is gone or unwell: tear down and restart after the next delay.
    async fn crashed(&mut self, reason: String) {
        let Mode::Running(mut run) = std::mem::replace(&mut self.mode, Mode::Idle) else {
            return;
        };
        if self.env.clock.now().saturating_sub(run.since) >= STABLE_AFTER {
            self.failures = 0;
        }
        run.process.kill().await;
        let stderr = run.process.last_stderr();
        drop(run);
        self.cleanup().await;
        self.count_failure(reason, stderr);
    }

    /// The orderly stop: pause p2p jobs, forget the daemon file, shut down, kill after 5 s.
    async fn stop_running(&mut self) {
        let Mode::Running(mut run) = std::mem::replace(&mut self.mode, Mode::Idle) else {
            self.mode = Mode::Idle;
            return;
        };
        let hooks = Arc::clone(&self.env.hooks);
        hooks.pause_jobs().await;
        hooks.delete_daemon_file().await;
        hooks.set_available(false).await;
        let _ = run
            .link
            .call("v1.daemon.shutdown", json!({}), HEALTH_TIMEOUT)
            .await;
        let limit = self.env.clock.sleep(STOP_WAIT);
        let ended = tokio::select! {
            _ = run.process.exited() => true,
            () = limit => false,
        };
        if !ended {
            run.process.kill().await;
        }
        drop(run);
        hooks.gone();
        self.set_link(None);
        self.set(State::Unavailable, None);
    }
}

#[cfg(test)]
#[path = "supervisor_tests.rs"]
mod tests;
