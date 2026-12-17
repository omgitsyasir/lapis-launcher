# Lapis Launcher privacy

Effective date: 17 December 2026

This covers the launcher and the extensions bundled with it.

## The short version

- Lapis has no telemetry, analytics or crash reporting, and no account.
- The Lapis developers run no server, and the app sends them nothing.
- Some features contact other services, listed below. Each of those sees your IP address.

## What is stored on your computer

Your library, settings, saves and save history, artwork and caches are stored locally, mainly in the app's data folder. They leave your computer only through the features below.

Cloud sign-in tokens, cloud passwords and secret keys, and your Steam Web API key are kept in your system's secret store (Windows Credential Manager, or the Secret Service on Linux). If it is not available, they are not saved to a file instead. An older version of Lapis kept the Steam key in a file; it is removed from there once it has moved to the secret store. Your device's peer-to-peer identity key is a file in the data folder.

Other connection details, such as server addresses, user names, an S3 access key ID, or a token inside a relay address you add, are stored in files in the data folder.

## Cloud storage (only if you set it up)

Lapis stores your own save and sync data in your own account. It is encrypted before upload unless you turn encryption off.

- **Google Drive:** scope `drive.file` (only files the app created or you opened with it).
- **OneDrive:** scopes `Files.ReadWrite offline_access`. This permission covers all your OneDrive files, although Lapis uses it only for its own data.
- **Dropbox:** no scope is named at sign-in; the Dropbox app registration decides the access, and is intended to be limited to an app folder.
- **S3, WebDAV or a folder:** the server or folder you choose.

## Peer-to-peer

Data is sent between devices encrypted, directly where possible and otherwise through a relay. Your own linked devices sync your library, settings, saves and save history, achievements and playtime. Friends receive the games and extensions you send them. Paired devices and friends see your device name, which is your computer's name unless you change it. The peer-to-peer service starts with the launcher, even before you pair anything:

- It asks public STUN servers run by Cloudflare, Google and Twilio for your public address. You can change or empty this list in the connection settings.
- It may ask your router to open a port (UPnP or NAT-PMP). It announces a device ID and its addresses on your local network and looks for other devices there.
- Invitations and paired peers learn your IP addresses.
- No discovery or relay server is set by default. One you add, or a paired device that acts as one, sees your IP address and connection details.

## Discord Rich Presence

On by default. It talks to the Discord app on your computer, which shows it on your profile. It can send the game's name, status, achievement and playtime text, your own custom line text, the game's platform, start time, party size, artwork web addresses (your device's name if you choose that badge), and store or website links. You can reduce or turn it off in its settings.

## Other services contacted

- **Steam** (`api.steampowered.com`, `store.steampowered.com`, Steam's image and video servers): game search, details, achievements, artwork and trailers. Your Steam Web API key is sent to Steam if you add one.
- **api.steamcmd.net** (a third-party mirror of Steam app data): hints about where games keep saves.
- **GitHub:** update checks and downloads for the app and extensions, and the Ludusavi save-location list.
- **PCGamingWiki:** save locations.
- **Other web addresses** in game details or that you enter (images, videos, links, downloads).
- **Games using the bundled Steam emulator** can announce your player ID on your local network, share your player name with players found there, and play over it. Letting games make their own web requests through it is off by default.

Each service handles requests under its own privacy policy.

## Removing your data

Removing a cloud remote in Lapis deletes its saved sign-in from the secret store but leaves the files in your cloud account. Delete them there, and revoke the access of Lapis in your Google, Microsoft or Dropbox account settings. Uninstalling may leave the data folder and secret-store entries behind; delete them by hand to remove everything. Copies already on your other devices or sent to friends stay there.

## Contact

Open an issue at <https://github.com/omgitsyasir/lapis-launcher/issues>. Issues are public, so do not include private information.
