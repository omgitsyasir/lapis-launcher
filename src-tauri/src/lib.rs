mod artwork_paths;
mod commands;
mod details_dto;
mod details_map;
pub mod emulator_binding;
pub mod emulator_files;
pub mod emulator_scan;
mod engine;
mod events;
pub mod extension_install;
pub mod identity;
pub mod library_edit;
mod pack_manifest;
pub mod play_info;
mod provider_config;
pub mod uninstall_options;

use commands::{
    details, editing, emulator, extensions, installs, library, metadata, play, providers, saves,
    transfers, uninstall,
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
            commands::identity::get_identity,
            commands::identity::set_identity,
            commands::identity::regenerate_steam_id,
            emulator::emulator_status,
            emulator::bind_emulator,
            emulator::clear_emulator,
            play::play_info,
            play::suspend_game,
            play::resume_game,
            uninstall::uninstall_plan,
            uninstall::uninstall_game,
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
