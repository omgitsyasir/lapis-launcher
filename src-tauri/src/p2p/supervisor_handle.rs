//! The handle the rest of the host holds on the supervisor task.

use std::sync::{Arc, Mutex as StdMutex};

use tokio::sync::{mpsc, oneshot, watch};

use super::checks::Target;
use super::supervisor::Actor;
use super::supervisor_start::Env;
use super::supervisor_types::*;

pub enum Command {
    Reconcile(Option<Target>),
    Retry,
    Restart,
    DeviceName(String),
    Shutdown(oneshot::Sender<()>),
}

#[derive(Clone)]
pub struct Supervisor {
    commands: mpsc::UnboundedSender<Command>,
    status: watch::Receiver<Status>,
    link: Arc<StdMutex<Option<Arc<dyn Link>>>>,
}

impl Supervisor {
    pub fn spawn(clock: Arc<dyn Clock>, spawner: Arc<dyn Spawner>, hooks: Arc<dyn Hooks>) -> Self {
        let (commands, receiver) = mpsc::unbounded_channel();
        let (status_tx, status) = watch::channel(Status::new(State::Unavailable, None));
        let link = Arc::new(StdMutex::new(None));
        let env = Env {
            clock,
            spawner,
            hooks,
        };
        let actor = Actor::new(env, receiver, status_tx, Arc::clone(&link));
        tokio::spawn(actor.run());
        Self {
            commands,
            status,
            link,
        }
    }

    /// Starts, stops or moves the daemon to match what is allowed to run now.
    pub fn reconcile(&self, target: Option<Target>) {
        let _ = self.commands.send(Command::Reconcile(target));
    }

    /// Starts again after a failure or an incompatible daemon.
    pub fn retry(&self) {
        let _ = self.commands.send(Command::Retry);
    }

    /// Stops the daemon and starts it again (a no-op while nothing should run).
    pub fn restart(&self) {
        let _ = self.commands.send(Command::Restart);
    }

    /// The name the daemon announces to friends, used at the next start.
    pub fn set_device_name(&self, name: String) {
        let _ = self.commands.send(Command::DeviceName(name));
    }

    pub fn status(&self) -> Status {
        self.status.borrow().clone()
    }

    pub fn subscribe(&self) -> watch::Receiver<Status> {
        self.status.clone()
    }

    /// The control link while the daemon runs.
    pub fn link(&self) -> Option<Arc<dyn Link>> {
        self.link.lock().ok().and_then(|slot| slot.clone())
    }

    /// Stops the daemon and the task, and returns when they are done.
    pub async fn shutdown(&self) {
        let (done, wait) = oneshot::channel();
        if self.commands.send(Command::Shutdown(done)).is_ok() {
            let _ = wait.await;
        }
    }
}
