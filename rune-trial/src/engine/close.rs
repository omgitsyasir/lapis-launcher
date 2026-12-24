//! The end of the engine, and what may only start after it.

use std::path::{Path, PathBuf};

use lapis_launcher_core::Backend;
use rune::QuitCleanup;
use tokio::sync::watch;

use super::Engine;

/// Starts a program and leaves it running. The engine must have closed first: an installer
/// replaces files that it holds.
pub fn leave_running(program: &Path) {
    if let Err(error) = std::process::Command::new(program).spawn() {
        eprintln!("{} did not start: {error}", program.display());
    }
}

type Slot = watch::Receiver<Option<Backend>>;

/// Closes the engine once it is open, and only then starts `after`.
async fn end(mut slot: Slot, after: Option<PathBuf>) {
    let backend = match slot.wait_for(Option::is_some).await {
        Ok(backend) => backend.clone(),
        Err(_) => None,
    };
    if let Some(backend) = backend {
        backend.shutdown().await;
        eprintln!("the engine closed");
    }
    if let Some(program) = after {
        leave_running(&program);
    }
}

impl Engine {
    /// Closes the engine, starts `after` if there is one, then lets the app quit.
    pub fn close(&self, done: QuitCleanup, after: Option<PathBuf>) {
        let slot = self.backend.subscribe();
        self.runtime.spawn(async move {
            end(slot, after).await;
            done.finish();
        });
    }
}

#[cfg(all(test, windows))]
mod tests {
    use std::time::Duration;

    use super::*;

    #[tokio::test]
    async fn the_program_waits_for_the_engine() {
        let dir = tempfile::tempdir().unwrap();
        let (program, sign) = (dir.path().join("setup.cmd"), dir.path().join("ran"));
        std::fs::write(&program, "@echo off\r\necho 1 > \"%~dp0ran\"\r\n").unwrap();
        let (open, slot) = watch::channel(None);
        let ending = tokio::spawn(end(slot, Some(program)));
        tokio::time::sleep(Duration::from_millis(400)).await;
        assert!(!sign.exists());
        open.send_replace(Some(Backend::mock()));
        ending.await.unwrap();
        for _ in 0..100 {
            if sign.exists() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("the program did not run");
    }
}
