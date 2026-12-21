//! Game editing, rule suggestions, uninstall, versions, scripts, and processor methods for [`MockBackend`].

use std::path::PathBuf;

use chrono::Utc;
use lapis_domain::{
    AchievementSource, CanonicalId, ConfigPathRule, GameEntity, GameScripts, GameState,
    GameVersion, InstallOrigin, LaunchAction, MediaOverride, ProcessorRecord, ProcessorStatus,
    RuleSuggestion, RuleSuggestions, SaveLineageEntry, SavePathRule, ScreenshotOverride,
    SnapshotCategory, TrailerOverride, UninstallCategory, UninstallItem, UninstallPlan,
    UninstallReport, UserDetails, VersionCheck, VersionSource, assign_action_ids, check_branch,
    check_build_id, check_depots, check_label,
};
use lapis_engine::{
    AchievementFormatDto, AchievementSourceTest, ConfigPathTest, EngineError, EngineEvent,
    GameProcessorConfig, InstalledVersionInput, MatchedBy, MediaOverrideInput, PreUpdateSnapshot,
    RefreshResult, SaveChange, SaveSuggestions, ScreenshotInput, SuggestedKind, SuggestedRule,
    SuggestionProvider, TrailerInput, UserDetailsInput, WikiSource,
};
use uuid::Uuid;

use super::MockBackend;
use crate::error::engine_error;
use crate::uninstall_options::{UninstallChoice, to_options};

fn map_media(
    input: Option<MediaOverrideInput>,
    existing: &Option<MediaOverride>,
) -> Option<MediaOverride> {
    match input? {
        MediaOverrideInput::File { source } => {
            let name = source
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "image.png".to_owned());
            Some(MediaOverride::Local {
                path: format!("mock/{name}"),
                size_bytes: Some(1024),
            })
        }
        MediaOverrideInput::Url { url } => Some(MediaOverride::Remote { url }),
        MediaOverrideInput::Keep => existing.clone(),
        MediaOverrideInput::Stored { path } => Some(MediaOverride::Local {
            path,
            size_bytes: Some(1024),
        }),
    }
}

fn map_shot(input: ScreenshotInput) -> ScreenshotOverride {
    ScreenshotOverride {
        full: map_media(Some(input.full), &None)
            .unwrap_or(MediaOverride::Remote { url: String::new() }),
        thumb: map_media(input.thumb, &None),
    }
}

fn map_trailer(input: TrailerInput) -> TrailerOverride {
    TrailerOverride {
        name: input.name,
        poster: map_media(input.poster, &None),
        webm: input.webm,
        mp4: input.mp4,
        hls: input.hls,
    }
}

impl MockBackend {
    fn edit_and_notify(
        &self,
        game_id: Uuid,
        f: impl FnOnce(&mut GameEntity) -> Result<(), EngineError>,
    ) -> Result<GameEntity, EngineError> {
        let game = self.mutate_game(game_id, f)?;
        self.events.publish(EngineEvent::GameChanged { game_id });
        Ok(game)
    }

    pub async fn suggest_save_paths(&self, game_id: Uuid) -> Result<SaveSuggestions, EngineError> {
        let s = self.lock();
        let game = s.game(game_id)?;
        let path = format!("{{InstallDir}}/Saves/{}", game.title.replace(' ', "_"));
        Ok(SaveSuggestions {
            source: Some(WikiSource {
                page: game.title.clone(),
                matched_by: MatchedBy::Title,
            }),
            manifest: None,
            rules: vec![SuggestedRule {
                kind: SuggestedKind::Save,
                os: lapis_domain::Os::Windows,
                template: path.clone(),
                rule: Some(SavePathRule::file(path, vec![])),
                resolved_path: game.install_dir.as_ref().map(|d| d.join("Saves")),
                exists: game.is_installed_here(),
                skipped: None,
                provider: SuggestionProvider::Pcgamingwiki,
            }],
        })
    }

    pub async fn suggest_rules(&self, game_id: Uuid) -> Result<RuleSuggestions, EngineError> {
        let s = self.lock();
        let game = s.game(game_id)?;
        Ok(RuleSuggestions {
            save_paths: vec![RuleSuggestion::new(
                SavePathRule::file("{InstallDir}/Saves", vec![]),
                "Mock folder match",
            )],
            achievement_sources: vec![RuleSuggestion::new(
                AchievementSource {
                    path: "{InstallDir}/steam_settings/saves/*/achievements.json".into(),
                    format: "gse".into(),
                },
                "Found steam_settings",
            )],
            config_paths: vec![RuleSuggestion::new(
                ConfigPathRule {
                    path: format!(
                        "{{InstallDir}}/{}.ini",
                        game.title.to_lowercase().replace(' ', "_")
                    ),
                    snapshot: true,
                },
                "Config file pattern",
            )],
            warnings: Vec::new(),
        })
    }

    pub async fn set_game_actions(
        &self,
        game_id: Uuid,
        mut actions: Vec<LaunchAction>,
    ) -> Result<GameEntity, EngineError> {
        assign_action_ids(&mut actions);
        self.edit_and_notify(game_id, |g| {
            g.actions = actions;
            Ok(())
        })
    }

    pub async fn set_game_save_paths(
        &self,
        game_id: Uuid,
        rules: Vec<SavePathRule>,
    ) -> Result<GameEntity, EngineError> {
        self.edit_and_notify(game_id, |g| {
            g.save_paths = rules;
            Ok(())
        })
    }

    pub async fn set_achievement_sources(
        &self,
        game_id: Uuid,
        rules: Vec<AchievementSource>,
    ) -> Result<GameEntity, EngineError> {
        self.edit_and_notify(game_id, |g| {
            g.achievement_sources = rules;
            Ok(())
        })
    }

    pub async fn achievement_formats(&self) -> Result<Vec<AchievementFormatDto>, EngineError> {
        Ok(vec![
            AchievementFormatDto {
                id: "gse".into(),
                display_name: "Goldberg / GSE".into(),
                default_paths: vec!["%APPDATA%/GSE Saves/*/achievements.json".into()],
            },
            AchievementFormatDto {
                id: "codex".into(),
                display_name: "CODEX".into(),
                default_paths: vec!["%PUBLIC%/Documents/Steam/CODEX/*/achievements.ini".into()],
            },
        ])
    }

    pub async fn test_achievement_source(
        &self,
        game_id: Uuid,
        rule: AchievementSource,
    ) -> Result<AchievementSourceTest, EngineError> {
        let s = self.lock();
        let game = s.game(game_id)?;
        let achs = s
            .achievements
            .get(&game_id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let base = game
            .install_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from("/mock/game"));
        Ok(AchievementSourceTest {
            matched_files: vec![base.join(rule.path.trim_start_matches("{InstallDir}/"))],
            parsed: u32::try_from(achs.len()).unwrap_or(0),
            unlocked: u32::try_from(
                achs.iter()
                    .filter(|a| a.progress.unlocked_at.is_some())
                    .count(),
            )
            .unwrap_or(0),
            error: None,
        })
    }

    pub async fn set_config_paths(
        &self,
        game_id: Uuid,
        rules: Vec<ConfigPathRule>,
    ) -> Result<GameEntity, EngineError> {
        self.edit_and_notify(game_id, |g| {
            g.config_paths = rules;
            Ok(())
        })
    }

    pub async fn test_config_path(
        &self,
        game_id: Uuid,
        rule: ConfigPathRule,
    ) -> Result<ConfigPathTest, EngineError> {
        let s = self.lock();
        let game = s.game(game_id)?;
        let base = game
            .install_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from("/mock/game"));
        Ok(ConfigPathTest {
            matched_files: vec![base.join(rule.path.trim_start_matches("{InstallDir}/"))],
            total_bytes: 4_096,
        })
    }

    pub async fn set_user_details(
        &self,
        game_id: Uuid,
        input: UserDetailsInput,
    ) -> Result<GameEntity, EngineError> {
        self.edit_and_notify(game_id, |g| {
            let u = &g.user;
            g.user = UserDetails {
                sort_title: input.sort_title,
                released_on: input.released_on,
                developers: input.developers,
                publishers: input.publishers,
                genres: input.genres,
                tags: input.tags,
                completion_status: input.completion_status,
                description: input.description,
                links: input.links,
                hidden: input.hidden,
                favorite: input.favorite,
                playtime_seconds_override: input.playtime_seconds_override,
                play_count_override: input.play_count_override,
                last_played_override: input.last_played_override,
                icon: map_media(input.icon, &u.icon),
                cover: map_media(input.cover, &u.cover),
                background: map_media(input.background, &u.background),
                logo: map_media(input.logo, &u.logo),
                header: map_media(input.header, &u.header),
                screenshots: input
                    .screenshots
                    .map(|list| list.into_iter().map(map_shot).collect()),
                trailers: input
                    .trailers
                    .map(|list| list.into_iter().map(map_trailer).collect()),
            };
            Ok(())
        })
    }

    pub async fn set_title(&self, game_id: Uuid, title: String) -> Result<GameEntity, EngineError> {
        self.edit_and_notify(game_id, |g| {
            g.set_title(&title)
                .map_err(|e| engine_error("game.invalidTitle", e.to_string()))
        })
    }

    pub async fn relink_game(
        &self,
        game_id: Uuid,
        canonical_id: String,
    ) -> Result<GameEntity, EngineError> {
        let cid = CanonicalId::parse(canonical_id.trim())?;
        let mut s = self.lock();
        if s.games
            .iter()
            .any(|g| g.id != game_id && g.canonical_id == cid)
        {
            return Err(engine_error(
                "game.idInUse",
                "Another game already has this canonical id.",
            ));
        }
        let ctx = s.capability_context();
        let game = s.game_mut(game_id)?;
        game.canonical_id = cid;
        game.refresh_capabilities(&ctx);
        let updated = game.clone();
        drop(s);
        self.events.publish(EngineEvent::GameChanged { game_id });
        Ok(updated)
    }

    pub async fn set_install_dir(
        &self,
        game_id: Uuid,
        path: Option<PathBuf>,
    ) -> Result<GameEntity, EngineError> {
        self.edit_and_notify(game_id, |g| {
            g.install_dir = path.filter(|p| !p.as_os_str().is_empty());
            if g.install_dir.is_some() && !g.state.has_files() {
                g.state = GameState::Installed;
                g.install_origin = InstallOrigin::Adopted;
            } else if g.install_dir.is_none() && g.state.has_files() {
                g.state = GameState::Catalog;
            }
            Ok(())
        })
    }

    pub async fn refresh_metadata(
        &self,
        game_id: Uuid,
        _replace: bool,
    ) -> Result<RefreshResult, EngineError> {
        let game = self.edit_and_notify(game_id, |g| {
            g.metadata.fetched_on = Some(Utc::now());
            Ok(())
        })?;
        Ok(RefreshResult {
            game,
            provider: "lapis-meta-steam".into(),
            skipped: Vec::new(),
        })
    }

    pub async fn uninstall_plan(
        &self,
        game_id: Uuid,
        choice: UninstallChoice,
    ) -> Result<UninstallPlan, EngineError> {
        let s = self.lock();
        let game = s.game(game_id)?;
        let opts = to_options(&choice);
        let mut items = Vec::new();
        if opts.files {
            if let Some(dir) = &game.install_dir {
                items.push(UninstallItem {
                    category: UninstallCategory::Files,
                    path: dir.clone(),
                    folder: true,
                    bytes: game.install_size_bytes.unwrap_or(0),
                });
            }
        }
        Ok(UninstallPlan {
            game_id,
            items,
            kept: Vec::new(),
            safety_snapshot: opts.saves,
            remove_record: opts.remove_record,
            state_after: (!opts.remove_record).then_some(if opts.files {
                GameState::Catalog
            } else {
                game.state
            }),
        })
    }

    pub async fn uninstall_game(
        &self,
        game_id: Uuid,
        choice: UninstallChoice,
    ) -> Result<UninstallReport, EngineError> {
        let opts = to_options(&choice);
        let removed_items = self.uninstall_plan(game_id, choice).await?.items;
        let mut s = self.lock();
        let _ = s.game(game_id)?;
        if opts.remove_record {
            s.games.retain(|g| g.id != game_id);
            drop(s);
            self.events.publish(EngineEvent::GameStateChanged {
                game_id,
                state: None,
            });
        } else {
            let ctx = s.capability_context();
            let g = s.game_mut(game_id)?;
            if opts.files {
                g.install_dir = None;
                g.install_size_bytes = None;
                g.state = GameState::Catalog;
            }
            g.refresh_capabilities(&ctx);
            drop(s);
            self.events.publish(EngineEvent::GameChanged { game_id });
        }
        Ok(UninstallReport {
            game_id,
            removed: removed_items,
            kept: Vec::new(),
            safety_save_id: None,
            record_removed: opts.remove_record,
        })
    }

    pub async fn set_dlc_active(
        &self,
        game_id: Uuid,
        dlc_id: String,
        active: Option<bool>,
    ) -> Result<GameEntity, EngineError> {
        self.edit_and_notify(game_id, |g| {
            let entry = g
                .dlc
                .iter_mut()
                .find(|d| {
                    d.canonical_id
                        .as_ref()
                        .is_some_and(|c| c.to_string() == dlc_id)
                        || d.name == dlc_id
                })
                .ok_or_else(|| engine_error("dlc.notFound", "No such DLC entry."))?;
            entry.active_override = active;
            entry.active = entry.effective_active();
            Ok(())
        })
    }

    pub async fn set_installed_version(
        &self,
        game_id: Uuid,
        version: Option<InstalledVersionInput>,
    ) -> Result<GameEntity, EngineError> {
        let next = match version {
            None => None,
            Some(v) => {
                let err =
                    |e: lapis_domain::VersionError| engine_error("version.invalid", e.to_string());
                Some(GameVersion {
                    build_id: Some(check_build_id(&v.build_id).map_err(err)?),
                    branch: check_branch(v.branch.as_deref()).map_err(err)?,
                    label: check_label(v.label.as_deref()).map_err(err)?,
                    updated_at: Some(Utc::now()),
                    depots: check_depots(v.depots).map_err(err)?,
                    source: Some(VersionSource::Manual),
                })
            }
        };
        self.edit_and_notify(game_id, |g| {
            g.version = next;
            Ok(())
        })
    }

    pub async fn check_latest_version(&self, game_id: Uuid) -> Result<VersionCheck, EngineError> {
        let mut s = self.lock();
        let game = s.game_mut(game_id)?;
        let latest = game
            .version
            .as_ref()
            .and_then(|v| v.build_id.clone())
            .unwrap_or_else(|| "1000001".into());
        let check = VersionCheck {
            latest_build_id: latest,
            branch: None,
            depots: Vec::new(),
            checked_at: Utc::now(),
            update_available: false,
        };
        game.version_check = Some(check.clone());
        Ok(check)
    }

    pub async fn snapshot_before_update(
        &self,
        game_id: Uuid,
        reason: String,
    ) -> Result<PreUpdateSnapshot, EngineError> {
        let save_id = {
            let mut s = self.lock();
            let _ = s.game(game_id)?;
            let id = s.next_id("preupdate");
            let now = Utc::now();
            let dev = Some(s.device_id.clone());
            s.saves.entry(game_id).or_default().insert(
                0,
                SaveLineageEntry {
                    game_id,
                    provider: "local".into(),
                    save_id: id.clone(),
                    parent_save_id: None,
                    device_id: dev,
                    saved_at: now,
                    recorded_at: now,
                    note: None,
                    label: None,
                    size_bytes: Some(16_384),
                    conflict: false,
                    reason: Some(reason.clone()),
                    categories: vec![SnapshotCategory::Save],
                },
            );
            id
        };
        Ok(PreUpdateSnapshot {
            save_id: Some(save_id),
            change: SaveChange::FirstSeen,
            reason,
        })
    }

    pub async fn set_game_scripts(
        &self,
        game_id: Uuid,
        scripts: GameScripts,
    ) -> Result<GameEntity, EngineError> {
        self.edit_and_notify(game_id, |g| {
            g.scripts = scripts;
            Ok(())
        })
    }

    pub async fn set_game_processor(
        &self,
        game_id: Uuid,
        config: GameProcessorConfig,
    ) -> Result<GameEntity, EngineError> {
        self.edit_and_notify(game_id, |g| {
            g.processor.enabled = config.enabled;
            g.processor.tool_id = config.tool_id;
            g.processor.exe = config.exe;
            g.processor.refresh_status();
            Ok(())
        })
    }

    pub async fn rerun_processor(&self, game_id: Uuid) -> Result<ProcessorRecord, EngineError> {
        let mut s = self.lock();
        let game = s.game_mut(game_id)?;
        let Some(tool_id) = game
            .processor
            .tool_id
            .clone()
            .filter(|_| game.processor.enabled)
        else {
            return Err(engine_error(
                "processor.notConfigured",
                "Processor is not enabled for this game.",
            ));
        };
        let record = ProcessorRecord {
            status: ProcessorStatus::Applied,
            source_sha256: "0".repeat(64),
            tool_id,
            output_path: Some(PathBuf::from("/mock/cache/processed.exe")),
            ran_at: Utc::now(),
            message: None,
        };
        game.processor.record = Some(record.clone());
        game.processor.refresh_status();
        Ok(record)
    }

    pub async fn clear_processor_cache(&self, game_id: Uuid) -> Result<GameEntity, EngineError> {
        self.edit_and_notify(game_id, |g| {
            g.processor.record = None;
            g.processor.refresh_status();
            Ok(())
        })
    }

    pub async fn processor_status(
        &self,
        game_id: Uuid,
    ) -> Result<Option<ProcessorStatus>, EngineError> {
        Ok(self
            .lock()
            .games
            .iter()
            .find(|g| g.id == game_id)
            .map(|g| g.processor.status))
    }
}
