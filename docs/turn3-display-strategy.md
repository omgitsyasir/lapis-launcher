# Turn 3: real-data display strategy

Planned against `mock_dumps/` (12 games, ~151 MB, gitignored) and `lapis-engine v0.1.0-beta.1`.
Engine gaps are in [lapis-core-beta2.md](lapis-core-beta2.md).

## What the dumps hold

| Data | Where | Notes |
| :--- | :--- | :--- |
| Cover, hero, logo, header, icon | `assets/library/` | All 12 games, stable file names. Covers 600x900. |
| Hashed vs legacy art | `02` `library_assets_full` | `<sha>/library_capsule.jpg` vs `library_600x900.jpg`. Local names are normalised, so the UI never sees the difference. |
| `logo_position` | `02` `library_assets` | All 12: `BottomLeft` 6, `CenterCenter` 3, `BottomCenter` 3. Values are strings. |
| Launch options | `03` | 1 to ~24 per game. Beta, DLC-gated and other-OS entries are mixed in; `type` is unreliable. |
| Build id | `04` `branches.public.buildid` | All 12. |
| Save rules | `05` | Empty for Terraria, BG3, Control. Patterns, `recursive`, `{64BitSteamID}`, per-OS overrides elsewhere. |
| Screenshots | `assets/screenshots/` | `ss_N_thumb.jpg` + `ss_N_full.jpg`. |
| Trailers | `11` | Local thumbnail and remote HLS/DASH only. **No local video, mp4 or webm.** |
| DLC | `10` | Header and text often missing (ELDEN RING 6 of 9, Portal 2 6 of 7). One-item lists are a bare object (Hades). |
| Achievements | `08` | Icons, gray icons, `globalPercent`, `rarityTier`. Hidden ones have **no description**. No unlock state. 5 Hollow Knight gray icons are missing. |
| Reviews | `02` `review_score`, `review_percentage`, `metacritic_score` | **No `09_reviews_summary.json` exists** in any folder, so there are no review counts. |
| Tags | `02` `store_tags` | Numeric ids only, no names. Not displayable yet. |

## Library grid and adaptive theme

- Cover is `cover_600x900.jpg` at 2:3 (today's `Cover` is 3:4 and would crop). `loading="lazy"`.
  Fallback: header image, then the text placeholder.
- The seed keeps coming from the cover (48x48 `oklch` histogram). Art tints surfaces and, by
  default, the accent. Greyscale art yields no seed and the preset stays.
- **Accent-swatch bug** (from reading the code, not reproduced): `theme.svelte.ts` picks
  `art ?? accentOverride ?? preset.accent`, so artwork beats the user's swatch. The preview
  mock always has a running game, and adapt-to-artwork is on by default, so art is always
  present and no swatch ever shows. Fix: `accentOverride ?? art ?? preset.accent`. Surfaces
  still follow art. "Preset default" becomes "Automatic". Selection compares hue and chroma.
  This also needs the DESIGN.md sentence on adaptive colour to say the swatch wins.

## Game detail

1. **Hero band** (aspect 1920:620, min height 14rem): hero image, then the logo in a box of
   `width_pct` x `height_pct` of the band, pinned per `pinned_position`, `object-fit: contain`,
   inset by 1.25rem. No position: bottom-left, 40% x 50%. No logo: the title as text. No hero:
   today's blurred cover. The `h1` always exists (visually hidden when the logo shows).
   Logos are mostly light, so the shade behind them is a dark token in every preset.
2. **Action bar** below the band: Play/Stop/Resume, launch profile select, status pill, review
   badge, Metacritic, playtime, last played, size.
3. **Tabs** (buttons with tab roles). A tab with no data is not shown.

| Tab | Content |
| :--- | :--- |
| Overview | Short description, About as plain text, developers, publishers, release date, genres, features (store categories), controller and Deck support, build id. |
| Achievements | Count and progress bar, All / Unlocked / Locked, sort by rarity, tier pill, percent. |
| Media | Screenshot grid with a keyboard lightbox; trailer thumbnails. |
| DLC | Cards with header art; entries without art or text as compact rows. |
| Saves & Launch | Existing SavePanel, save rules in readable form, launch profiles with arguments. |

- **Review badge:** score 9..1 maps to Overwhelmingly Positive .. Overwhelmingly Negative,
  with the percentage. No score: no badge.
- **Achievement rules:** unlocked shows the colour icon, locked the gray one (or CSS grayscale
  if missing). A locked hidden one reads "Hidden achievement" until revealed; if it has no
  description, say the store does not publish it. Tiers as dumped: common >= 40%, uncommon
  15-40, rare 5-15, ultra rare <= 5. Tiers use text and existing pill tones, no new colours.
- **Unlock state is not in the data.** Preview generates a stable sample, labelled "Sample
  progress". Live shows definitions with no progress bar and no locked/unlocked filter.
- **Trailers:** local file if present; else HLS on click when `canPlayType` allows it; else a
  "cannot play here" note. No autoplay, no request before the click, no new player dependency
  (hls.js can be decided later).
- **Descriptions:** never `{@html}` store text. Strip tags, decode entities, in the normaliser.
- **Launch profiles:** hide beta-branch and other-OS entries; DLC-gated ones show disabled with
  "Requires DLC"; drop duplicates; primary is the first remaining in dump order (not `type`,
  which would pick Hades' 32-bit build). Names must be unique.

## Preview and live

One normalised shape, `GameDetails`, feeds both.

- **Preview** (`pnpm dev`): a serve-only Vite plugin reads `mock_dumps/`, normalises it and
  serves JSON and assets under `/__dumps/`. Same origin, so colour extraction works. No dumps
  (fresh clone, built bundle): today's 10 invented games. Nothing from Steam ever enters
  `dist/`. `?mock=empty` and `?mock=sample` force those sets.
- **Live** (Tauri): everything comes from engine data. `list_games`/`get_game` return the
  engine's artwork with paths made absolute under `engine.media_root()`, and `game_details`
  maps the game, its DLC and its achievements to `GameDetails`. `convertFileSrc` turns paths
  into URLs through the asset protocol, scoped to the media root only. No artwork: text
  placeholder cover.
- Canvas extraction on asset URLs needs `crossOrigin = 'anonymous'`, or it fails silently and
  live mode loses adaptive colour.
- `pnpm dumps:export <out_dir>` writes `steam_<appid>/details.json` plus assets from the
  dumps; `seed_demo ... steam:<appid> <title> --details <that folder>` puts them into an
  engine through its own calls, so live mode is testable without `lapis-meta-steam`.

## General settings (proposal; DESIGN.md does not define them)

Start page (All Games / Recent / Installed), open the activity drawer at startup, show hidden
achievements, allow online trailers. Stored in `localStorage` (`lapis.prefs.v1`). The other
empty settings sections stay as they are.
