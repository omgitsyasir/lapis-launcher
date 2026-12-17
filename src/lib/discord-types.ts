// Discord presence settings (ROADMAP P8). The defaults live in the `lapis-discord` extension's
// config; a game may override any key (`DiscordOverrides`). Pure types: no Svelte or Tauri.

export type PrivacyLevel = 'full' | 'gameOnly' | 'generic' | 'off';
export type RuleKind = 'tag' | 'collection';
export type MemberSource = 'name' | 'appName' | 'line1' | 'line2';
export type LinePreset = 'title' | 'status' | 'achievements' | 'playtime' | 'none' | 'custom';
export type SteamFields = 'none' | 'status' | 'keys';
export type UnresolvedPolicy = 'hide' | 'fallback' | 'raw';
export type TimerMode = 'session' | 'none' | 'total';
export type LargeImage = 'cover' | 'hero' | 'icon' | 'logo';
export type SmallImage = 'lapis' | 'platform' | 'device' | 'none';
export type Clickable = 'off' | 'title' | 'line2' | 'art';
export type ButtonKind = 'none' | 'store' | 'website' | 'pcgamingwiki' | 'custom';
export type NameMode = 'game' | 'lapis';

export interface PrivacyRule {
  kind: RuleKind;
  value: string;
  privacy: PrivacyLevel;
}

export interface TextLine {
  preset: LinePreset;
  /** Used when `preset` is `custom`. */
  template: string;
}

export interface ButtonChoice {
  kind: ButtonKind;
  /** Only for `custom`. */
  label?: string;
  /** Only for `custom`. */
  url?: string;
}

export interface DiscordSettings {
  // Visibility
  enabled: boolean;
  privacy: PrivacyLevel;
  rules: PrivacyRule[];
  hideAdult: boolean;
  hideUnfocused: boolean;
  /** Hide after this many idle minutes; `null` never. */
  idleHideMinutes: number | null;
  // Text
  memberList: MemberSource;
  line1: TextLine;
  line2: TextLine;
  steamFields: SteamFields;
  steamKeys: string[];
  unresolved: UnresolvedPolicy;
  fallbackText: string;
  /** Show an unlocked achievement for this many seconds; `null` never. */
  achievementFlashSeconds: number | null;
  party: boolean;
  // Timer
  timer: TimerMode;
  // Images
  largeImage: LargeImage;
  smallImage: SmallImage;
  smallImageText: string;
  /** Hover text of the large image; tokens work. */
  largeImageText: string;
  clickable: Clickable;
  // Buttons (at most two, only others see them)
  buttons: [ButtonChoice, ButtonChoice];
  // Name
  name: NameMode;
  /** A Discord application id of this game's own: empty or 17 to 20 digits. Per game only,
   *  never written to the defaults; empty uses Lapis's. */
  applicationId: string;
  // Outside games (defaults only)
  browsing: boolean;
}

export type DiscordKey = keyof DiscordSettings;

/** A game's overrides: an absent key inherits the default. */
export type DiscordOverrides = Partial<DiscordSettings>;

/** The game the preview and the rules are worked out for. */
export interface DiscordSample {
  title: string;
  tags: string[];
  collections: string[];
  coverUrl: string | null;
  heroUrl: string | null;
  iconUrl: string | null;
  logoUrl: string | null;
  storeUrl: string | null;
  websiteUrl: string | null;
  pcgwUrl: string | null;
  platform: string;
  device: string;
  playtimeMinutes: number;
  sessionSeconds: number;
  achievements: { unlocked: number; total: number };
  /** The game's own status text (a Steam rich presence `status`); `null` when it has none. */
  status: string | null;
  /** Other rich presence fields; a value starting with `#` is an unlocalised token. */
  steamFields: Record<string, string>;
  party: { size: number; max: number } | null;
}

export interface PreviewImage {
  kind: LargeImage | SmallImage;
  url: string | null;
  text: string;
}

export interface PreviewButton {
  label: string;
  url: string;
}

export interface PreviewModel {
  /** Why nothing is shown; `null` when the presence is visible. */
  hidden: string | null;
  /** The name Discord shows after "Playing". */
  name: string;
  /** The profile card's header, "Playing Hades" or "Playing a game". */
  headline: string;
  /** The member-list line. */
  memberLine: string;
  line1: string | null;
  line2: string | null;
  timer: string | null;
  largeImage: PreviewImage;
  smallImage: PreviewImage | null;
  buttons: PreviewButton[];
  party: string | null;
  clickable: Clickable;
}

/** What the option rows read and change: the defaults, or one game's settings on top of them. */
export interface DiscordForm {
  mode: 'defaults' | 'game';
  /** What applies: the defaults, or for a game its overrides on top of them. */
  settings: DiscordSettings;
  defaults: DiscordSettings;
  overrides: DiscordOverrides;
  /** Tags and collections the library knows, as suggestions. */
  tags: string[];
  collections: string[];
  set<K extends DiscordKey>(key: K, value: DiscordSettings[K]): void;
  reset(key: DiscordKey): void;
}

/** What `lapis-discord` says about itself (`status`, and `statusChanged` without `extension`). */
export interface DiscordStatus {
  discord: 'connected' | 'disconnected';
  /** Whether a presence is on Discord now. */
  showing: boolean;
  problem?: { code: string; message: string };
  /** `notRunning` or `notInstalled` when the extension could not be asked. */
  extension: 'running' | 'notRunning' | 'notInstalled';
}

export interface DiscordStatusApi {
  /** Asks `lapis-discord` for its status; a missing or stopped extension is a state, not an error. */
  discordStatus(): Promise<DiscordStatus>;
}

/** A table of token texts in one language (`PresenceTableDto` of core). */
export interface PresenceTableDto {
  language: string;
  tokens: Record<string, string>;
}

/** What a metadata provider has for showing a game in a status line (`PresenceTextDto` of
 *  core, since 0.1.0-beta.10). Untrusted display text: show it as plain text only. */
export interface PresenceTextDto {
  provider: string;
  /** `steam-rich-presence` is the one format `lapis-discord` reads. */
  format: string;
  language: string;
  tokens: Record<string, string>;
  fallback?: PresenceTableDto;
  fetchedAtMs: number;
  maxAgeSeconds: number;
}

export interface DiscordPresenceApi {
  /** The token texts of a game in a language (a BCP 47 tag); `null` when no provider has any. */
  presenceText(gameId: string, language: string): Promise<PresenceTextDto | null>;
}
