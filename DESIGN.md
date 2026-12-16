# Lapis Launcher — Design System (`DESIGN.md`)

## Philosophy
Combine **GOG Galaxy's library structure** (clear left-rail grouping, crisp box-art grid, atmospheric game detail headers) with **Limusic's adaptive, token-driven styling** (dynamic artwork tinting, 1px hairline borders, readable line icons, granular appearance controls with a live mini-preview).

## 1. Token Architecture (Zero Hardcoded Colors)
Components NEVER use raw hex/rgb values. Every color, radius, and font flows from `src/lib/styles/tokens.css`:
- **Dynamic Seed:** `--seed-h` (hue), `--seed-c` (chroma). Surfaces and borders derive automatically using `oklch()` / `color-mix()` so switching themes or game artwork transitions smoothly (`300ms ease`) without breaking text contrast.
- **Surfaces:** `--bg-canvas` (deepest), `--bg-rail` (sidebar), `--bg-surface` (cards/panels), `--bg-elevated` (modals/popovers), `--bg-hover`, `--bg-active`.
- **Borders:** `--border-subtle` (1px crisp hairline), `--border-strong` (focused/selected).
- **Accent:** `--accent` (primary buttons, active indicators, progress bars), `--accent-soft` (tinted pill/badge fills), `--accent-fg` (high-contrast text on `--accent`).
- **Semantic Statuses (fixed, never overridden by artwork tint):**
  - `--status-installed`: Emerald (`#22C55E`)
  - `--status-running`: Lapis Cobalt (`#4F7CFF`)
  - `--status-warn`: Amber (`#F59E0B`) — paused, queued, save conflict notice
  - `--status-error`: Rose (`#EF4444`) — broken, failed, protected overlay block
- **Geometry & Scale:** `--radius-base` (user slider `0px–16px`, default `8px`; cards use `var(--radius-base)`, pills use `999px`, inputs use `calc(var(--radius-base) * 0.75)`), `--ui-scale` (`80%–130%`, default `100%`).

## 2. Theme Presets & Adaptive Color
- **Presets:** `Lapis OLED` (default: near-black OLED surfaces, ambient lapis/indigo radial glow behind the content top, crisp accent), `Lapis Navy` (deep slate + cobalt, the v0.1.0 default), `AMOLED` (pure `#000000` canvas, `#0B0B0D` cards), `Catppuccin`, `Tokyo Night` (dark), `Lapis Light` and `Breeze` (light). The ambient layer is token-driven (`--ambient-mix` per preset, 0 = flat).
- **Adapt Colors to Artwork (toggle):** Extracts a dominant vibrant seed from the currently selected game's cover art and updates `--seed-h` / `--seed-c` across canvas, rail, and borders. The accent follows the artwork only while the accent swatch is Automatic; a picked swatch wins over it. Turning the toggle off reverts cleanly to the chosen preset + primary accent override.
- **Artwork background:** the open game's art also paints a full-window layer (`--art-layer`, drawn in `App.svelte` over the canvas, under the content): two radial gradients from its two main hues (`dominantSeeds`; one-hue art gets a hue shift for the second) plus a soft glow. `--art-h1/-c1/-h2/-c2/-on` are `@property`-registered, so switching games crossfades over `--motion-slow` (instant under reduced motion); `--art-on` goes to 0 on the library, with the toggle off, or with greyscale art, and the preset's `--ambient-layer` fades back in. `--art-mix` (per preset, lower for light ones with a lighter `--l-art`) caps the strength so text stays readable. Neutral-surface presets (Lapis OLED) keep their surfaces, but the layer still paints. Status chips and `--tone-*` never take the art's colour.
- **Light, Dark or System:** each preset belongs to a scheme (`dark` or `light`). The three-way switch in Appearance picks the scheme; System follows `prefers-color-scheme` and flips live (`theme/scheme.ts`). The launcher remembers one theme per scheme (`darkPreset`, `lightPreset`), and the theme chips list only the themes of the scheme in force. Settings saved before schemes existed move their one preset to its scheme's slot.
- **Match my other devices:** appearance is written to the host settings store (`HostSettingsApi`, keys `appearance.*`) while the toggle is on, and read back when it is turned on. The live adapter refuses with `lapis.needsCore` until core has a synced store; the row then shows "Needs sync" and the toggle stays off.
- **Wallpaper Palette (future Linux hook):** Reserved slot in the theme store for Matugen / pywal / wallust palettes.

## 3. Typography & Icons
- **Fonts:** Bundled locally (offline-first, zero external CDN calls).
  - `--font-ui`: Interface body font (default: `Inter` or `Oxanium`, swappable in Appearance settings).
  - `--font-heading`: Page/section titles (default: `IBM Plex Sans`, swappable).
  - `--font-mono`: `JetBrains Mono` strictly for download speeds, playtime, hashes, paths, and version tags (`font-variant-numeric: tabular-nums` required on all ticking numbers).
- **Icons:** `lucide-svelte` only, consistent `1.5px` stroke width, `16px` in rails/buttons, `18px` in section headers.

## 4. Layout Shell
- **Slim Left Rail (`220px`):**
  - The rail is translucent (`--bg-rail` at 72% with a blur) so the full-window artwork shows behind it. Header: the gem alone (`lapis-gem.svg`, `lapis.svg` without its rounded square) + "Lapis" + compact quick toggles (Fullscreen/Controller mode, Theme quick-toggle). Section labels are small uppercase (LIBRARY, TOOLS); count pills are neutral, accent-tinted on the selected item.
  - **Library:** `Search` (Ctrl+K), `Recent`, `Library` (count badge), `Installed` (count badge), `Transfers` (active count badge). Active item = shaded rounded background + 3px accent bar on the left edge.
  - **Tools:** `Saves & Profiles`, `Stats` (playtime heatmap), `Extensions`.
  - **Footer (`RailFooter`):** `Settings` button (opens modal, `/` focuses settings search), then a status line from `rail-status.ts`: device name and sync ("Desktop · 3 devices synced"; live reads "sync off" until sync exists).
- **Main Canvas:** Top bar, light with no background (back/forward, search with a `Ctrl K` hint, filter/sort, hidden toggle, sync-now (disabled with a title until sync exists), drawer toggle) + active view (Library box-art grid, Game Detail hero with optional blurred cover tint, or Stats view).
- **Right Contextual Drawer (collapsible, tabbed):** `Transfers` | `Saves` | `Logs` — lets the user monitor activity without leaving the library.
- **Settings Modal:** a sidebar and one scrolling page. The sidebar has the "Settings" title, a search with a `/` key hint (it filters by label and keywords and hides empty groups), grouped items (App: General, Appearance, Identity; Games: Play, Library, Saves, Processor, Scripts; Connections: Discord, P2P, Extensions, Downloads; then Data & storage and About), each with an icon (Discord uses its brand mark), the selected item shaded, and the app version at the bottom. The section list is data in `settings-sections.ts`. Each page has a header (title, one-line subtitle, close button) over a divider, then `SettingsSection` blocks of `SettingsRow`s. A preview column (~400px, 25rem) shows only on Appearance (a live mini-launcher) and Discord (the profile card); every other page uses the full width. Changing page fades and slides the content 8px, and the dialog opens from 0.98 scale with its backdrop fading in (motion tokens; none under reduced motion).
- **Game page header:** a rounded hero (clamp(260px, 38vh, 420px)) whose bottom and left edges fade to the canvas, with the logo or title and the developer bottom-left; it zooms to 1.03 once after load and drifts while the page scrolls (the only parallax). One main button (Play, or Install plus "Add from disk"; Launching… sweeps across it), then `StatusChip`s (Installed or Not installed with size, the cloud state from `cloudState()` in `cloud-status.ts`, Steam emulator) and the Played / Last played / On disk stats. Tabs carry icons and counts over a full-width divider with one underline that slides to the selected tab. Content below the hero stops at 77.5rem, Saves & Launch at 55rem. Cloud sync has no live data yet, so the chip reads "Cloud saves off" unless there is a conflict; preview data samples the other states. Library cards show a compact cloud chip except when off. No motion under reduced motion.
- **Saves & Launch tab:** two `SettingsSection`s, SAVES (snapshots with coverage and history, save locations, emulator saves, the store's save list) and LAUNCHING (launch actions, Steam emulator, Processor, the store's launch profiles). Each setting is a `SettingsRow` (icon, bold label, one sentence, control); the list editors (actions, rules) sit in the same card under their row, divided by hairlines. Toggles and pickers (Processor, emulator bind) apply at once. Launch actions and save rules are drafts: each editor registers a part with the tab's `TabDrafts` (`tab-drafts.svelte.ts`: `dirty`, `blocked`, `save()` returning false when refused, `discard()`), and the tab shows one `SaveBar` while any part is dirty. Save runs the dirty parts in order and stops at the first refusal, so that problem (a `ProblemRow` on its row or list, code behind Details) stays with the bar; Discard resets them all. Leaving the tab or the game keeps the drafts (`keptDrafts`, per game, this session) and the bar is back on return; there is no confirm dialog. Errors are `ProblemRow`s with a fix button where one exists (Update, Try again, Open Extensions); no engine code shows in the main text. The embedded editors in the Edit dialog keep the old card look and are saved by the dialog.
- **Game page Overview:** two columns inside the 1240px width (one column when the overview itself is under 52rem). Left: About (store text fills gaps in the engine's, a strip of up to four screenshots opening the lightbox, "+N" on the last; trailers live on the Media tab) and Recent activity (`activity-logic.ts`: newest first, at most six, from save history, cloud sync and last played, with the device name when known; "Nothing yet." when empty; unlock times are not in the data, so unlocks are not listed). Right, "At a glance" (`glance-logic.ts`): `IconTile`s for achievements (with bar), cloud saves, controller, Steam Deck, multiplayer and rich presence, each hidden without data; one "Lapis compatibility" row whose "Details" disclosure holds the emulator route, Steamworks SDK, feature rows, Processor and protection notices; a two-column list of developer, publisher, released, build, reviews and Metacritic (rows without a value are hidden, never "—"); the first four genres and features as pills with a "+N" that expands; Store page, Website and Wiki buttons. Achievement bars (`ProgressBar`, tile and Achievements tab) fill from zero with `scaleX` the first time each appears in a session.
- **Discord page and Edit Game > Discord:** one `SettingsSection` per group in `GROUPS` order (VISIBILITY, HIDE AUTOMATICALLY, RULES, CARD, STATUS TEXT, IMAGES & TIMER, NAME, OUTSIDE GAMES), each row with an icon from `option-icons.ts`; a group with no option for the mode is not shown. RULES is an empty state with "Add rule" until a rule exists. Per-game rows keep Default / Customise / Reset to default. The profile card fills the ~400px preview column.

## 5. Dual-Mode Input (Desktop + Controller/Handheld)
- Every interactive control has a distinct `:focus-visible` ring (`2px solid var(--accent)` + soft outer glow) separate from mouse `:hover`.
- All clickable items use semantic `<button>` / `<a>` elements with clean keyboard tab/arrow navigation so gamepad/spatial navigation layers cleanly on top.

## 6. Six Core Primitives (`src/lib/components/ui/`)
All screens compose these shared primitives rather than ad-hoc markup:
`Card`, `Button`, `Pill`, `Toggle`, `SidebarItem`, `SettingsRow`.

### Shared patterns (`src/lib/components/patterns/`)
Compositions of the six primitives; screens use them instead of ad-hoc markup.
- `Dialog`: the one modal shell (native `<dialog>`; `show()`/`close()`, restores focus to the opener). Size steps `sm` 26rem, `md` 34rem, `lg` 42rem; padding `--space-5`; scrolls past 85vh; optional `lede` under the title.
- `Notice`: `tone` error | warn | info, optionally with an engine error rendered as `message (code)`; error is `role="alert"`, others `role="status"`. `boxed` draws a bordered panel.
- `EmptyState`: empty and loading lines, `.muted`. Wording: sentence case, ends with a full stop.
- `SectionHeader`: title (h2/h3), optional description, and an actions slot.
- `SettingsSection`: small uppercase label (optional description) over a rounded `Card`; `SettingsRow`s inside get hairline dividers between them, none after the last. `SettingsRow` (primitive) takes an optional `icon` (square tile), title, one-sentence description and the control; outside a section it keeps its own bottom hairline (`divided`, default true).
- `StatusChip`: `tone` installed | neutral | syncing | warn | emulator | error, icon plus text, tinted background and border; `compact` is icon-only for library cards; `onclick` makes it a `<button>`. Syncing spins; a change of tone pulses (into installed) or shakes (into warn) once.
- `IconTile`: coloured icon square (`tone` amber..pink), value, label, optional `progress` 0..1 bar (a `ProgressBar`; `fillKey` makes it fill from zero the first time it appears), for "At a glance".
- `ProgressBar`: thin `scaleX` bar in `--tone` (accent by default); with a `fillKey` it animates from zero once per key per session, never under reduced motion.
- `SaveBar`: springs up inside its positioned container when `dirty`; "You have unsaved changes", Discard (ghost), Save (primary), `busy`. Escape never discards.
- `ProblemRow`: warning row with one friendly sentence and an optional fix button; the engine code sits behind a "Details" disclosure only.
- `BrandIcon`: monochrome brand mark from `assets/brands/` drawn in `currentColor` (lucide has no brands); `size` like lucide.
- `Skeleton`: shaded loading block (`width`, `height`, `radius`, or `text`) with a sheen that runs only while it is rendered.
- Tone tokens: `--tone-amber|green|blue|teal|violet|pink`, fixed (never tinted by artwork); light presets lower `--l-tone` to stay readable. `--text-label` and `--label-tracking` size the uppercase section labels.
- Motion tokens: `--motion-fast` 120ms, `--motion-base` 200ms, `--motion-slow` 750ms, `--motion-spin`, and `--ease-standard`, `--ease-out`, `--ease-spring` (slight overshoot). Animate only `transform` and `opacity`; nothing loops while idle; `prefers-reduced-motion` zeroes the durations and stops animations (`base.css`). `.pop` is a scale-pop utility for picked swatches and chips.
- Library motion: cards lift 0.2rem on hover or keyboard focus with an accent glow (an opacity-faded pseudo-element) and a Play button that fades in over the cover; the grid enters once per view, filter or sort (`stagger.ts`: the first 12 cards rise in `--motion-fast` quarter steps, never on scroll or refresh); covers show a `Skeleton` until they load. Nothing moves under reduced motion.
- Tokens and utilities: spacing `--space-1`..`--space-6`, text `--text-xs`/`--text-sm`; `.hint` (small muted help text) and `.list-row` (hairline-separated row) in `base.css`. Checkbox and radio inputs use the accent colour.
- Data & storage page (`StoragePanel`): total and multi-colour bar (one `--tone-*` per category) over a breakdown of `StorageRow`s; clear actions confirm with `Dialog`; without core sizes it shows "Size unknown" and hides them.
- Footer order: Cancel (`ghost`) first, secondary actions next, the single `primary` action last.
- Breadcrumbs use `›` ("Settings › Identity").

## 7. Browser-First Preview Adapter (`src/lib/api.ts`)
- Detects Tauri runtime (`'__TAURI_INTERNALS__' in window`).
- Inside Tauri: calls Rust `invoke()` commands.
- In a standard browser (`pnpm dev` / Claude Code Browser side panel): returns rich mock data (8+ sample games with local generated cover art so adaptive color extraction works live in the browser, mock active transfer, mock save snapshots, mock playtime heatmap data).