mod artwork_paths;
mod commands;
mod details_dto;
mod details_map;
mod engine;
mod events;

use commands::{details, extensions, library, saves, transfers};

pub fn run() {
    let built = tauri::Builder::default()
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
