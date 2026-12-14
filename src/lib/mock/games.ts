import { deriveSetup } from '../setup-logic';
import type { DevicePlaytime, GameEntity, GameState } from '../types';
import emberVault from '../assets/covers/ember-vault.svg';
import saffronSkies from '../assets/covers/saffron-skies.svg';
import goldenRelay from '../assets/covers/golden-relay.svg';
import verdantHollow from '../assets/covers/verdant-hollow.svg';
import tidewake from '../assets/covers/tidewake.svg';
import frostlineSurvey from '../assets/covers/frostline-survey.svg';
import orchidProtocol from '../assets/covers/orchid-protocol.svg';
import neonCourier from '../assets/covers/neon-courier.svg';
import rosewireArena from '../assets/covers/rosewire-arena.svg';
import gravelAndAsh from '../assets/covers/gravel-and-ash.svg';
import celeste from '../assets/covers/celeste.svg';
import terraria from '../assets/covers/terraria.svg';

type Row = [
  id: string, title: string, developer: string, genre: string, cover: string,
  state: GameState, playtime: number, lastPlayed: string | null, gigabytes: number, description: string,
];

const rows: Row[] = [
  ['ember-vault', 'Ember Vault', 'Kiln & Co', 'Action RPG', emberVault, 'Installed', 2540, '2026-12-09T20:15:00Z', 38.2, 'Descend a furnace city and bargain with the things that keep it lit.'],
  ['saffron-skies', 'Saffron Skies', 'Paper Kite Works', 'Adventure', saffronSkies, 'Installed', 615, '2026-11-28T18:40:00Z', 12.4, 'Pilot a mail glider across desert towns that only meet by letter.'],
  ['golden-relay', 'Golden Relay', 'Halfstep Games', 'Puzzle', goldenRelay, 'Available', 0, null, 3.1, 'Route sunlight through a clockwork observatory before dusk.'],
  ['verdant-hollow', 'Verdant Hollow', 'Mossback Studio', 'Survival', verdantHollow, 'Running', 4890, '2026-12-12T09:02:00Z', 21.7, 'Rebuild a village inside a forest that rearranges itself nightly.'],
  ['tidewake', 'Tidewake', 'Saltline', 'Exploration', tidewake, 'Installed', 1320, '2026-12-01T22:05:00Z', 27.9, 'Chart drowned districts from a boat that remembers its old crew.'],
  ['frostline-survey', 'Frostline Survey', 'North Desk', 'Simulation', frostlineSurvey, 'Transferring', 45, '2026-10-17T12:00:00Z', 9.6, 'Run a polar weather station where every reading matters.'],
  ['orchid-protocol', 'Orchid Protocol', 'Quiet Signal', 'Stealth', orchidProtocol, 'Available', 180, '2026-08-02T16:30:00Z', 44.0, 'Infiltrate a greenhouse arcology one maintenance shift at a time.'],
  ['neon-courier', 'Neon Courier', 'Latchkey', 'Racing', neonCourier, 'Installed', 905, '2026-12-10T23:48:00Z', 16.3, 'Deliver contraband across a rain-slick ring road on two wheels.'],
  ['rosewire-arena', 'Rosewire Arena', 'Bright Fuse', 'Fighting', rosewireArena, 'Broken', 260, '2026-09-21T19:10:00Z', 31.5, 'Stage duels with puppet champions strung on living wire.'],
  ['gravel-and-ash', 'Gravel & Ash', 'Plain Stone', 'Tactics', gravelAndAsh, 'Staged', 1475, '2026-11-14T14:20:00Z', 7.8, 'Command a small company through a war drawn entirely in charcoal.'],
  // After the first ten, so the fixture roles below keep their places. Search finds these by id.
  ['celeste', 'Celeste', 'Maddy Makes Games', 'Platformer', celeste, 'Installed', 840, '2026-12-08T21:00:00Z', 1.2, 'Help Madeline survive her inner demons on her journey to the top of Celeste Mountain.'],
  ['terraria', 'Terraria', 'Re-Logic', 'Sandbox', terraria, 'Installed', 3100, '2026-12-05T19:30:00Z', 0.5, 'Dig, fight, explore, build!'],
];

/** Games that stand for a Steam title, so search can tell they are already in the library. */
const STEAM_IDS: Record<string, string> = { celeste: 'steam:504230', terraria: 'steam:105600' };

function devicesFor(minutes: number, lastPlayed: string | null): Record<string, DevicePlaytime> {
  if (!minutes) return {};
  return { preview: { seconds: minutes * 60, sessions: 1, firstPlayed: lastPlayed, lastPlayed } };
}

export function mockGames(): GameEntity[] {
  return rows.map(
    ([id, title, developer, genre, cover, state, minutes, lastPlayed, gigabytes, description]) => {
      const game: GameEntity = {
      id,
      canonicalId: STEAM_IDS[id] ?? `local:${id}`,
      title,
      state,
      stateDetail: state === 'Broken' ? 'Its files do not match their hash.' : null,
      installDir: state === 'Available' || state === 'Transferring' ? null : `C:\\Games\\${title}`,
      installOrigin: 'Transfer',
      installSizeBytes: Math.round(gigabytes * 1e9),
      metadata: { description, shortDescription: null, developers: [developer], genres: [genre] },
      artwork: { images: [{ kind: 'Poster', localPath: null, remoteUrl: cover, sortOrder: 0 }] },
      overlay: { layers: [] },
      playtime: { devices: devicesFor(minutes, lastPlayed) },
      capabilities: {
        canPlay: state === 'Installed',
        canUninstall: ['Installed', 'Running', 'Suspended', 'Broken', 'Staged'].includes(state),
        canConfigureOverlay: state === 'Installed',
        setup: 'notInstalled',
      },
      };
      game.capabilities.setup = deriveSetup(game);
      return game;
    },
  );
}

/** What the preview's games are, by their place in the library (dumps keep the same order). */
export type FixtureRole = 'denuvo' | 'adopted' | 'multiplayer' | 'noDll' | 'plain';

export function fixtureRole(index: number): FixtureRole {
  return (
    ({ 8: 'denuvo', 1: 'adopted', 4: 'noDll', 7: 'multiplayer' } as Record<number, FixtureRole>)[index] ??
    'plain'
  );
}

/** Gives the games the traits the launch pipeline's flows need. Safe to run once per load. */
export function applyFixtures(games: GameEntity[]): void {
  games.forEach((game, index) => {
    const role = fixtureRole(index);
    if (role === 'denuvo') {
      game.metadata.protection = { drm: ['Denuvo'], antiCheat: [], notice: null, requiresThirdPartyAccount: false };
    }
    if (game.id === 'ember-vault') {
      game.actions = [{ name: 'Play', isPrimary: true, executable: 'EmberVault.exe' }];
    }
    if (role === 'multiplayer') {
      game.metadata.multiplayerModes = [{ mode: 'Online' }];
    }
    if (role === 'adopted') {
      game.installOrigin = 'Adopted';
      if (!game.canonicalId.startsWith('steam:')) game.canonicalId = 'local:saffron-skies';
    } else if (index < 10 && game.canonicalId.startsWith('local:')) {
      game.canonicalId = `steam:${1000000 + index * 17}`;
    }
  });
}
