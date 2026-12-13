# `lapis-core` gaps for `0.1.0-beta.2`

Audit of `v0.1.0-beta.1` (`lapis-domain`, `lapis-engine`, `lapis-saves`) against Steam dumps of
12 games. Nothing here was changed in `lapis-core`.

## Already there, the launcher just ignores it

No engine work. Turn 3 reads these.

- `GameMetadata`: `publishers`, `tags`, `categories`, `platforms`, `released_on`, `website`,
  `store_url`, `sort_title`, `singleplayer`, `multiplayer_modes`.
- `GameEntity`: `tree_hash`, `actions`, `save_paths`.
- `LaunchAction`: `name`, `arguments`, `os`, `env`, `working_dir`, `is_primary`.
- `LaunchRequestDto.action` picks a launch profile by name today.
- `ArtworkKind`: `Poster`, `Hero`, `Logo`, `Header`, `Icon`, `Screenshot`, `Video`.

## In the types, but unreachable through `beta.1` (highest priority)

| Gap | Effect | Needed |
| :--- | :--- | :--- |
| Nothing can write `GameEntity.artwork` | Live mode has no covers. `DeliveredContent` holds only actions, roms, save paths. | `set_artwork(game_id, ArtworkSet)`, or artwork on `TransferRequestDto`. |
| Metadata is set only when a transfer creates the record | It cannot be refreshed or enriched. | `fill_metadata(game_id, GameMetadata)` (over `fill_from`) and a replace variant. |
| No library editing | Actions and save rules cannot be corrected. | `set_actions`, `set_save_paths`, add a game without a transfer. |
| Extension sidecars only provide acquisition | A metadata sidecar has no way to hand data back. | A metadata-provider kind and RPC; engine writes the result and emits `gameStateChanged` or a new `gameChanged`. |
| `ArtworkImage.local_path` has no stated root | Hosts must guess, and scope file access. | Define an engine-owned media folder; paths inside it; expose the root. |

## Missing from `lapis-domain` / `LapisEngine`

These change behaviour (install, launch, saves) or are store-neutral facts every client needs.

| Entity | Dump source | Proposal |
| :--- | :--- | :--- |
| Version / build id | `04` public `buildid`, `timeupdated` | `GameEntity.version: Option<GameVersion { build_id, label, updated_at }>`; `available_version` for updates. |
| Save include patterns | `05` `pattern`, `recursive` | `SavePathRule.include: Vec<String>`, `recursive`. Today `*`/`?` paths are skipped (`SkipReason::Wildcard`) and `is_regex` rules are skipped. |
| Account placeholder | `05` `{64BitSteamID}` (Elden Ring, Metaphor, Portal 2) | A `{StoreUserId}` token resolved by the host. Today it cannot resolve. |
| `LocalLow` token | `05` `WinAppDataLocalLow` | `%LOCALLOW%`. Today only `%USERPROFILE%/AppData/LocalLow` works. |
| Per-OS save roots | `05` `rootoverrides` | Can be expanded to one rule per `os` by the mapper; no engine change needed. |
| Launch gating | `03` `betakey`, `ownsdlc`, `osarch`, `type` | `LaunchAction.requires_dlc`, `branch`, `arch`, `kind`, plus a stable `id` (names repeat in the dumps). |
| DLC | `10` | `DlcEntry { canonical_id, name, owned, installed, size_bytes, released_on }`. |
| Achievement definitions | `08` | `Achievement { api_name, name, description, hidden, global_percent, icon, icon_locked }`, stored apart from the game document (137 for Terraria). Rarity tier is derived, not stored. |
| Achievement unlocks | not in dumps | `unlocked_at`, `progress` per device, merged like playtime; `achievements(game_id)` and an `achievementUnlocked` event. Feeds `lapis-hud`. |
| Review summary | `02` | `ratings: Vec<Rating { source, score, percent, count, label }>` (Steam, Metacritic). |
| Logo position | `02` `logo_position` | `ArtworkSet.logo_position: Option<{ pin, width_pct, height_pct }>`. |
| Screenshot and video pairing | `07`, `11` | `ArtworkImage.thumb_path/thumb_url`, `title`; for video a stream URL with its kind (`hls`, `dash`). |
| Input and handheld support | `02` controller, Deck category | `GameMetadata.controller_support`, `compatibility`. |
| Languages, age rating | `02`, `07` | `GameMetadata.languages`, `age_rating`. |

## Stays in the metadata sidecar (`lapis-meta-steam`)

Steam formats and storefront content; the sidecar maps them to the neutral types above.

- Depot and manifest ids, branch passwords, `installscript` details (acquisition's concern).
- Hashed or legacy CDN asset names and URL building.
- Raw UFS root names and `pathtransforms` (mapped to `SavePathRule`).
- Store tag ids (resolve to names, then fill `tags`), category ids (to `categories`).
- Price, packages, system requirements HTML, press quotes, EULAs, legal notice.
- Steam Input templates, `cloud.quota`, `maxnumfiles`.

## Dump tool follow-ups (not engine work)

- Write `09_reviews_summary.json` (review counts); it is absent for all games.
- Emit tag names beside `store_tags` ids.
- Fetch DLC header and text where missing; always write lists as arrays.
- Fill missing gray achievement icons; download trailers if offline playback is wanted.

The launcher's `media.json` sidecar was replaced by engine calls in plan `l1-core-beta2`:
artwork, metadata, DLC and achievements are read from `lapis-engine` `v0.1.0-beta.2`
(see [turn3-display-strategy.md](turn3-display-strategy.md)).
