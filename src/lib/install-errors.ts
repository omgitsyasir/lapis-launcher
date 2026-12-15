import type { EngineError } from './types';

const FRIENDLY: Record<string, string> = {
  'extension.invalidRepo': 'That is not a GitHub repository. Use the form owner/repo.',
  'extension.releaseNotFound': 'No matching release was found in that repository.',
  'extension.assetNotFound': 'The release has no extension file for this computer.',
  'extension.assetAmbiguous': 'The release has several matching files, so none was picked.',
  'extension.rateLimited': 'GitHub is limiting requests right now. Try again in a while.',
  'extension.unauthorized': 'GitHub refused the request. The repository may be private.',
  'extension.downloadFailed': 'The download did not finish. Check your connection and try again.',
  'extension.badArchive': 'That file is not a valid extension package, or it was altered.',
  'extension.invalidManifest': 'The package describes itself in a way Lapis does not accept.',
  'extension.notUsable': 'This extension cannot be used: it has a problem.',
  'extension.integrity': 'A file in the package does not match what it lists. It may be damaged or altered.',
  'extension.wrongPlatform': 'This package is for a different operating system.',
  'extension.tooLarge': 'The package is larger than Lapis allows.',
  'extension.sourceConflict': 'An extension with this id was installed from somewhere else.',
  'extension.idMismatch': 'The package is not the extension it was meant to be.',
  'extension.inUse': 'The extension is in use. Stop what is using it and try again.',
  'extension.bundled': 'Official extensions can be turned off, not removed.',
  'extension.notFound': 'That extension is not installed.',
  'extension.notFromRelease': 'This extension was not installed from a release, so it cannot be updated.',
  'engine.shuttingDown': 'Lapis is closing, so the work was stopped.',
};

/** Friendly text where there is some, else the engine's own message. The code stays visible. */
export function describeInstallError(error: EngineError): string {
  return `${FRIENDLY[error.code] ?? error.message} (${error.code})`;
}
