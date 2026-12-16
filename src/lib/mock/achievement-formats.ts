// The built-in achievement file formats, as lapis-core's parsers report them (a10df95,
// crates/lapis-saves/src/achievements), in the engine's order.

import type { AchievementFormat } from '../achievement-types';

export const ACHIEVEMENT_FORMATS: AchievementFormat[] = [
  {
    id: 'gse',
    displayName: 'Goldberg / GSE',
    defaultPaths: [
      '%APPDATA%/GSE Saves/*/achievements.json',
      '%APPDATA%/Goldberg SteamEmu Saves/*/achievements.json',
      '{InstallDir}/steam_settings/saves/*/achievements.json',
    ],
  },
  {
    id: 'codex',
    displayName: 'CODEX',
    defaultPaths: [
      '%PUBLIC%/Documents/Steam/CODEX/*/achievements.ini',
      '%APPDATA%/Steam/CODEX/*/achievements.ini',
    ],
  },
  {
    id: 'rune',
    displayName: 'RUNE',
    defaultPaths: ['%PUBLIC%/Documents/Steam/RUNE/*/achievements.ini'],
  },
  {
    id: 'onlineFix',
    displayName: 'OnlineFix',
    defaultPaths: ['%PUBLIC%/Documents/OnlineFix/*/Stats/Achievements.ini'],
  },
  {
    id: 'ali213',
    displayName: 'ALI213 (ini)',
    defaultPaths: ['{InstallDir}/Profile/*/Stats/Achievements.ini'],
  },
];
