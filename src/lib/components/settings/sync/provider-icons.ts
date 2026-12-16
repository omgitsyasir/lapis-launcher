import Box from 'lucide-svelte/icons/box';
import Cloud from 'lucide-svelte/icons/cloud';
import Database from 'lucide-svelte/icons/database';
import Folder from 'lucide-svelte/icons/folder';
import Server from 'lucide-svelte/icons/server';
import type { IconComponent } from '../../../icon';
import type { Provider } from '../../../sync-logic';

type Tone = 'amber' | 'green' | 'blue' | 'teal' | 'violet' | 'pink';

// No brand masks exist for these providers (see BrandIcon), so each gets a lucide icon.
export const PROVIDER_ICONS: Record<Provider, { icon: IconComponent; tone: Tone }> = {
  gdrive: { icon: Cloud, tone: 'green' },
  onedrive: { icon: Cloud, tone: 'blue' },
  dropbox: { icon: Box, tone: 'violet' },
  s3: { icon: Database, tone: 'amber' },
  webdav: { icon: Server, tone: 'teal' },
  fs: { icon: Folder, tone: 'pink' },
  other: { icon: Cloud, tone: 'blue' },
};

/** One line under a kind when picking it. */
export const KIND_HINTS: Record<string, string> = {
  gdrive: 'Sign in with your Google account.',
  onedrive: 'Sign in with your Microsoft account.',
  dropbox: 'Sign in with your Dropbox account.',
  s3: 'Amazon S3, Cloudflare R2, MinIO and others.',
  webdav: 'Nextcloud, a NAS or any WebDAV server.',
  fs: 'A folder on this computer or on your network.',
};
