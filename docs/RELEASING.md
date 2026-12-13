# Releasing Lapis Launcher

Releases are built by `.github/workflows/release.yml` from the `release` GitHub environment.
It creates a **draft**; you publish it by hand. Local builds need no key.

## 1. One-time: the updater key

The updater has its own key pair. It is not `LAPIS_SIGNING_KEY`.

```
pnpm tauri signer generate -w "$HOME/.tauri/lapis-launcher-updater.key"
```

- Keep the key outside the repo. Choose a password when asked.
- Back up the private key file AND its password in a password manager, plus an offline copy.
  If you lose either, installed copies can never update again.
- Never commit the private key. `.gitignore` guards `*.key`, `*.key.pub` and `.tauri/`.

## 2. One-time: put the public key in the app

Paste the contents of the `.key.pub` file as `plugins.updater.pubkey` in
`src-tauri/tauri.conf.json` (it replaces the `REPLACE_WITH...` placeholder), then ship that
change through the normal flow. Until then Settings > About keeps "Check for updates"
disabled and the release workflow refuses to run.

## 3. One-time: the GitHub environment

Settings > Environments > New environment `release`:

- Required reviewers: you.
- Deployment branches and tags: tags matching `v*`.
- Environment secrets: `TAURI_SIGNING_PRIVATE_KEY` (the private key file contents) and
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

## 4. Each release

1. Set the same version in `package.json`, `src-tauri/tauri.conf.json` and
   `src-tauri/Cargo.toml`.
2. Ship it with the normal flow (`just ship-push`).
3. Tag and push: `git tag v0.1.0 && git push origin v0.1.0`.
4. Approve the `release` environment run in the Actions tab.
5. Open the draft release and check it has: the NSIS `setup.exe` and its `.sig`, the
   `.AppImage` and its `.sig`, the `.deb`, and `latest.json`.
6. Publish the draft. `latest.json` is only reachable after publishing.

## 5. Local test build

```
just bundle
```

Builds the installer for this OS (NSIS on Windows; AppImage and deb on Linux) into
`src-tauri/target/release/bundle/`. No signing key is needed and no `.sig` or `latest.json`
is produced.

## 6. Known limits

- The Windows installer is unsigned: SmartScreen shows "More info > Run anyway".
- The Windows install is per-user (no admin prompt).
- The deb is not auto-updated; only the AppImage updates itself on Linux.
- Updates are manual: Settings > About > Check for updates. Nothing checks in the background.
