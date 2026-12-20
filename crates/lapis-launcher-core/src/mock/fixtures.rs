//! Realistic seeded fixtures for [`MockState::seeded`].

use std::collections::HashMap;
use std::path::PathBuf;

use chrono::{Duration, Utc};
use lapis_domain::{
    Achievement, AchievementDefinition, AchievementProgress, AchievementRarity, ActionKind,
    CanonicalId, Compatibility, CompatibilityLevel, ConfigPathRule, ControllerSupport, Dataset,
    DlcEntry, ExeCandidate, ExtensionKind, ExtensionSource, FeatureSource, GameEntity,
    GameMetadata, GameProbe, GameSource, GameSourceKind, GameState, GameSyncKind, GameSyncState,
    GameVersion, InstallOrigin, InstalledExtension, LaunchAction, OverlayBinding, Permission,
    PlayInterval, ProcessorSettings, ProcessorTool, ProtectionInfo, Rating, RemoteEncryption,
    RemoteState, RemoteStatus, SaveLineageEntry, SavePathRule, SnapshotCategory, SteamFeatures,
    SteamworksInfo, TransferJob, TransferKind, TransferState, TransferStep, VersionCheck,
    VersionSource,
};
use lapis_engine::{
    CandidateArtwork, ConflictSide, ConflictSideKind, DaemonState, DeviceDto, DiscoveredTag,
    ExtensionConfigDto, ExtensionProcessDto, PendingActionDto, PendingActionReason, RemoteDto,
    SaveNodeDto, SearchCandidate, StorageCategories, StorageCategory, StorageUsage,
    SyncConflictDto, TagCatalog, TagGroup, TagKind,
};
use serde_json::json;
use uuid::Uuid;

use super::state::{MockExtConfig, MockState};
use crate::remote_schema::RemoteSchemaDto;

impl MockState {
    pub fn seeded() -> Self {
        let mut s = Self::empty();
        let now = Utc::now();
        s.last_sync_at = Some(now - Duration::minutes(12));

        let g1_id = Uuid::from_u128(0x0101_0101_0101_4000_8000_0000_0000_0001);
        let g2_id = Uuid::from_u128(0x0101_0101_0101_4000_8000_0000_0000_0002);
        let g3_id = Uuid::from_u128(0x0101_0101_0101_4000_8000_0000_0000_0003);
        let g4_id = Uuid::from_u128(0x0101_0101_0101_4000_8000_0000_0000_0004);
        let g5_id = Uuid::from_u128(0x0101_0101_0101_4000_8000_0000_0000_0005);

        let mut g1 = GameEntity::new(CanonicalId::steam(504230), "Celeste");
        g1.id = g1_id;
        g1.state = GameState::Installed;
        g1.install_dir = Some(PathBuf::from("/mock/games/Celeste"));
        g1.install_size_bytes = Some(1_280_000_000);
        g1.metadata = meta("Maddy Makes Games", &["Platformer", "Indie"], 97, true);
        g1.dlc = vec![DlcEntry {
            canonical_id: Some(CanonicalId::steam(1092840)),
            name: "Celeste Soundtrack".into(),
            description: Some("Original soundtrack by Lena Raine.".into()),
            owned: true,
            installed: true,
            active: true,
            ..Default::default()
        }];
        g1.actions = vec![
            LaunchAction {
                id: "play".into(),
                ..LaunchAction::primary("Play Celeste", "Celeste.exe")
            },
            LaunchAction {
                id: "editor".into(),
                name: "Level Editor".into(),
                executable: "Celeste.exe".into(),
                arguments: vec!["--editor".into()],
                kind: ActionKind::Editor,
                ..Default::default()
            },
        ];
        g1.save_paths = vec![SavePathRule::file("{InstallDir}/Saves", vec![])];
        g1.config_paths = vec![ConfigPathRule {
            path: "{InstallDir}/Saves/settings.celeste".into(),
            snapshot: true,
        }];
        let shot_image = |url: String| lapis_domain::ArtworkImage {
            kind: lapis_domain::ArtworkKind::Screenshot,
            remote_url: Some(url),
            ..lapis_domain::ArtworkImage::new(lapis_domain::ArtworkKind::Screenshot)
        };
        g1.artwork.screenshots = (1..=3)
            .map(|n| {
                let url = format!("https://picsum.photos/seed/celeste-{n}/1280/720");
                lapis_domain::Screenshot {
                    thumb: Some(shot_image(url.clone())),
                    full: shot_image(url),
                }
            })
            .collect();
        g1.artwork.trailers = vec![lapis_domain::Trailer {
            name: Some("Celeste Launch Trailer".into()),
            poster: Some(lapis_domain::ArtworkImage {
                kind: lapis_domain::ArtworkKind::Video,
                remote_url: Some("https://picsum.photos/seed/celeste-trailer/1280/720".into()),
                ..lapis_domain::ArtworkImage::new(lapis_domain::ArtworkKind::Video)
            }),
            mp4: Some(
                "https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4".into(),
            ),
            ..Default::default()
        }];
        g1.playtime
            .record_session(&s.device_id, now - Duration::days(2), 5_420);
        g1.probe = Some(steam_probe("Celeste.exe", true));
        g1.sync = GameSyncState {
            state: GameSyncKind::Synced,
            last_synced_at: s.last_sync_at,
            pending_ops: 0,
        };

        let mut g2 = GameEntity::new(CanonicalId::steam(367520), "Hollow Knight");
        g2.id = g2_id;
        g2.state = GameState::Installed;
        g2.install_origin = InstallOrigin::Adopted;
        g2.install_dir = Some(PathBuf::from("/mock/games/Hollow Knight"));
        g2.install_size_bytes = Some(9_400_000_000);
        g2.metadata = meta("Team Cherry", &["Metroidvania", "Indie"], 96, false);
        g2.version = Some(GameVersion {
            build_id: Some("1029384".into()),
            label: Some("1.5.78".into()),
            source: Some(VersionSource::Manual),
            ..Default::default()
        });
        g2.version_check = Some(VersionCheck {
            latest_build_id: "1029999".into(),
            branch: None,
            depots: Vec::new(),
            checked_at: now - Duration::hours(3),
            update_available: true,
        });
        g2.actions = vec![LaunchAction {
            id: "play".into(),
            ..LaunchAction::primary("Play Hollow Knight", "hollow_knight.exe")
        }];
        g2.sources = vec![GameSource {
            scope: "remote-server-1".into(),
            ..GameSource::new(GameSourceKind::Server, "lapis-remote-server", "367520")
        }];
        g2.save_paths = vec![SavePathRule::file(
            "%USERPROFILE%/AppData/LocalLow/Team Cherry/Hollow Knight",
            vec![],
        )];
        g2.playtime
            .record_session(&s.device_id, now - Duration::days(1), 14_200);
        g2.sync = GameSyncState {
            state: GameSyncKind::Conflict,
            last_synced_at: s.last_sync_at,
            pending_ops: 1,
        };

        let mut g3 = GameEntity::new(CanonicalId::steam(105600), "Terraria");
        g3.id = g3_id;
        g3.state = GameState::Available;
        g3.sources = vec![GameSource {
            scope: "remote-server-1".into(),
            ..GameSource::new(GameSourceKind::Server, "lapis-remote-server", "105600")
        }];
        g3.metadata = meta("Re-Logic", &["Sandbox", "Survival"], 98, false);

        let mut g4 = GameEntity::new(CanonicalId::steam(413150), "Stardew Valley");
        g4.id = g4_id;
        g4.state = GameState::Catalog;
        g4.metadata = meta("ConcernedApe", &["Simulation", "RPG"], 98, false);

        let mut g5 = GameEntity::new(
            CanonicalId::parse("local:cave-story-plus")
                .unwrap_or_else(|_| CanonicalId::steam(200900)),
            "Cave Story+",
        );
        g5.id = g5_id;
        g5.state = GameState::Installed;
        g5.install_origin = InstallOrigin::Adopted;
        g5.install_dir = Some(PathBuf::from("/mock/games/Cave Story+"));
        g5.install_size_bytes = Some(210_000_000);
        g5.metadata = meta("Nicalis", &["Platformer", "Retro"], 91, false);
        g5.metadata.protection = ProtectionInfo {
            drm: vec!["SteamStub".into()],
            ..Default::default()
        };
        g5.actions = vec![LaunchAction {
            id: "play".into(),
            ..LaunchAction::primary("Play", "CaveStory+.exe")
        }];
        g5.save_paths = vec![SavePathRule::file("{InstallDir}/data/Profile.dat", vec![])];

        s.games = vec![g1, g2, g3, g4, g5];
        // A ready-to-use Steamless processor tool so processor/batch/preset flows work in mock.
        s.processor_settings = ProcessorSettings {
            tools: vec![ProcessorTool {
                id: "steamless".into(),
                name: "Steamless CLI".into(),
                path: "/mock/tools/steamless/Steamless.CLI.exe".into(),
                args: "--quiet {input}".into(),
                output_pattern: "{exeName}.unpacked.exe".into(),
                timeout_sec: 120,
            }],
        };
        seed_extensions_and_remotes(&mut s, now);
        seed_saves_and_conflicts(&mut s, g1_id, g2_id, now);
        seed_transfers_and_misc(&mut s, g1_id, g3_id, g5_id, now);
        let ctx = s.capability_context();
        for game in &mut s.games {
            game.refresh_capabilities(&ctx);
        }
        s
    }
}

fn meta(dev: &str, genres: &[&str], percent: u8, verified: bool) -> GameMetadata {
    GameMetadata {
        short_description: Some(format!("A critically acclaimed title by {dev}.")),
        developers: vec![dev.into()],
        publishers: vec![dev.into()],
        genres: genres.iter().map(|s| (*s).into()).collect(),
        singleplayer: true,
        ratings: vec![Rating {
            source: "steam".into(),
            score: Some(9),
            percent: Some(percent),
            count: Some(45_000),
            label: Some("Overwhelmingly Positive".into()),
        }],
        controller_support: Some(ControllerSupport::Full),
        compatibility: vec![Compatibility {
            target: "steamDeck".into(),
            level: if verified {
                CompatibilityLevel::Verified
            } else {
                CompatibilityLevel::Playable
            },
        }],
        ..Default::default()
    }
}

fn steam_probe(exe: &str, will_use_emu: bool) -> GameProbe {
    GameProbe {
        exe_candidates: vec![ExeCandidate {
            path: exe.into(),
            score: 90,
            reasons: vec!["primary +90".into()],
            size_bytes: 24_000_000,
            ..Default::default()
        }],
        steamworks: Some(SteamworksInfo {
            dll: "steam_api64.dll".into(),
            sdk_version: Some("1.57".into()),
            features: SteamFeatures {
                achievements: true,
                cloud: true,
                ..Default::default()
            },
            feature_source: FeatureSource::Game,
            libraries: vec!["steam_api64.dll".into()],
            ..Default::default()
        }),
        will_use_emu,
        probed_at: Some(Utc::now()),
        ..Default::default()
    }
}

fn seed_extensions_and_remotes(s: &mut MockState, now: chrono::DateTime<Utc>) {
    let ext = |id: &str, name: &str, kind: ExtensionKind, provides: &[&str]| InstalledExtension {
        id: id.into(),
        version: "1.2.0".into(),
        kind,
        display_name: name.into(),
        enabled: true,
        is_executable: true,
        folder: format!("/mock/extensions/{id}/1.2.0"),
        source_key: "bundled".into(),
        source: ExtensionSource::Bundled,
        installed_at: now - Duration::days(10),
        provides: provides.iter().map(|p| (*p).into()).collect(),
        permissions: vec![Permission::Network, Permission::GameFiles],
        problem: None,
    };
    s.extensions = vec![
        ext(
            "lapis-meta-steam",
            "Steam Metadata",
            ExtensionKind::MetadataProvider,
            &["metadata:steam"],
        ),
        ext(
            "lapis-emu-goldberg",
            "Goldberg Emulator",
            ExtensionKind::Overlay,
            &["overlay:goldberg"],
        ),
        ext(
            "lapis-remote-server",
            "Lapis Server Remote",
            ExtensionKind::Remote,
            &["remote:server"],
        ),
        ext(
            "lapis-remote-store",
            "Cloud Store Remote",
            ExtensionKind::Remote,
            &["remote:store"],
        ),
        ext(
            "lapis-discord",
            "Discord Rich Presence",
            ExtensionKind::Service,
            &[],
        ),
    ];
    for e in &s.extensions {
        let remote_schema = (e.kind == ExtensionKind::Remote).then(|| RemoteSchemaDto {
            instance_schema: json!({"type":"object","properties":{"url":{"type":"string"}}}),
            datasets: None,
            max_instances: Some(4),
        });
        let process = matches!(e.kind, ExtensionKind::Remote | ExtensionKind::Service).then(|| {
            ExtensionProcessDto {
                id: e.id.clone(),
                kind: e.kind,
                state: DaemonState::Running,
                restarts: 0,
                message: None,
            }
        });
        s.ext_configs.insert(
            e.id.clone(),
            MockExtConfig {
                dto: ExtensionConfigDto {
                    schema: Some(json!({"type":"object"})),
                    value: json!({}),
                    secrets_set: Vec::new(),
                    secret_store_available: true,
                },
                remote_schema,
                process,
                update: None,
            },
        );
    }
    if let Some(discord) = s.ext_configs.get_mut("lapis-discord") {
        discord.dto.value = json!({
            "enabled": true,
            "privacy": "full",
            "browsing": true,
            "memberList": "name",
            "line1": {"preset": "status"},
            "line2": {"preset": "playtime"},
            "timer": "session",
            "largeImage": "cover",
            "largeImageText": "{title}",
            "smallImage": "lapis",
            "smallImageText": "Lapis",
            "clickable": "off",
            "name": "game",
            "party": true,
            "buttons": [{"kind": "store"}, {"kind": "none"}]
        });
    }
    s.remotes = vec![
        RemoteDto {
            remote_id: "remote-server-1".into(),
            extension_id: "lapis-remote-server".into(),
            name: "Home Lapis Server".into(),
            datasets: Dataset::SELECTABLE.to_vec(),
            encryption: RemoteEncryption::None,
            sync_private_datasets: false,
            config: json!({"url":"https://lapis.local"}),
            secrets_set: vec!["/token".into()],
            secret_store_available: true,
            status: RemoteStatus {
                state: RemoteState::Ok,
                code: None,
                action: None,
                message: None,
                used_bytes: Some(2_400_000_000),
                quota_bytes: Some(100_000_000_000),
                detail: None,
                encryption: None,
            },
            last_sync_at: s.last_sync_at,
        },
        RemoteDto {
            remote_id: "remote-store-1".into(),
            extension_id: "lapis-remote-store".into(),
            name: "Cloud Drive Vault".into(),
            datasets: vec![Dataset::Saves, Dataset::ConfigProfiles, Dataset::Library],
            encryption: RemoteEncryption::EndToEnd,
            sync_private_datasets: true,
            config: json!({"provider":"gdrive"}),
            secrets_set: vec!["/refreshToken".into()],
            secret_store_available: true,
            status: RemoteStatus {
                state: RemoteState::Ok,
                code: None,
                action: None,
                message: None,
                used_bytes: Some(128_000_000),
                quota_bytes: Some(15_000_000_000),
                detail: None,
                encryption: Some(RemoteEncryption::EndToEnd),
            },
            last_sync_at: s.last_sync_at,
        },
    ];
    s.devices.push(DeviceDto {
        device_id: "dev-mock-deck".into(),
        name: "Steam Deck".into(),
        os: "linux".into(),
        is_this_device: false,
        last_seen_at: Some(now - Duration::hours(2)),
        last_sync_at: Some(now - Duration::hours(2)),
        via: vec!["remote-server-1".into()],
    });
}

fn seed_saves_and_conflicts(
    s: &mut MockState,
    g1_id: Uuid,
    g2_id: Uuid,
    now: chrono::DateTime<Utc>,
) {
    s.overlays.insert(
        g1_id,
        vec![OverlayBinding {
            extension_id: "lapis-emu-goldberg".into(),
            confirmed: true,
            extra_files: Vec::new(),
        }],
    );
    let ach = |api: &str, name: &str, pct: f32, unlocked: bool| Achievement {
        definition: AchievementDefinition {
            api_name: api.into(),
            name: name.into(),
            description: Some(format!("Earn {name}.")),
            hidden: false,
            global_percent: Some(pct),
            icon: None,
            icon_locked: None,
        },
        rarity: Some(if pct > 40.0 {
            AchievementRarity::Common
        } else {
            AchievementRarity::Rare
        }),
        progress: AchievementProgress {
            unlocked_at: unlocked.then_some(now - Duration::days(1)),
            current: None,
            max: None,
        },
    };
    s.achievements.insert(
        g1_id,
        vec![
            ach("CH1_CLEAR", "Forsaken", 72.5, true),
            ach("CH7_CLEAR", "Summit", 34.0, true),
            ach("MOON_BERRY", "Wow", 4.5, false),
        ],
    );
    s.achievements.insert(
        g2_id,
        vec![
            ach("FALSE_KNIGHT", "Falsehood", 61.0, true),
            ach("RADIANCE", "Dream No More", 8.2, false),
        ],
    );

    s.saves.insert(
        g1_id,
        vec![SaveLineageEntry {
            game_id: g1_id,
            provider: "local".into(),
            save_id: "save-celeste-1".into(),
            parent_save_id: None,
            device_id: Some(s.device_id.clone()),
            saved_at: now - Duration::days(2),
            recorded_at: now - Duration::days(2),
            note: Some("Chapter 5".into()),
            label: Some("Before Temple".into()),
            size_bytes: Some(24_576),
            conflict: false,
            reason: None,
            categories: vec![SnapshotCategory::Save],
        }],
    );
    s.save_nodes.insert(
        g1_id,
        vec![SaveNodeDto {
            save_id: "save-celeste-1".into(),
            parents: Vec::new(),
            device_id: s.device_id.clone(),
            device_name: Some("Mock Device".into()),
            saved_at: now - Duration::days(2),
            label: Some("Before Temple".into()),
            reason: None,
            size_bytes: 24_576,
            playtime_seconds: Some(5_420),
            conflict: false,
            is_head: true,
            head_of: vec![s.device_id.clone()],
            blobs_local: true,
        }],
    );

    s.saves.insert(
        g2_id,
        vec![
            SaveLineageEntry {
                game_id: g2_id,
                provider: "local".into(),
                save_id: "save-hk-local".into(),
                parent_save_id: None,
                device_id: Some(s.device_id.clone()),
                saved_at: now - Duration::hours(5),
                recorded_at: now - Duration::hours(5),
                note: None,
                label: Some("City of Tears".into()),
                size_bytes: Some(65_536),
                conflict: true,
                reason: None,
                categories: vec![SnapshotCategory::Save],
            },
            SaveLineageEntry {
                game_id: g2_id,
                provider: "lapis-server".into(),
                save_id: "save-hk-deck".into(),
                parent_save_id: None,
                device_id: Some("dev-mock-deck".into()),
                saved_at: now - Duration::hours(3),
                recorded_at: now - Duration::hours(2),
                note: None,
                label: Some("Deepnest".into()),
                size_bytes: Some(68_120),
                conflict: true,
                reason: None,
                categories: vec![SnapshotCategory::Save],
            },
        ],
    );
    s.save_nodes.insert(
        g2_id,
        vec![
            SaveNodeDto {
                save_id: "save-hk-local".into(),
                parents: Vec::new(),
                device_id: s.device_id.clone(),
                device_name: Some("Mock Device".into()),
                saved_at: now - Duration::hours(5),
                label: Some("City of Tears".into()),
                reason: None,
                size_bytes: 65_536,
                playtime_seconds: Some(14_200),
                conflict: true,
                is_head: true,
                head_of: vec![s.device_id.clone()],
                blobs_local: true,
            },
            SaveNodeDto {
                save_id: "save-hk-deck".into(),
                parents: Vec::new(),
                device_id: "dev-mock-deck".into(),
                device_name: Some("Steam Deck".into()),
                saved_at: now - Duration::hours(3),
                label: Some("Deepnest".into()),
                reason: None,
                size_bytes: 68_120,
                playtime_seconds: Some(15_100),
                conflict: true,
                is_head: true,
                head_of: vec!["dev-mock-deck".into()],
                blobs_local: false,
            },
        ],
    );
    s.conflicts.push(SyncConflictDto {
        id: "conflict-hk-1".into(),
        dataset: Dataset::Saves,
        game_id: g2_id,
        detected_at: now - Duration::hours(2),
        sides: vec![
            ConflictSide {
                side: ConflictSideKind::Local,
                save_id: "save-hk-local".into(),
                device_id: s.device_id.clone(),
                device_name: Some("Mock Device".into()),
                saved_at: now - Duration::hours(5),
                size_bytes: 65_536,
                playtime_seconds: Some(14_200),
            },
            ConflictSide {
                side: ConflictSideKind::Remote,
                save_id: "save-hk-deck".into(),
                device_id: "dev-mock-deck".into(),
                device_name: Some("Steam Deck".into()),
                saved_at: now - Duration::hours(3),
                size_bytes: 68_120,
                playtime_seconds: Some(15_100),
            },
        ],
    });
}

fn seed_transfers_and_misc(
    s: &mut MockState,
    g1_id: Uuid,
    g3_id: Uuid,
    g5_id: Uuid,
    now: chrono::DateTime<Utc>,
) {
    let mut t1 = TransferJob::new(
        TransferKind::ServerDownload,
        GameSourceKind::Server,
        "Terraria",
        now - Duration::minutes(4),
    );
    t1.canonical_id = Some(CanonicalId::steam(105600));
    t1.game_id = Some(g3_id);
    t1.state = TransferState::Running;
    t1.driver_key = "lapis-remote-server".into();
    t1.bytes_done = 245_000_000;
    t1.bytes_total = Some(520_000_000);
    t1.bytes_per_second = Some(12_500_000.0);
    t1.steps = vec![TransferStep {
        name: "Download archive".into(),
        state: TransferState::Running,
        progress: Some(0.47),
    }];
    let mut t2 = TransferJob::new(
        TransferKind::ServerDownload,
        GameSourceKind::Server,
        "Celeste",
        now - Duration::days(2),
    );
    t2.canonical_id = Some(CanonicalId::steam(504230));
    t2.game_id = Some(g1_id);
    t2.state = TransferState::Completed;
    t2.driver_key = "lapis-remote-server".into();
    t2.bytes_done = 1_280_000_000;
    t2.bytes_total = Some(1_280_000_000);
    t2.ended_at = Some(now - Duration::days(2) + Duration::minutes(3));
    s.transfers = vec![t1, t2];

    s.play_intervals = vec![PlayInterval {
        session_id: Uuid::new_v4(),
        game_id: g1_id,
        device_id: s.device_id.clone(),
        started_at: now - Duration::days(2),
        ended_at: Some(now - Duration::days(2) + Duration::seconds(5_420)),
        estimated: false,
    }];
    s.pending_actions.insert(
        g5_id,
        vec![PendingActionDto {
            action_id: "coop".into(),
            action: LaunchAction::primary("Co-op Mode", "CaveStory+.exe"),
            from_device_id: Some("dev-mock-deck".into()),
            from_device_name: Some("Steam Deck".into()),
            reason: PendingActionReason::New,
        }],
    );
    s.discord_app_id = Some("123456789012345678".into());
    s.storage_usage = StorageUsage {
        measured_at: now,
        categories: StorageCategories {
            games: StorageCategory {
                bytes: 10_890_000_000,
                items: 3,
            },
            snapshots: StorageCategory {
                bytes: 158_232,
                items: 3,
            },
            transfers: StorageCategory {
                bytes: 245_000_000,
                items: 1,
            },
            extensions: StorageCategory {
                bytes: 42_000_000,
                items: 5,
            },
            media: StorageCategory {
                bytes: 18_500_000,
                items: 24,
            },
            library: StorageCategory {
                bytes: 4_200_000,
                items: 5,
            },
        },
    };
    s.search_catalog = vec![
        SearchCandidate {
            canonical_id: CanonicalId::steam(504230),
            title: "Celeste".into(),
            release_year: Some(2018),
            tags: vec!["Platformer".into(), "Indie".into()],
            artwork: CandidateArtwork::default(),
            short_description: Some("Climb Celeste Mountain.".into()),
        },
        SearchCandidate {
            canonical_id: CanonicalId::steam(367520),
            title: "Hollow Knight".into(),
            release_year: Some(2017),
            tags: vec!["Platformer".into(), "Metroidvania".into()],
            artwork: CandidateArtwork::default(),
            short_description: Some("Forge your own path in Hallownest.".into()),
        },
        SearchCandidate {
            canonical_id: CanonicalId::steam(1030300),
            title: "Hollow Knight: Silksong".into(),
            release_year: Some(2025),
            tags: vec!["Platformer".into(), "Indie".into()],
            artwork: CandidateArtwork::default(),
            short_description: Some("Discover a vast haunted kingdom.".into()),
        },
    ];
    s.tag_catalog = TagCatalog {
        provider: "lapis-meta-steam".into(),
        groups: vec![TagGroup {
            id: "genres".into(),
            title: "Genres".into(),
            kind: TagKind::Genre,
            tags: vec![
                DiscoveredTag {
                    id: "1625".into(),
                    name: "Platformer".into(),
                    game_count: Some(17864),
                    art_urls: Vec::new(),
                },
                DiscoveredTag {
                    id: "492".into(),
                    name: "Indie".into(),
                    game_count: Some(42100),
                    art_urls: Vec::new(),
                },
            ],
        }],
    };
    s.tag_members = HashMap::from([
        (
            "1625".into(),
            vec![
                "steam:504230".into(),
                "steam:367520".into(),
                "steam:1030300".into(),
            ],
        ),
        (
            "492".into(),
            vec!["steam:504230".into(), "steam:1030300".into()],
        ),
    ]);
}
