// Candidate data from lapis-extensions-official fixtures/steam/search (expected_search_*,
// expected_discover_bytag_1625), descriptions cut to the first sentence, artwork local.

import type { Candidate } from '../search-types';
import { artFor } from './discover-art';

export type Fixture = Omit<Candidate, 'inLibrary'>;

const c = (
  canonicalId: string, title: string, releaseYear: number | null, tags: string[],
  shortDescription: string | null,
): Fixture => ({ canonicalId, title, releaseYear, tags, shortDescription, artwork: artFor(canonicalId) });

const CELESTE: Fixture[] = [
  c("steam:504230", "Celeste", 2018, ["Pixel Graphics","Indie","Platformer","2D Platformer","Female Protagonist","Singleplayer","2D"], "Help Madeline survive her inner demons on her journey to the top of Celeste Mountain, in this super-tight platformer from the creators of TowerFall."),
  c("steam:1092840", "Celeste Soundtrack", 2019, ["Indie","Adventure","Action","2D Platformer"], "Relive the emotional highs and lows of Madeline's journey with Lena Raine's iconic, award-winning soundtrack."),
  c("steam:411401", "Celeste - Sora Extra Soundtrack", 2016, ["Action","Indie"], "Extra soundtrack for OrangeJuice's acclaimed shoot'em'up Sora."),
  c("steam:3779560", "Celeste Blue Wizard Luna", 2026, ["Adventure","Female Protagonist","RPG","Casual","Exploration","Story Rich","Anime","2D"], "Help Luna form a resistance to take down Princess Lucia the Black Witch and free the skyborne land of Jupiterno from her tyranny!"),
  c("steam:4140930", "Trombone Champ: Celeste Song Pack", 2025, ["Comedy","Funny","Casual","Cute","Singleplayer","Colorful"], "This DLC song pack brings 10 songs from the Celeste Original Soundtrack to Trombone Champ."),
  c("steam:4218420", "Trombone Champ: Unflattened - Celeste Song Pack", 2025, ["Casual","Comedy","Funny","Singleplayer"], "Toot to new heights with the Celeste soundtrack, now officially available in the world's most accurate, 100% serious rhythm game!"),
  c("steam:4632820", "Rift of the NecroDancer: Celeste Music Pack", 2026, ["Indie","Action","Arcade","Female Protagonist","RPG","Colorful"], "Keep the musical combat flowing with the Celeste Music Pack, featuring FIVE iconic tracks from the award-winning Lena Raine."),
  c("steam:1745210", "Timewell: Trail of Celestes", 2022, [], "Dive into an immersive space shooter adventure with Timewell: Trail of Celestes."),
];

const TERRARIA: Fixture[] = [
  c("steam:105600", "Terraria", 2011, ["Sandbox","Survival","Multiplayer","2D","Pixel Graphics","Adventure","Crafting","Building","Exploration"], "Dig, fight, explore, build!"),
  c("steam:409210", "Terraria: Official Soundtrack", 2015, ["Adventure","Action","RPG","Indie","Survival","Sandbox","2D","Multiplayer"], "The complete and definitive soundtrack for the hit Indie 2d Adventure-Sandbox game Terraria!"),
  c("steam:1323320", "Terraria: Otherworld Official Soundtrack", 2020, ["Adventure","Indie","RPG","Action"], "Featuring 26 epic songs intended for Terraria: Otherworld - composed by Jeff Broadbent & Jonathan van den Wijngaarden, and a special track by James Hannigan - the Terraria: Otherworld Official Soundtrack is a great addition to any Terrarian’s collection, giving a glimpse into what might have been."),
];

const PLATFORMERS_LIST: Fixture[] = [
  c("steam:216150", "MapleStory", 2012, ["2D Platformer","Free to Play","Character Customization","PvE","Multiplayer","Anime","Cute","Co-op","Multiple Endings"], "Join over 260 million players worldwide in MapleStory, the world’s biggest 2D MMORPG adventure!"),
  c("steam:1426210", "It Takes Two", 2021, ["Co-op","Multiplayer","Online Co-Op","Puzzle","Adventure","Story Rich","Action-Adventure"], "Embark on the craziest journey of your life in It Takes Two."),
  c("steam:1030300", "Hollow Knight: Silksong", 2025, ["Indie","2D","Singleplayer","Platformer","Exploration","Female Protagonist","Adventure"], "Discover a vast, haunted kingdom in Hollow Knight: Silksong!"),
  c("steam:4084710", "Rayman Legends Retold", 2026, ["Action-Adventure","Platformer","Co-op","2D Platformer","Colorful","Family Friendly","Adventure","Action"], "Embark on a bold reimagining of the beloved platformer, with new visuals and a retold story."),
  c("steam:4231820", "Castlevania: Belmont's Curse", 2026, ["Action","Female Protagonist","2D Platformer","Platformer","Action-Adventure","RPG","2D","Exploration"], "Crimson Curse —Will Your Fate Bloom in Despair or Salvation\nSet 23 years after Castlevania Dracula's Curse - follow Rose Belmont's journey in an all new 2D Action-Exploration title from KONAMI, Evil Empire and Motion Twin."),
  c("steam:367520", "Hollow Knight", 2017, ["Platformer","2D","Indie","Singleplayer","Exploration","Atmospheric","Adventure","Story Rich"], "Forge your own path in Hollow Knight!"),
  c("steam:291550", "Brawlhalla", 2017, ["Free to Play","Multiplayer","2D Platformer","Casual","Platformer","Controller","Co-op","Action"], "An epic platform fighter for up to 8 players online or local."),
  c("steam:996580", "Spyro™ Reignited Trilogy", 2019, ["Adventure","Family Friendly","Action","Singleplayer","Platformer","Colorful","Cute"], "Same sick burns, same smoldering attitude, now all scaled up in stunning HD, Spyro is back in the Spyro™ Reignited Trilogy!"),
  c("steam:2567870", "Chained Together", 2024, ["Co-op","Adventure","Platformer","Multiplayer","Casual","Online Co-Op","Funny","Simulation","Action-Adventure","Third Person"], "Climb up from the depths of Hell."),
  c("steam:268910", "Cuphead", 2017, ["Co-op","Platformer","2D","Multiplayer","Indie","Hand-drawn","Cartoony"], "Cuphead is a classic run and gun action game heavily focused on boss battles."),
  c("steam:588650", "Dead Cells", 2018, ["Adventure","Roguelike","Pixel Graphics","2D","Roguelite","Singleplayer","Platformer"], "Dead Cells is a roguelite, metroidvania inspired, action-platformer."),
  c("steam:504230", "Celeste", 2018, ["Pixel Graphics","Indie","Platformer","2D Platformer","Female Protagonist","Singleplayer","2D","Story Rich","Adventure"], "Help Madeline survive her inner demons on her journey to the top of Celeste Mountain, in this super-tight platformer from the creators of TowerFall."),
];

export const SEARCH_FIXTURES: Record<string, Fixture[]> = { celeste: CELESTE, terraria: TERRARIA };
export const PLATFORMERS: Fixture[] = PLATFORMERS_LIST;

export const ALL_KNOWN: Fixture[] = [
  ...new Map([...CELESTE, ...TERRARIA, ...PLATFORMERS].map((item) => [item.canonicalId, item])).values(),
];
