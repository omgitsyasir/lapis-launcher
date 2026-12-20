//! Library, play lifecycle, playtime, probing, and catalog search methods for [`MockBackend`].

use std::collections::BTreeMap;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use lapis_domain::{
    CanonicalId, ExeCandidate, GameEntity, GameProbe, GameState, InstallOrigin, PlayInterval,
    PlaytimeDay, apply_run_attribute_changes, playtime_days as compute_playtime_days,
    validate_language_tag,
};
use lapis_engine::{
    EngineError, EngineEvent, ExitSummary, LaunchRequestDto, LaunchResult, LibraryCandidate,
    PresenceTextDto, ProbeTarget, SearchCandidate, SearchResult, TagCatalog,
};
use uuid::Uuid;

use super::{MockBackend, state::MockState};
use crate::details_dto::GameDetails;
use crate::details_map::to_details;
use crate::error::engine_error;
use crate::library_edit::AddGameInput;
use crate::metadata_provider::resolve;
use crate::play_info::{PlayInfo, play_info};
use crate::run_attributes::launch_attributes;

fn map_candidates(
    s: &MockState,
    limit: u32,
    mut keep: impl FnMut(&SearchCandidate) -> bool,
) -> Vec<LibraryCandidate> {
    let max = usize::try_from(limit.clamp(1, 50)).unwrap_or(50);
    s.search_catalog
        .iter()
        .filter(|c| keep(c))
        .take(max)
        .map(|c| LibraryCandidate {
            in_library: s
                .games
                .iter()
                .find(|g| g.canonical_id == c.canonical_id)
                .map(|g| g.id),
            candidate: c.clone(),
        })
        .collect()
}

fn build_probe(exe: &str, will_use_emu: bool) -> GameProbe {
    GameProbe {
        exe_candidates: vec![ExeCandidate {
            path: exe.into(),
            score: 85,
            reasons: vec!["main +85".into()],
            size_bytes: 12_000_000,
            ..Default::default()
        }],
        will_use_emu,
        probed_at: Some(Utc::now()),
        ..Default::default()
    }
}

impl MockBackend {
    pub async fn list_games(&self) -> Result<Vec<GameEntity>, EngineError> {
        Ok(self.lock().games.clone())
    }

    pub async fn get_game(&self, id: Uuid) -> Result<Option<GameEntity>, EngineError> {
        Ok(self.lock().games.iter().find(|g| g.id == id).cloned())
    }

    pub async fn game_details(
        &self,
        canonical_id: String,
    ) -> Result<Option<GameDetails>, EngineError> {
        let s = self.lock();
        let Some(game) = s
            .games
            .iter()
            .find(|g| g.canonical_id.to_string() == canonical_id)
        else {
            return Ok(None);
        };
        let achs = s
            .achievements
            .get(&game.id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        Ok(Some(to_details(game, achs, &s.media_root)))
    }

    pub async fn launch_game(
        &self,
        request: LaunchRequestDto,
    ) -> Result<LaunchResult, EngineError> {
        let game_id = request.game_id;
        let attrs = launch_attributes(request.attributes);
        let run_id = Uuid::new_v4();
        let pid = 42_420_u32;
        {
            let mut s = self.lock();
            let ctx = s.capability_context();
            let game = s.game_mut(game_id)?;
            if game.state.is_running() {
                return Err(engine_error(
                    "game.running",
                    "This game is already running.",
                ));
            }
            if !game.state.has_files() {
                return Err(engine_error("game.notInstalled", "Install the game first."));
            }
            game.transition_to(GameState::Running)?;
            game.refresh_capabilities(&ctx);
            s.active_runs.insert(game_id, (run_id, Utc::now()));
            s.run_attributes.insert(game_id, attrs);
        }
        self.events.publish(EngineEvent::GameStarted {
            game_id,
            session_id: Some(run_id),
            pid: Some(pid),
        });
        self.events.publish(EngineEvent::GameStateChanged {
            game_id,
            state: Some(GameState::Running),
        });
        Ok(LaunchResult {
            session_id: Some(run_id),
            pid: Some(pid),
            notices: Vec::new(),
        })
    }

    pub async fn stop_game(&self, game_id: Uuid) -> Result<(), EngineError> {
        let played_seconds = {
            let mut s = self.lock();
            let ctx = s.capability_context();
            let device_id = s.device_id.clone();
            let now = Utc::now();
            let (session_id, started_at) = s
                .active_runs
                .remove(&game_id)
                .unwrap_or_else(|| (Uuid::new_v4(), now));
            let played = u64::try_from((now - started_at).num_seconds().max(1)).unwrap_or(1);
            let game = s.game_mut(game_id)?;
            if !game.state.is_running() {
                return Err(engine_error("game.notRunning", "This game is not running."));
            }
            game.transition_to(GameState::Installed)?;
            game.playtime.record_session(&device_id, started_at, played);
            game.refresh_capabilities(&ctx);
            s.run_attributes.remove(&game_id);
            s.play_intervals.push(PlayInterval {
                session_id,
                game_id,
                device_id,
                started_at,
                ended_at: Some(now),
                estimated: false,
            });
            played
        };
        self.events.publish(EngineEvent::GameExited {
            game_id,
            summary: ExitSummary {
                exit_code: Some(0),
                played_seconds,
                ..Default::default()
            },
        });
        self.events.publish(EngineEvent::GameStateChanged {
            game_id,
            state: Some(GameState::Installed),
        });
        Ok(())
    }

    pub async fn suspend_game(&self, game_id: Uuid) -> Result<(), EngineError> {
        self.mutate_game(game_id, |game| {
            if !game.state.is_running() {
                return Err(engine_error("game.notRunning", "This game is not running."));
            }
            game.transition_to(GameState::Suspended).map_err(Into::into)
        })?;
        self.events.publish(EngineEvent::GameSuspended { game_id });
        self.events.publish(EngineEvent::GameStateChanged {
            game_id,
            state: Some(GameState::Suspended),
        });
        Ok(())
    }

    pub async fn resume_game(&self, game_id: Uuid) -> Result<(), EngineError> {
        self.mutate_game(game_id, |game| {
            if game.state != GameState::Suspended {
                return Err(engine_error(
                    "game.invalidState",
                    "This game is not suspended.",
                ));
            }
            game.transition_to(GameState::Running).map_err(Into::into)
        })?;
        self.events.publish(EngineEvent::GameResumed { game_id });
        self.events.publish(EngineEvent::GameStateChanged {
            game_id,
            state: Some(GameState::Running),
        });
        Ok(())
    }

    pub async fn play_info(&self, game_id: Uuid) -> Result<PlayInfo, EngineError> {
        Ok(play_info(self.lock().game(game_id)?))
    }

    pub async fn playtime_days(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        utc_offset_minutes: i32,
        device_id: Option<String>,
    ) -> Result<Vec<PlaytimeDay>, EngineError> {
        let s = self.lock();
        let filtered: Vec<PlayInterval> = s
            .play_intervals
            .iter()
            .filter(|i| device_id.as_deref().is_none_or(|d| i.device_id == d))
            .cloned()
            .collect();
        compute_playtime_days(&filtered, from, to, utc_offset_minutes, Utc::now()).ok_or_else(
            || {
                engine_error(
                    "playtime.invalidOffset",
                    "UTC offset must be within +-24 hours.",
                )
            },
        )
    }

    pub async fn run_attributes(
        &self,
        game_id: Uuid,
    ) -> Result<BTreeMap<String, String>, EngineError> {
        let s = self.lock();
        let _ = s.game(game_id)?;
        Ok(s.run_attributes.get(&game_id).cloned().unwrap_or_default())
    }

    pub async fn set_run_attributes(
        &self,
        game_id: Uuid,
        changes: BTreeMap<String, Option<String>>,
    ) -> Result<BTreeMap<String, String>, EngineError> {
        let mut s = self.lock();
        if !s.game(game_id)?.state.is_running() {
            return Err(engine_error("game.notRunning", "This game is not running."));
        }
        let current = s.run_attributes.get(&game_id).cloned().unwrap_or_default();
        let Some(next) = apply_run_attribute_changes(&current, &changes)
            .map_err(|e| engine_error("run.invalidAttribute", e.to_string()))?
        else {
            return Ok(current);
        };
        let run_id = s
            .active_runs
            .get(&game_id)
            .map(|(id, _)| *id)
            .unwrap_or_else(Uuid::new_v4);
        s.run_attributes.insert(game_id, next.clone());
        drop(s);
        self.events.publish(EngineEvent::RunAttributesChanged {
            game_id,
            run_id,
            attributes: next.clone(),
        });
        Ok(next)
    }

    pub async fn presence_text(
        &self,
        game_id: Uuid,
        language: String,
    ) -> Result<Option<PresenceTextDto>, EngineError> {
        validate_language_tag(&language)?;
        let s = self.lock();
        let game = s.game(game_id)?;
        if game.canonical_id.namespace() != "steam" {
            return Ok(None);
        }
        Ok(Some(PresenceTextDto {
            provider: "steam".into(),
            format: "steam".into(),
            language,
            tokens: BTreeMap::from([("#Status_InGame".into(), format!("Playing {}", game.title))]),
            fallback: None,
            fetched_at_ms: Utc::now().timestamp_millis(),
            max_age_seconds: 86_400,
        }))
    }

    pub async fn search_games(
        &self,
        query: String,
        limit: u32,
        provider: Option<String>,
    ) -> Result<SearchResult, EngineError> {
        let s = self.lock();
        let ns = resolve(&s.registry(), provider.as_deref())?;
        let q = query.trim().to_ascii_lowercase();
        let candidates = map_candidates(&s, limit, |c| {
            q.is_empty() || c.title.to_ascii_lowercase().contains(&q)
        });
        Ok(SearchResult {
            provider: format!("lapis-meta-{ns}"),
            candidates,
        })
    }

    pub async fn discover_tags(&self, provider: Option<String>) -> Result<TagCatalog, EngineError> {
        let s = self.lock();
        let _ = resolve(&s.registry(), provider.as_deref())?;
        Ok(s.tag_catalog.clone())
    }

    pub async fn list_by_tag(
        &self,
        tag_id: String,
        limit: u32,
        provider: Option<String>,
    ) -> Result<SearchResult, EngineError> {
        let s = self.lock();
        let ns = resolve(&s.registry(), provider.as_deref())?;
        let ids = s.tag_members.get(&tag_id);
        let candidates = map_candidates(&s, limit, |c| {
            ids.is_some_and(|list| list.contains(&c.canonical_id.to_string()))
        });
        Ok(SearchResult {
            provider: format!("lapis-meta-{ns}"),
            candidates,
        })
    }

    pub async fn add_catalog_game(
        &self,
        canonical_id: String,
        title: String,
    ) -> Result<GameEntity, EngineError> {
        let cid = CanonicalId::parse(canonical_id.trim())?;
        let title = title.trim();
        if title.is_empty() {
            return Err(engine_error(
                "library.invalidTitle",
                "Give the game a title.",
            ));
        }
        let mut s = self.lock();
        if s.games.iter().any(|g| g.canonical_id == cid) {
            return Err(engine_error(
                "game.idInUse",
                "Another game already has this canonical id.",
            ));
        }
        let mut game = GameEntity::new(cid, title);
        game.state = GameState::Available;
        s.refresh_game(&mut game);
        let id = game.id;
        s.games.push(game.clone());
        drop(s);
        self.events
            .publish(EngineEvent::GameChanged { game_id: id });
        Ok(game)
    }

    pub async fn add_local_game(&self, input: AddGameInput) -> Result<GameEntity, EngineError> {
        let title = input.title.trim();
        if title.is_empty() {
            return Err(engine_error(
                "library.invalidTitle",
                "Give the game a title.",
            ));
        }
        let cid = match input.canonical_id.as_deref().map(str::trim) {
            None | Some("") => {
                CanonicalId::parse(&format!("local:{}", title.to_lowercase().replace(' ', "-")))?
            }
            Some(text) => CanonicalId::parse(text).map_err(|_| {
                engine_error(
                    "library.invalidCanonicalId",
                    "A store id looks like steam:1740300.",
                )
            })?,
        };
        let mut s = self.lock();
        if s.games.iter().any(|g| g.canonical_id == cid) {
            return Err(engine_error(
                "game.idInUse",
                "Another game already has this canonical id.",
            ));
        }
        let mut game = GameEntity::new(cid, title);
        game.state = GameState::Installed;
        game.install_origin = InstallOrigin::Adopted;
        game.install_dir = Some(PathBuf::from(input.install_dir.trim()));
        game.install_size_bytes = Some(512_000_000);
        s.refresh_game(&mut game);
        let game_id = game.id;
        s.games.push(game.clone());
        drop(s);
        self.events.publish(EngineEvent::GameChanged { game_id });
        Ok(game)
    }

    pub async fn probe_game_folder(&self, target: ProbeTarget) -> Result<GameProbe, EngineError> {
        match target {
            ProbeTarget::Path(_) => Ok(build_probe("game.exe", false)),
            ProbeTarget::Game(game_id) => {
                let probe = {
                    let mut s = self.lock();
                    let ctx = s.capability_context();
                    let game = s.game_mut(game_id)?;
                    if !game.is_installed_here() {
                        return Err(engine_error("game.notInstalled", "Game is not installed."));
                    }
                    let exe = game
                        .actions
                        .first()
                        .map_or("game.exe", |a| a.executable.as_str())
                        .to_owned();
                    let probe = build_probe(&exe, game.canonical_id.namespace() == "steam");
                    game.probe = Some(probe.clone());
                    game.refresh_capabilities(&ctx);
                    probe
                };
                self.events.publish(EngineEvent::GameChanged { game_id });
                Ok(probe)
            }
        }
    }

    pub async fn game_probe(&self, game_id: Uuid) -> Result<Option<GameProbe>, EngineError> {
        Ok(self
            .lock()
            .games
            .iter()
            .find(|g| g.id == game_id)
            .and_then(|g| g.probe.clone()))
    }
}
