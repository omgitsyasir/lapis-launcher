mod artwork_paths;
mod bundled_dir;
mod commands;
mod data_dir;
mod details_dto;
mod details_map;
mod details_media;
pub mod emulator_binding;
pub mod emulator_build;
pub mod emulator_targets;
mod engine;
mod events;
pub mod extension_install;
pub mod host_params;
pub mod identity;
pub mod identity_store;
mod launcher_visible;
mod legacy_provider_key;
pub mod library_edit;
pub mod metadata_provider;
pub mod open_path;
mod open_url;
mod overlay_rules;
pub mod p2p;
pub mod play_info;
mod refused_window;
mod remote_schema;
mod secret_scope;
pub mod steam_language;
pub mod uninstall_options;
pub mod update_config;
mod user_store_identity;

use commands::{
    achievement_sources, compat, config_paths, details, discord_status, editing, emulator,
    emulator_saves, extension_config, extensions, friends, game_extension_settings, game_record,
    host_settings, installs, library, metadata, p2p as p2p_commands, p2p_connection, p2p_devices,
    p2p_offers, play, presence_text, processor, run_attributes, saves, scripts, search, storage,
    sync, sync_remotes, transfers, uninstall, updates, user_details, user_documents, user_identity,
    versions,
};

pub fn run() {
    let mut context = tauri::generate_context!();
    let refused = refused_window::RefusedWindows::take(context.config_mut());
    let built = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(move |app| {
            refused.open(app.handle())?;
            p2p::manage(app.handle());
            engine::start(app.handle());
            host_params::send_after_open(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_engine_status,
            commands::engine_features,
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
            extensions::extension_registry,
            extensions::reload_extensions,
            extensions::set_extension_enabled,
            installs::install_extension,
            installs::install_extension_file,
            installs::install_extension_folder,
            installs::uninstall_extension,
            installs::check_extension_updates,
            installs::update_extension,
            editing::add_local_game,
            editing::set_game_actions,
            editing::set_game_save_paths,
            achievement_sources::set_achievement_sources,
            achievement_sources::achievement_formats,
            achievement_sources::test_achievement_source,
            config_paths::set_config_paths,
            config_paths::test_config_path,
            metadata::refresh_metadata,
            metadata::cancel_metadata_refresh,
            extension_config::extension_config,
            extension_config::set_extension_config,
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
            p2p_commands::p2p_status,
            p2p_commands::p2p_retry,
            p2p_commands::p2p_set_enabled,
            p2p_commands::p2p_set_device_name,
            p2p_commands::p2p_forget_device,
            p2p_commands::p2p_pair_start,
            p2p_commands::p2p_pair_accept,
            p2p_commands::p2p_pair_cancel,
            p2p_commands::p2p_friends,
            p2p_commands::p2p_rename_friend,
            p2p_commands::p2p_remove_friend,
            p2p_connection::p2p_connection_settings,
            p2p_connection::p2p_connection_set_settings,
            p2p_connection::p2p_connection_status,
            p2p_connection::p2p_connection_restart,
            p2p_devices::p2p_device_pair_start,
            p2p_devices::p2p_device_pair_accept,
            p2p_devices::p2p_device_pair_cancel,
            p2p_devices::p2p_device_finish_linking,
            p2p_devices::p2p_devices,
            p2p_devices::p2p_device_unlink,
            p2p_devices::p2p_device_remove,
            p2p_devices::p2p_device_members,
            p2p_devices::p2p_device_sync_repair,
            p2p_offers::p2p_offer_game,
            p2p_offers::p2p_offer_extension,
            p2p_offers::p2p_withdraw,
            p2p_offers::p2p_outgoing,
            p2p_offers::p2p_incoming,
            p2p_offers::p2p_accept,
            p2p_offers::p2p_decline,
            p2p_offers::p2p_install_game,
            p2p_offers::p2p_install_extension,
            updates::app_info,
            updates::check_update,
            updates::install_update,
            search::search_games,
            search::discover_tags,
            search::list_by_tag,
            game_record::add_catalog_game,
            game_record::relink_game,
            game_record::set_install_dir,
            game_record::recalculate_install_size,
            user_details::set_user_details,
            user_details::set_title,
            user_details::open_media_folder,
            compat::probe_game_folder,
            compat::suggest_save_paths,
            compat::suggest_rules,
            compat::game_probe,
            commands::playtime::playtime_days,
            processor::processor_settings,
            processor::set_processor_settings,
            processor::set_game_processor,
            processor::rerun_processor,
            processor::clear_processor_cache,
            processor::processor_status,
            versions::set_installed_version,
            versions::check_latest_version,
            versions::snapshot_before_update,
            versions::set_dlc_active,
            scripts::scripts_settings,
            scripts::set_scripts_settings,
            scripts::set_game_scripts,
            scripts::test_script,
            emulator_saves::emulator_save_dir,
            emulator_saves::emulator_saves_mode,
            emulator_saves::set_emulator_saves_mode,
            emulator_saves::open_emulator_save_dir,
            sync::sync_status,
            sync::sync_now,
            sync::list_conflicts,
            sync::resolve_conflict,
            sync::devices,
            sync::set_device_name,
            sync::forget_device,
            sync::save_nodes,
            sync::fetch_save,
            sync::split_alias,
            sync::pending_actions,
            sync::accept_actions,
            sync::reject_actions,
            sync_remotes::remotes,
            sync_remotes::add_remote,
            sync_remotes::update_remote,
            sync_remotes::rename_remote,
            sync_remotes::set_remote_datasets,
            sync_remotes::remove_remote,
            sync_remotes::extension_processes,
            sync_remotes::remote_call,
            sync_remotes::oauth_providers,
            sync_remotes::remote_schema,
            sync_remotes::open_external_url,
            storage::storage_usage,
            storage::clear_media_cache,
            storage::prune_snapshots,
            storage::remove_finished_transfers,
            host_settings::host_settings,
            host_settings::set_host_settings,
            game_extension_settings::game_extension_settings,
            game_extension_settings::set_game_extension_settings,
            game_extension_settings::effective_game_extension_settings,
            run_attributes::run_attributes,
            run_attributes::set_run_attributes,
            discord_status::discord_status,
            presence_text::presence_text,
            user_identity::user_identity,
            user_identity::create_identity,
            user_identity::set_store_identity,
            user_documents::my_documents,
            user_documents::set_profile,
            user_documents::set_avatar,
            user_documents::clear_avatar,
            user_documents::avatar,
            user_documents::identity_settings,
            user_documents::set_identity_settings,
            user_documents::friend_documents,
            friends::friends,
            friends::create_invite,
            friends::invites,
            friends::cancel_invite,
            friends::accept_invite,
            friends::accept_friend,
            friends::remove_friend,
            friends::block_friend,
            friends::unblock_friend,
            friends::set_friend_nickname,
            friends::friend_settings,
            friends::set_friend_settings,
        ])
        .build(context);
    match built {
        Ok(app) => app.run(|handle, event| {
            if let tauri::RunEvent::Exit = event {
                p2p::shutdown_blocking(handle);
                engine::stop(handle);
            }
        }),
        Err(error) => {
            eprintln!("lapis-launcher failed to start: {error}");
            std::process::exit(1);
        }
    }
}
