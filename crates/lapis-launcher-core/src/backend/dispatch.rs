//! Dispatch of every backend operation to the live engine or the mock.

use std::collections::BTreeMap;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use lapis_domain::{
    AchievementSource, ConfigPathRule, Dataset, EmulatorSaves, GameScripts, LaunchAction,
    PlaytimeDay, ProcessorSettings, ProcessorTool, SaveLineageEntry, SavePathRule, ScriptHook,
    ScriptsSettings,
};
use lapis_engine::{
    AchievementFormatDto, AchievementSourceTest, ConfigPathTest, ConflictChoice, DeviceDto,
    EmulatorSaveDir, EngineError, EnqueueResult, ExtensionConfigDto, ExtensionProcessDto,
    ExtensionUpdate, ExtensionsOverview, GameEntity, GameProbe, GameProcessorConfig, Hook,
    InstalledExtension, InstalledVersionInput, LaunchRequestDto, LaunchResult, PendingActionDto,
    PreUpdateSnapshot, PresenceTextDto, ProbeTarget, ProcessorRecord, ProcessorStatus,
    RefreshResult, RegistryDto, RemoteDto, ResolveResult, RestoreResult, RuleSuggestions,
    SaveNodeDto, SaveSuggestions, ScriptReport, SearchResult, SnapshotResult, StorageUsage,
    SyncConflictDto, SyncPassReport, SyncStatusDto, TagCatalog, TransferJob, TransferRequestDto,
    UninstallPlan, UninstallReport, UserDetailsInput, VersionCheck,
};
use serde_json::{Map, Value};
use uuid::Uuid;

use super::Backend;
use crate::details_dto::GameDetails;
use crate::discord::DiscordStatus;
use crate::emulator_status::EmulatorStatus;
use crate::extension_install::InstallSourceDto;
use crate::host_params::OauthProviders;
use crate::identity::Identity;
use crate::library_edit::AddGameInput;
use crate::play_info::PlayInfo;
use crate::remote_schema::RemoteSchemaDto;
use crate::types::{EngineFeatures, EngineStatus};
use crate::uninstall_options::UninstallChoice;
use crate::updates::{AppInfo, UpdateInfo};

macro_rules! dispatch {
    ($( fn $name:ident(&self $(, $arg:ident : $ty:ty)*) -> $ret:ty; )*) => {
        impl Backend {
            $(
                #[doc = concat!("Runs `", stringify!($name), "` on the active backend.")]
                pub async fn $name(&self $(, $arg: $ty)*) -> $ret {
                    match self {
                        Backend::Live(backend) => backend.$name($($arg),*).await,
                        Backend::Mock(backend) => backend.$name($($arg),*).await,
                    }
                }
            )*
        }
    };
}

dispatch! {
    fn suggest_save_paths(&self, game_id: Uuid) -> Result<SaveSuggestions, EngineError>;
    fn suggest_rules(&self, game_id: Uuid) -> Result<RuleSuggestions, EngineError>;
    fn set_game_actions(&self, game_id: Uuid, actions: Vec<LaunchAction>) -> Result<GameEntity, EngineError>;
    fn set_game_save_paths(&self, game_id: Uuid, rules: Vec<SavePathRule>) -> Result<GameEntity, EngineError>;
    fn set_achievement_sources(&self, game_id: Uuid, rules: Vec<AchievementSource>) -> Result<GameEntity, EngineError>;
    fn achievement_formats(&self) -> Result<Vec<AchievementFormatDto>, EngineError>;
    fn test_achievement_source(&self, game_id: Uuid, rule: AchievementSource) -> Result<AchievementSourceTest, EngineError>;
    fn set_config_paths(&self, game_id: Uuid, rules: Vec<ConfigPathRule>) -> Result<GameEntity, EngineError>;
    fn test_config_path(&self, game_id: Uuid, rule: ConfigPathRule) -> Result<ConfigPathTest, EngineError>;
    fn set_user_details(&self, game_id: Uuid, input: UserDetailsInput) -> Result<GameEntity, EngineError>;
    fn set_title(&self, game_id: Uuid, title: String) -> Result<GameEntity, EngineError>;
    fn relink_game(&self, game_id: Uuid, canonical_id: String) -> Result<GameEntity, EngineError>;
    fn set_install_dir(&self, game_id: Uuid, path: Option<PathBuf>) -> Result<GameEntity, EngineError>;
    fn refresh_metadata(&self, game_id: Uuid, _replace: bool) -> Result<RefreshResult, EngineError>;
    fn uninstall_plan(&self, game_id: Uuid, choice: UninstallChoice) -> Result<UninstallPlan, EngineError>;
    fn uninstall_game(&self, game_id: Uuid, choice: UninstallChoice) -> Result<UninstallReport, EngineError>;
    fn set_dlc_active(&self, game_id: Uuid, dlc_id: String, active: Option<bool>) -> Result<GameEntity, EngineError>;
    fn set_installed_version(&self, game_id: Uuid, version: Option<InstalledVersionInput>) -> Result<GameEntity, EngineError>;
    fn check_latest_version(&self, game_id: Uuid) -> Result<VersionCheck, EngineError>;
    fn snapshot_before_update(&self, game_id: Uuid, reason: String) -> Result<PreUpdateSnapshot, EngineError>;
    fn set_game_scripts(&self, game_id: Uuid, scripts: GameScripts) -> Result<GameEntity, EngineError>;
    fn set_game_processor(&self, game_id: Uuid, config: GameProcessorConfig) -> Result<GameEntity, EngineError>;
    fn rerun_processor(&self, game_id: Uuid) -> Result<ProcessorRecord, EngineError>;
    fn clear_processor_cache(&self, game_id: Uuid) -> Result<GameEntity, EngineError>;
    fn processor_status(&self, game_id: Uuid) -> Result<Option<ProcessorStatus>, EngineError>;
    fn list_games(&self) -> Result<Vec<GameEntity>, EngineError>;
    fn get_game(&self, id: Uuid) -> Result<Option<GameEntity>, EngineError>;
    fn game_details(&self, canonical_id: String) -> Result<Option<GameDetails>, EngineError>;
    fn launch_game(&self, request: LaunchRequestDto) -> Result<LaunchResult, EngineError>;
    fn stop_game(&self, game_id: Uuid) -> Result<(), EngineError>;
    fn suspend_game(&self, game_id: Uuid) -> Result<(), EngineError>;
    fn resume_game(&self, game_id: Uuid) -> Result<(), EngineError>;
    fn play_info(&self, game_id: Uuid) -> Result<PlayInfo, EngineError>;
    fn playtime_days(&self, from: DateTime<Utc>, to: DateTime<Utc>, utc_offset_minutes: i32, device_id: Option<String>) -> Result<Vec<PlaytimeDay>, EngineError>;
    fn run_attributes(&self, game_id: Uuid) -> Result<BTreeMap<String, String>, EngineError>;
    fn set_run_attributes(&self, game_id: Uuid, changes: BTreeMap<String, Option<String>>) -> Result<BTreeMap<String, String>, EngineError>;
    fn presence_text(&self, game_id: Uuid, language: String) -> Result<Option<PresenceTextDto>, EngineError>;
    fn search_games(&self, query: String, limit: u32, provider: Option<String>) -> Result<SearchResult, EngineError>;
    fn discover_tags(&self, provider: Option<String>) -> Result<TagCatalog, EngineError>;
    fn list_by_tag(&self, tag_id: String, limit: u32, provider: Option<String>) -> Result<SearchResult, EngineError>;
    fn add_catalog_game(&self, canonical_id: String, title: String) -> Result<GameEntity, EngineError>;
    fn add_local_game(&self, input: AddGameInput) -> Result<GameEntity, EngineError>;
    fn probe_game_folder(&self, target: ProbeTarget) -> Result<GameProbe, EngineError>;
    fn game_probe(&self, game_id: Uuid) -> Result<Option<GameProbe>, EngineError>;
    fn get_engine_status(&self) -> Result<EngineStatus, EngineError>;
    fn engine_features(&self) -> EngineFeatures;
    fn open_media_folder(&self, game_id: Uuid) -> Result<(), EngineError>;
    fn open_dir(&self, _path: PathBuf) -> Result<(), EngineError>;
    fn oauth_providers(&self) -> OauthProviders;
    fn open_external_url(&self, url: String) -> Result<(), EngineError>;
    fn get_identity(&self) -> Result<Identity, EngineError>;
    fn set_identity(&self, identity: Identity) -> Result<Identity, EngineError>;
    fn regenerate_steam_id(&self) -> Result<Identity, EngineError>;
    fn discord_status(&self) -> Result<DiscordStatus, EngineError>;
    fn set_launcher_visible(&self, visible: bool) -> Result<(), EngineError>;
    fn get_discord_app_id(&self) -> Result<Option<String>, EngineError>;
    fn set_discord_app_id(&self, app_id: Option<String>) -> Result<Option<String>, EngineError>;
    fn host_settings(&self) -> Result<Map<String, Value>, EngineError>;
    fn set_host_settings(&self, changes: BTreeMap<String, Option<Value>>) -> Result<Map<String, Value>, EngineError>;
    fn storage_usage(&self, refresh: bool) -> Result<StorageUsage, EngineError>;
    fn clear_media_cache(&self) -> Result<u64, EngineError>;
    fn prune_snapshots(&self) -> Result<u64, EngineError>;
    fn remove_finished_transfers(&self) -> Result<u32, EngineError>;
    fn app_info(&self) -> Result<AppInfo, EngineError>;
    fn check_update(&self) -> Result<Option<UpdateInfo>, EngineError>;
    fn scripts_settings(&self) -> Result<ScriptsSettings, EngineError>;
    fn set_scripts_settings(&self, settings: ScriptsSettings) -> Result<(), EngineError>;
    fn processor_settings(&self) -> Result<ProcessorSettings, EngineError>;
    fn set_processor_settings(&self, settings: ProcessorSettings) -> Result<(), EngineError>;
    fn download_steamless_tool(&self) -> Result<ProcessorTool, EngineError>;
    fn test_script(&self, game_id: Option<Uuid>, hook: Hook, _script: ScriptHook) -> Result<ScriptReport, EngineError>;
    fn recalculate_install_size(&self, game_id: Uuid) -> Result<u64, EngineError>;
    fn cancel_metadata_refresh(&self, game_id: Uuid) -> Result<bool, EngineError>;
    fn game_extension_settings(&self, game_id: Uuid, extension_id: String) -> Result<Map<String, Value>, EngineError>;
    fn set_game_extension_settings(&self, game_id: Uuid, extension_id: String, values: Map<String, Value>) -> Result<Map<String, Value>, EngineError>;
    fn effective_game_extension_settings(&self, game_id: Uuid, extension_id: String) -> Result<Map<String, Value>, EngineError>;
    fn list_transfers(&self, limit: u32) -> Result<Vec<TransferJob>, EngineError>;
    fn enqueue_transfer(&self, request: TransferRequestDto) -> Result<EnqueueResult, EngineError>;
    fn pause_transfer(&self, id: Uuid) -> Result<TransferJob, EngineError>;
    fn resume_transfer(&self, id: Uuid) -> Result<TransferJob, EngineError>;
    fn cancel_transfer(&self, id: Uuid) -> Result<TransferJob, EngineError>;
    fn discard_transfer(&self, id: Uuid) -> Result<(), EngineError>;
    fn list_saves(&self, limit_per_game: u32) -> Result<Vec<SaveLineageEntry>, EngineError>;
    fn save_history(&self, game_id: Uuid, limit: u32) -> Result<Vec<SaveLineageEntry>, EngineError>;
    fn snapshot_saves(&self, request: LaunchRequestDto) -> Result<SnapshotResult, EngineError>;
    fn restore_saves(&self, request: LaunchRequestDto, save_id: String) -> Result<RestoreResult, EngineError>;
    fn save_nodes(&self, game_id: Uuid) -> Result<Vec<SaveNodeDto>, EngineError>;
    fn fetch_save(&self, game_id: Uuid, save_id: String) -> Result<(), EngineError>;
    fn emulator_status(&self, game_id: Uuid) -> Result<EmulatorStatus, EngineError>;
    fn bind_emulator(&self, game_id: Uuid, extension_id: String, app_id: String, confirmed: bool, relink: Option<bool>) -> Result<EmulatorStatus, EngineError>;
    fn clear_emulator(&self, game_id: Uuid) -> Result<EmulatorStatus, EngineError>;
    fn emulator_save_dir(&self, game_id: Uuid) -> Result<EmulatorSaveDir, EngineError>;
    fn emulator_saves_mode(&self) -> Result<EmulatorSaves, EngineError>;
    fn set_emulator_saves_mode(&self, mode: EmulatorSaves) -> Result<(), EngineError>;
    fn open_emulator_save_dir(&self, game_id: Uuid) -> Result<(), EngineError>;
    fn devices(&self) -> Result<Vec<DeviceDto>, EngineError>;
    fn set_device_name(&self, name: String) -> Result<(), EngineError>;
    fn forget_device(&self, device_id: String) -> Result<(), EngineError>;
    fn split_alias(&self, alias_id: Uuid) -> Result<GameEntity, EngineError>;
    fn sync_status(&self) -> Result<SyncStatusDto, EngineError>;
    fn sync_now(&self, remote_id: Option<String>) -> Result<SyncPassReport, EngineError>;
    fn list_conflicts(&self, game_id: Option<Uuid>) -> Result<Vec<SyncConflictDto>, EngineError>;
    fn resolve_conflict(&self, conflict_id: String, _choice: ConflictChoice) -> Result<ResolveResult, EngineError>;
    fn pending_actions(&self, game_id: Uuid) -> Result<Vec<PendingActionDto>, EngineError>;
    fn accept_actions(&self, game_id: Uuid, ids: Vec<String>) -> Result<(), EngineError>;
    fn reject_actions(&self, game_id: Uuid, ids: Vec<String>) -> Result<(), EngineError>;
    fn remotes(&self) -> Result<Vec<RemoteDto>, EngineError>;
    fn add_remote(&self, extension_id: String, config: Value, name: Option<String>) -> Result<RemoteDto, EngineError>;
    fn update_remote(&self, remote_id: String, config: Value) -> Result<RemoteDto, EngineError>;
    fn rename_remote(&self, remote_id: String, name: String) -> Result<RemoteDto, EngineError>;
    fn set_remote_datasets(&self, remote_id: String, datasets: Vec<Dataset>) -> Result<RemoteDto, EngineError>;
    fn remove_remote(&self, remote_id: String) -> Result<(), EngineError>;
    fn extension_processes(&self) -> Result<Vec<ExtensionProcessDto>, EngineError>;
    fn remote_call(&self, extension_id: String, remote_id: String, method: String, params: Value) -> Result<Value, EngineError>;
    fn remote_schema(&self, extension_id: String) -> Result<RemoteSchemaDto, EngineError>;
    fn list_extensions(&self) -> Result<ExtensionsOverview, EngineError>;
    fn extension_registry(&self) -> Result<RegistryDto, EngineError>;
    fn reload_extensions(&self) -> Result<(), EngineError>;
    fn set_extension_enabled(&self, id: String, enabled: bool) -> Result<(), EngineError>;
    fn install_extension(&self, source: InstallSourceDto) -> Result<InstalledExtension, EngineError>;
    fn install_extension_file(&self, path: String) -> Result<InstalledExtension, EngineError>;
    fn install_extension_folder(&self, path: String) -> Result<InstalledExtension, EngineError>;
    fn uninstall_extension(&self, id: String) -> Result<(), EngineError>;
    fn check_extension_updates(&self) -> Result<Vec<ExtensionUpdate>, EngineError>;
    fn update_extension(&self, id: String) -> Result<Option<InstalledExtension>, EngineError>;
    fn extension_config(&self, id: String) -> Result<ExtensionConfigDto, EngineError>;
    fn set_extension_config(&self, id: String, value: Value) -> Result<ExtensionConfigDto, EngineError>;
}
