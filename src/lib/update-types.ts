export interface AppInfo {
  version: string;
  updaterEnabled: boolean;
  /** Why updates are off, when they are. */
  updaterNote: string | null;
}

export interface UpdateInfo {
  version: string;
  currentVersion: string;
  /** RFC 3339. */
  date: string | null;
  notes: string | null;
}

export interface UpdateApi {
  appInfo(): Promise<AppInfo>;
  /** `null` when this is the latest version. Only runs when asked. */
  checkUpdate(): Promise<UpdateInfo | null>;
  installUpdate(version: string): Promise<void>;
}
