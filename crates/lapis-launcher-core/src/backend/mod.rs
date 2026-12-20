//! The [`Backend`] facade: one type the UI talks to, backed by the live engine or the mock.

mod dispatch;

use std::path::PathBuf;
use std::sync::Arc;

use lapis_engine::EngineEvent;

use crate::live::LiveBackend;
use crate::mock::MockBackend;
use crate::types::LiveBackendOptions;

/// Either the real engine or the in-memory mock. Cheap to clone.
#[derive(Clone)]
pub enum Backend {
    /// A local `lapis_engine::LapisEngine` (or its failed-open state).
    Live(Arc<LiveBackend>),
    /// The in-memory mock for tests and previews.
    Mock(Arc<MockBackend>),
}

impl Backend {
    /// Opens the live engine; an open failure is kept as state, not returned.
    pub async fn open_live(options: LiveBackendOptions) -> Self {
        Self::Live(Arc::new(LiveBackend::open(options).await))
    }

    /// A mock backend seeded with realistic fixtures.
    pub fn mock() -> Self {
        Self::Mock(Arc::new(MockBackend::new()))
    }

    /// A mock backend with no games or remotes.
    pub fn mock_empty() -> Self {
        Self::Mock(Arc::new(MockBackend::empty()))
    }

    /// Whether this is the mock backend.
    pub fn is_mock(&self) -> bool {
        matches!(self, Self::Mock(_))
    }

    /// A fresh receiver of throttled engine events.
    pub fn subscribe_events(&self) -> async_channel::Receiver<EngineEvent> {
        match self {
            Self::Live(backend) => backend.subscribe_events(),
            Self::Mock(backend) => backend.subscribe_events(),
        }
    }

    /// The folder the engine opened; `None` if it did not open.
    pub fn data_dir(&self) -> Option<PathBuf> {
        match self {
            Self::Live(backend) => backend.data_dir(),
            Self::Mock(backend) => backend.data_dir(),
        }
    }

    /// The engine's artwork folder; `None` if the engine did not open.
    pub fn media_root(&self) -> Option<PathBuf> {
        match self {
            Self::Live(backend) => backend.media_root(),
            Self::Mock(backend) => backend.media_root(),
        }
    }

    /// Stops background work; call once before the process exits.
    pub async fn shutdown(&self) {
        match self {
            Self::Live(backend) => backend.shutdown().await,
            Self::Mock(backend) => backend.shutdown().await,
        }
    }
}
