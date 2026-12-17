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

## 2. The public key in the app

The public key is already set as `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`.
To rotate it, generate a new key pair (section 1), paste the new `.key.pub` contents there,
update the environment secrets (section 3) and ship. Copies built with the old key cannot
verify updates signed with the new one, so every installed copy needs a manual reinstall.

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
3. Tag and push: `git tag v0.3.0 && git push origin v0.3.0` (use the version from step 1).
4. Approve the `release` environment run in the Actions tab.
5. After the build, the `manifest` job rewrites every URL in `latest.json` to
   `releases/download/<tag>/<file>` and validates it (version equals the tag, `windows-x86_64`
   and `linux-x86_64` are present, every signature is non-empty, every file is an asset of the
   release). Check that job is green; if it fails the draft's `latest.json` is not usable.
   Before building, the workflow fetches the pinned official extensions for each OS into
   `src-tauri/resources/extensions/`; the build fails on a hash mismatch or a missing asset
   (see [bundled extensions](reference/bundled-extensions.md)).
6. Open the draft release and check it has: the NSIS `setup.exe` and its `.sig`, the
   `.AppImage` and its `.sig`, the `.deb`, and `latest.json`.
7. Publish the draft; never leave it a draft. A plain version (`0.4.0`) is a full release. A
   version with a pre-release part (`0.4.0-beta.1`, tag `v0.4.0-beta.1`) is drafted as a
   prerelease by the workflow: publish it as one. The updater reads
   `releases/latest/download/latest.json`, which only resolves for the latest published full
   release, so the updater never offers a beta: testers install it by hand, and nobody on a
   full release is moved onto one.
8. After publishing, update `README.md`: the release link (hero and Install), the version in
   `docs/assets/readme/badge-release.svg` and the README's alt text for it, and the beta note and
   known limits so they match the new release notes. For a full release, drop the beta wording.

To run the script locally, download `latest.json` from the draft, save the release's assets as
`assets.json` (`gh api repos/<owner>/<repo>/releases --jq '.[] | select(.tag_name=="v0.3.0") | [.assets[] | {id, name}]'`),
then run `node scripts/release/fix-latest-json.ts latest.json assets.json <owner>/<repo> v0.3.0`.
It overwrites `latest.json` on success and exits 1 with the problems listed otherwise.

## 5. Local test build

```
just bundle
```

Builds the installer for this OS (NSIS on Windows; AppImage and deb on Linux) into
`src-tauri/target/release/bundle/`. No signing key is needed and no `.sig` or `latest.json`
is produced. `just bundle` first fetches the pinned official extensions so the installer carries
them; `just fetch-extensions` does only that step (see
[bundled extensions](reference/bundled-extensions.md)).

A release build always opens the real data folder (`%APPDATA%\dev.lapis.launcher` on Windows).
To try a build on a scratch folder, use a debug build (`pnpm tauri build --debug --no-bundle`)
with `LAPIS_DATA_DIR` set. A release build started with `LAPIS_DATA_DIR` set opens nothing and
shows why, so it never falls back to the real data by surprise. It creates nothing in the app's
data folders either: the window that shows the reason keeps its WebView2 profile in
`lapis-launcher-refused` inside the temp folder.

## 6. Known limits

- The Windows installer is unsigned: SmartScreen shows "More info > Run anyway".
- The Windows install is per-user (no admin prompt).
- The deb is not auto-updated; only the AppImage updates itself on Linux.
- Updates are manual: Settings > About > Check for updates. Nothing checks in the background.
