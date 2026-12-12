mod commands;

pub fn run() {
    let result = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::get_engine_status,
            commands::list_games,
            commands::list_transfers,
            commands::list_saves,
            commands::list_logs,
            commands::get_playtime_stats,
        ])
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("lapis-launcher failed to start: {error}");
        std::process::exit(1);
    }
}
