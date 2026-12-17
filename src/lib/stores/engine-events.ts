import { ConflictLog } from '../conflict-log';
import { api, toEngineError } from '../api';
import type { BundledReport, EngineEvent, StartupReport } from '../types';
import type { InitialDataset } from '../user-identity-types';
import { achievementUnlocked } from './achievement-toast';
import { activity } from './activity.svelte';
import { compat } from './compat.svelte';
import { conflicts } from './conflicts.svelte';
import { details } from './details.svelte';
import { discord } from './discord.svelte';
import { extensionConfig } from './extension-config.svelte';
import { extensions } from './extensions.svelte';
import { friends } from './friends.svelte';
import { joinApproval } from './join-approval.svelte';
import { library } from './library.svelte';
import { pendingActions } from './pending-actions.svelte';
import { processor } from './processor.svelte';
import { profile } from './profile.svelte';
import { providers } from './providers.svelte';
import { storeIdMigration } from './store-id-migration.svelte';
import { saveNodes } from './save-nodes.svelte';
import { saves } from './saves.svelte';
import { sessions } from './sessions.svelte';
import { storage } from './storage.svelte';
import { runPrivacy } from './run-privacy.svelte';
import { sync } from './sync.svelte';
import { transfers } from './transfers.svelte';
import { userIdentity } from './user-identity.svelte';
import { theme } from '../theme/theme.svelte';

const readFailed = (error: unknown) =>
  activity.add('error', 'engine', `Could not read: ${toEngineError(error).message}`);

/** Only a failed library read fails the whole; the other reads report their own. */
const readAll = () =>
  Promise.all([
    library.readAll(),
    transfers.readAll().catch(readFailed),
    saves.readAll().catch(readFailed),
    extensions.reread(),
    providers.load(),
    conflicts.readAll(),
    sync.start().catch(readFailed),
  ]).then(() => saveNodes.reloadAll());

/** A save conflict was reported: said once, whichever event told of it. */
const conflictLog = new ConflictLog();

function conflictFound(gameId: string, saveId: string | null): void {
  saves.markConflict(gameId, saveId);
  if (conflictLog.first(gameId)) activity.add('warn', 'saves', `${library.title(gameId)} has a save conflict`);
  void saves.refresh(gameId);
  saveNodes.reload(gameId);
}

/** The datasets a fresh join waits on; `friends` comes from the mock only. */
const JOIN_DATASETS: readonly string[] = ['identity', 'library', 'saves', 'friends'];
const isJoinDataset = (dataset: string): dataset is InitialDataset => JOIN_DATASETS.includes(dataset);

/** The identity changed: read it, then what depends on it. */
async function identityChanged(): Promise<void> {
  await userIdentity.load();
  void joinApproval.refresh();
  void storeIdMigration.restore();
  void friends.start();
  profile.reloadIfLoaded();
}

/** Store data of a game is read again, if anyone has opened it. */
function reloadDetails(gameId: string): void {
  const canonicalId = library.find(gameId)?.canonicalId;
  if (canonicalId) details.invalidate(canonicalId);
}

function apply(event: EngineEvent): void {
  switch (event.type) {
    case 'transferChanged':
      transfers.upsert(event.job);
      break;
    case 'transferRemoved':
      transfers.drop(event.id);
      break;
    case 'gameStarted':
      activity.add('info', 'launch', `Started ${library.title(event.gameId)}`);
      void library.refresh(event.gameId).then(() => sessions.started(event.gameId));
      break;
    case 'gameExited':
      sessions.exited(event.gameId, event.summary);
      void library.refresh(event.gameId);
      void saves.refresh(event.gameId);
      saveNodes.reload(event.gameId);
      break;
    case 'gameStateChanged':
      if (event.state === null) {
        library.remove(event.gameId);
        saves.drop(event.gameId);
      } else {
        void library.refresh(event.gameId);
      }
      break;
    case 'gameChanged':
      void library.refresh(event.gameId).then(() => reloadDetails(event.gameId));
      pendingActions.reload(event.gameId);
      break;
    case 'gameSuspended':
    case 'gameResumed': {
      const verb = event.type === 'gameSuspended' ? 'Suspended' : 'Resumed';
      activity.add('info', 'launch', `${verb} ${library.title(event.gameId)}`);
      void library.refresh(event.gameId);
      break;
    }
    case 'achievementUnlocked':
      void achievementUnlocked(event.gameId, event.apiName);
      break;
    case 'processorStarted':
      processor.started(event.gameId);
      void compat.load(event.gameId);
      void library.refresh(event.gameId);
      break;
    case 'processorFinished':
      processor.finished(event.gameId);
      if (event.record.status === 'failed') {
        const why = event.record.message ? `: ${event.record.message}` : '';
        activity.add('warn', 'launch', `The processor failed for ${library.title(event.gameId)}${why}`);
      }
      void compat.load(event.gameId);
      void library.refresh(event.gameId);
      break;
    case 'diagnostic': {
      const { level, message, code } = event.diagnostic;
      if (code === 'companion.failed') {
        activity.add('warn', 'launch', `The in-game HUD did not start: ${message}`);
      } else if (level === 'error' || level === 'warning') {
        activity.add(level === 'error' ? 'error' : 'warn', 'engine', message);
      }
      break;
    }
    case 'richPresence':
      break;
    case 'saveConflict':
      conflictFound(event.gameId, event.saveId);
      break;
    case 'identityChanged':
      void identityChanged();
      break;
    case 'initialSyncComplete':
      if (!isJoinDataset(event.dataset)) break;
      userIdentity.datasetArrived(event.dataset);
      void storeIdMigration.maybeReconcile();
      break;
    case 'deviceRevoked':
      void userIdentity.load().then(() => joinApproval.refresh());
      break;
    case 'joinRequested':
      void joinApproval.requested(event);
      break;
    case 'friendChanged':
    case 'friendRequestReceived':
    case 'friendDocumentsChanged':
    case 'friendPresenceChanged':
    case 'storeIdCollision':
    case 'identityRotationSeen':
    case 'friendRotated':
      void friends.apply(event);
      break;
    case 'storeIdMigrationProgress':
      storeIdMigration.progress(event);
      break;
    case 'conflictDetected':
      conflicts.apply(event);
      conflictFound(event.gameId, null);
      break;
    case 'conflictResolved':
      conflictLog.resolved(event.gameId);
      conflicts.apply(event);
      void saves.refresh(event.gameId);
      saveNodes.reload(event.gameId);
      break;
    case 'saveFetchProgress':
      saveNodes.progressed(event);
      break;
    case 'syncStateChanged':
      for (const gameId of event.gameIds ?? []) {
        void library.refresh(gameId);
        saveNodes.reload(gameId);
      }
      break;
    case 'extensionConfigChanged':
      extensionConfig.reloadIfKnown(event.id);
      discord.configChanged(event.id);
      break;
    case 'gameExtensionSettingsChanged':
      discord.settingsChanged(event.gameId, event.extensionId);
      break;
    case 'extensionNotification':
      if (event.method === 'statusChanged') discord.statusChanged(event.id, event.params);
      break;
    case 'extensionProcessChanged':
      discord.processChanged(event.id);
      break;
    case 'hostSettingsChanged':
      void theme.hostChanged(event.host);
      void profile.hostChanged(event.host);
      break;
    case 'storageUsageChanged':
      storage.measured(event.usage);
      break;
    case 'runAttributesChanged':
      runPrivacy.changed(event.gameId, event.attributes);
      break;
    case 'extensionsChanged':
      extensionConfig.clear();
      void extensions.reread();
      void providers.load();
      break;
    case 'connectivityChanged':
      void library.readAll().catch(readFailed);
      break;
    case 'resync':
      void readAll().catch(readFailed);
      break;
    case 'shutDown':
      activity.add('info', 'engine', 'The engine shut down');
  }
}

function logBundled(report: BundledReport | undefined): void {
  extensions.bundled = report ?? null;
  if (!report) return;
  if (report.installed.length) {
    activity.add('info', 'extensions', `Installed ${report.installed.length} official extension(s)`);
  }
  if (report.updated.length) {
    activity.add('info', 'extensions', `Updated ${report.updated.length} official extension(s)`);
  }
  for (const failed of report.failed) activity.add('warn', 'extensions', `${failed.file}: ${failed.reason}`);
}

function logStartup({ deviceId, transfers: jobs, launches, extensionErrors, bundled }: StartupReport): void {
  activity.add('info', 'engine', `Engine opened as device ${deviceId.slice(0, 8)}`);
  if (jobs.interrupted.length) {
    activity.add('warn', 'transfers', `${jobs.interrupted.length} transfer(s) were interrupted`);
  }
  for (const failed of jobs.failed) activity.add('error', 'transfers', failed.reason);
  if (launches.stillRunning.length) {
    activity.add('info', 'launch', `${launches.stillRunning.length} game(s) still running`);
  }
  for (const failed of launches.failed) activity.add('error', 'launch', failed.reason);
  if (launches.resumed?.length) {
    activity.add('info', 'launch', `${launches.resumed.length} suspended game(s) were resumed`);
  }
  if (launches.strippedOverlays?.length) {
    activity.add('info', 'launch', `The emulator was removed from ${launches.strippedOverlays.length} game(s)`);
  }
  for (const error of extensionErrors) {
    activity.add('warn', 'extensions', `${error.extensionId ?? error.folder}: ${error.message}`);
  }
  logBundled(bundled);
}

let started = false;

/** Subscribes first, reads, then applies whatever arrived while reading. */
export async function startEngine(): Promise<void> {
  if (started) return;
  started = true;
  const early: EngineEvent[] = [];
  let live = false;
  try {
    await api.subscribe((event) => (live ? apply(event) : early.push(event)));
    const status = await api.status();
    if (status.connected) {
      if (status.report) logStartup(status.report);
      for (const notice of status.notices) activity.add('warn', 'engine', notice);
      await readAll();
    } else {
      library.error = status.error ?? { code: 'internal', message: 'The engine is not connected.' };
    }
  } catch (error) {
    library.error = toEngineError(error);
  }
  live = true;
  early.splice(0).forEach(apply);
  library.loaded = true;
}
