import { convertFileSrc } from '@tauri-apps/api/core';
import type { GameEntity } from '../types';
import { gameWithUrls } from '../wire-map';

export const assetUrl = (path: string): string => convertFileSrc(path);

/** The engine hands over absolute files (Rust resolves them); the window needs URLs. */
export const withUrls = (game: GameEntity): GameEntity => gameWithUrls(game, assetUrl);
