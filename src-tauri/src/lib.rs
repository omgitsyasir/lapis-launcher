mod artwork_paths;
mod commands;
mod details_dto;
mod details_map;
mod engine;
mod events;
pub mod extension_install;
mod library_edit;
mod provider_config;

use commands::{
    details, editing, extensions, installs, library, metadata, providers, saves, transfers,
};

pub fn run() {
    let built = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            engine::start(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_engine_status,
            library::list_games,
            library::get_game,
            details::game_details,
            library::launch_game,
            library::stop_game,
            transfers::list_transfers,
            transfers::enqueue_transfer,
            transfers::pause_transfer,
            transfers::resume_transfer,
            transfers::cancel_transfer,
            transfers::discard_transfer,
            saves::snapshot_saves,
            saves::restore_saves,
            saves::save_history,
            saves::list_saves,
            extensions::list_extensions,
            extensions::reload_extensions,
            extensions::set_extension_enabled,
            extensions::approve_extension,
            extensions::revoke_extension_approval,
            extensions::trust_publisher,
            extensions::untrust_publisher,
            installs::install_extension,
            installs::install_extension_file,
            installs::check_extension_updates,
            installs::update_extension,
            installs::publisher_fingerprint,
            editing::add_local_game,
            editing::set_game_actions,
            editing::set_game_save_paths,
            metadata::refresh_metadata,
            metadata::cancel_metadata_refresh,
            providers::steam_key_status,
            providers::set_steam_key,
        ])
        .build(tauri::generate_context!());
    match built {
        Ok(app) => app.run(|handle, event| {
            if let tauri::RunEvent::Exit = event {
                engine::stop(handle);
            }
        }),
        Err(error) => {
            eprintln!("lapis-launcher failed to start: {error}");
            std::process::exit(1);
        }
    }
}
