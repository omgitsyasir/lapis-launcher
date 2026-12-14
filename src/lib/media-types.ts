// What the detail view shows of a game. One shape feeds the preview (from mock_dumps/) and
// live mode (built in Rust from the engine's artwork, metadata, DLC and achievements).
// Asset fields hold file paths and loadable URLs once an adapter returns them.

export type LogoPin = 'BottomLeft' | 'BottomCenter' | 'CenterCenter' | 'UpperCenter' | 'UpperLeft';

export interface LogoPosition {
  pinned: LogoPin;
  widthPct: number;
  heightPct: number;
}

export interface GameArt {
  cover: string | null;
  header: string | null;
  hero: string | null;
  logo: string | null;
  icon: string | null;
  logoPosition: LogoPosition | null;
}

export interface Screenshot {
  thumb: string;
  full: string;
}

export interface Trailer {
  name: string;
  poster: string | null;
  webm: string | null;
  mp4: string | null;
  /** Remote HLS stream; only used when online trailers are on. */
  hls: string | null;
}

/** A trailer as the Rust side (and the dump files) still send it. */
export interface WireTrailer {
  name: string;
  thumbnail: string | null;
  video: string | null;
  hlsUrl: string | null;
}

export function trailerFromWire(t: WireTrailer): Trailer {
  const mp4 = t.video !== null && /\.mp4$/i.test(t.video);
  return {
    name: t.name,
    poster: t.thumbnail,
    webm: mp4 ? null : t.video,
    mp4: mp4 ? t.video : null,
    hls: t.hlsUrl,
  };
}

export interface Dlc {
  appId: number;
  name: string;
  description: string | null;
  releaseDate: string | null;
  header: string | null;
}

export type AchievementTier = 'common' | 'uncommon' | 'rare' | 'ultra_rare';

export interface Achievement {
  id: string;
  name: string;
  description: string | null;
  hidden: boolean;
  percent: number | null;
  tier: AchievementTier | null;
  icon: string | null;
  iconGray: string | null;
  unlocked: boolean;
}

export interface LaunchProfile {
  name: string;
  executable: string;
  arguments: string | null;
  requiresDlc: boolean;
}

export interface SaveRule {
  location: string;
  pattern: string;
  recursive: boolean;
  platforms: string | null;
  overrides: { os: string; location: string }[];
}

export interface GameDetails {
  canonicalId: string;
  art: GameArt;
  shortDescription: string | null;
  about: string | null;
  developers: string[];
  publishers: string[];
  releaseDate: string | null;
  website?: string | null;
  genres: string[];
  features: string[];
  controllerSupport: 'full' | 'partial' | null;
  deck: 'verified' | 'playable' | 'unsupported' | null;
  buildId: string | null;
  review: { score: number; percent: number | null } | null;
  metacritic: number | null;
  screenshots: Screenshot[];
  trailers: Trailer[];
  dlc: Dlc[];
  achievements: Achievement[];
  /** Whether `unlocked` is the player's, made up for the preview, or not known. */
  progress: 'known' | 'sample' | 'unknown';
  launchProfiles: LaunchProfile[];
  saveRules: SaveRule[];
}

/** The same details with every asset path passed through `map`. */
export function mapAssets(details: GameDetails, map: (path: string) => string): GameDetails {
  const at = (path: string | null) => (path ? map(path) : null);
  const { art } = details;
  return {
    ...details,
    art: {
      ...art,
      cover: at(art.cover),
      header: at(art.header),
      hero: at(art.hero),
      logo: at(art.logo),
      icon: at(art.icon),
    },
    screenshots: details.screenshots.map((s) => ({ thumb: map(s.thumb), full: map(s.full) })),
    trailers: details.trailers.map((t) => ({
      ...t,
      poster: at(t.poster),
      webm: at(t.webm),
      mp4: at(t.mp4),
    })),
    dlc: details.dlc.map((item) => ({ ...item, header: at(item.header) })),
    achievements: details.achievements.map((item) => ({
      ...item,
      icon: at(item.icon),
      iconGray: at(item.iconGray),
    })),
  };
}
