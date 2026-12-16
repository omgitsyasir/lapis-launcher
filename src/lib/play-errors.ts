// Friendly text for the codes the launch pipeline can answer with. The code is always shown
// beside it; a code without text here falls back to the engine's own message.

import type { EngineError } from './types';

const TEXT: Record<string, string> = {
  'overlay.protectedTitle': 'This game is protected, so the emulator was not applied. Remove the emulator to play it.',
  'overlay.needsConfirmation': 'This game has protection that may not work with an emulator. Confirm it first.',
  'overlay.pathConflict': 'The emulator would overwrite files that changed in the game folder.',
  'overlay.blocked': 'The emulator cannot be used with this game.',
  'overlay.stripIncomplete': 'The emulator could not be fully removed. Verify the game files.',
  'overlay.invalidBinding': 'The emulator settings were not accepted.',
  'extension.notUsable': 'The emulator is not enabled. Turn it on in Extensions first.',
  'extension.disabled': 'The emulator is turned off.',
  'extension.sourceChanged': 'The emulator changed since it was set up for this game. Set it up again.',
  'extension.nothingToReplace': 'This game has nothing for the emulator to replace.',
  'extension.notOverlay': 'That extension is not an emulator.',
  'emulator.noTarget': 'This game has no Steam API library for the emulator to replace.',
  'emulator.tooManyTargets': 'This game has too many folders with a Steam API library to bind safely.',
  'emulator.packageTooOld': 'This emulator package is too old: update it to a version that prepares its own settings.',
  'emulator.notInstalled': 'Install the game before binding an emulator.',
  'emulator.protected': 'This game is protected by invasive DRM or kernel anti-cheat; an emulator is never used.',
  'emulator.notConfirmed': 'Confirm what the emulator will change first.',
  'identity.invalid': 'That identity cannot be used.',
  'saves.invalidIdentity': 'The engine did not accept that Steam ID.',
  'game.suspendUnsupported': 'This game cannot be suspended: it is multiplayer only or uses kernel anti-cheat.',
  'game.suspendFailed': 'The game could not be suspended.',
  'game.notRunning': 'The game is not running.',
  'game.running': 'Close the game first.',
  'game.busy': 'The game is busy with something else.',
  'uninstall.adoptedInstall': 'You added this folder yourself. Tick "Allow deleting in a folder I added" to go ahead.',
  'uninstall.unsafePath': 'A path in the plan is not safe to delete, so nothing was removed.',
  'uninstall.savesUnresolved': 'Where the saves are could not be worked out, so they were not removed.',
  'uninstall.savesWouldBeLost': 'Deleting the save history would lose saves that are not stored elsewhere.',
  'uninstall.incomplete': 'The uninstall did not finish. It will be completed next time Lapis starts.',
  'transfer.active': 'A transfer for this game is still running.',
  'transfer.halfApplied': 'An update to this game was only half applied.',
  'saves.restorePending': 'A restore is still waiting to finish.',
  'script.failed': 'A launch script failed.',
  'script.timedOut': 'A launch script took too long and was stopped.',
  'script.skipped': 'Launch scripts were skipped because game scripts are turned off.',
  'script.invalid': 'That script cannot be used.',
  'launch.actionPending': 'This launch option came from another device. Review it before it can run here.',
  'sync.blobMissing': 'That save is not on any of your remotes yet. Try again once the other device has synced.',
  'saves.snapshotMissing': 'That save is gone.',
  'launch.runnerRequired': 'This game needs a runner (Wine or Proton) set up first.',
};

export const hasFriendly = (code: string): boolean => Object.hasOwn(TEXT, code);

/** What to tell the player; the engine's message when there is no text of ours. */
export const friendly = (error: EngineError): string => TEXT[error.code] ?? error.message;
