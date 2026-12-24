//! Adding games on a real engine, in a library of its own: a temporary folder, secrets in
//! memory and no extensions, so nothing of the player's is opened and nothing is fetched.

use std::sync::Arc;

use lapis_extensions::MemorySecretStore;
use lapis_launcher_core::library_edit::AddGameInput;
use lapis_launcher_core::{Backend, LiveBackendOptions};

use super::{add, saves};

#[test]
fn the_real_engine_adds_a_folder() {
    let data = tempfile::tempdir().unwrap();
    let none = tempfile::tempdir().unwrap();
    let options = LiveBackendOptions {
        data_dir_override: Some(data.path().to_path_buf()),
        bundled_extensions_dir: Some(none.path().to_path_buf()),
        secret_store: Some(Arc::new(MemorySecretStore::default())),
        ..LiveBackendOptions::default()
    };
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("game.exe"), "MZ").unwrap();
    let run = tokio::runtime::Runtime::new().unwrap();
    run.block_on(async {
        let backend = Backend::open_live(options).await;
        assert_eq!(backend.data_dir().as_deref(), Some(data.path()));
        let input = AddGameInput {
            title: "Mine".into(),
            install_dir: dir.path().display().to_string(),
            canonical_id: None,
            executable: Some("game.exe".into()),
        };
        let game = add::put(backend.clone(), input, None).await.unwrap();
        let report = saves::settle(backend.clone(), game.id, true).await.unwrap();
        assert_eq!(report.title, "Mine");
        let offer = crate::engine::source::offer(backend.clone(), game.id).await;
        assert!(offer.unwrap().servers.is_empty());
        // A catalogue game already in the library is given a folder instead of a double.
        let known = backend.add_catalog_game("steam:504230".into(), "Celeste".into());
        let known = known.await.unwrap();
        let other = tempfile::tempdir().unwrap();
        std::fs::write(other.path().join("c.exe"), "MZ").unwrap();
        let input = AddGameInput {
            title: "Celeste".into(),
            install_dir: other.path().display().to_string(),
            canonical_id: Some("steam:504230".into()),
            executable: Some("c.exe".into()),
        };
        let now = add::put(backend.clone(), input, Some(known.clone())).await;
        let now = now.unwrap();
        assert_eq!(now.id, known.id);
        assert!(now.install_dir.is_some() && !now.actions.is_empty());
        assert_eq!(backend.list_games().await.unwrap().len(), 2);
        backend.shutdown().await;
    });
}
