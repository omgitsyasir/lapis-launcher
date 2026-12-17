# P9 live states on core 0.1.0-beta.11

Taken from the browser mock (`just dev-web`, 1440 x 900). `?core=beta11` refuses the calls the pinned core does not have. Base: `http://localhost:1420/`. To start over, clear the site's `localStorage`.

| Screen | URL | Steps |
| :--- | :--- | :--- |
| `restart-during-join.png` | `?identity=none&core=beta11` | "I use Lapis on another device", "Send join request", reload before the approval (5 s) |
| `join-sync.png` | same | "Send join request" again and wait for the datasets |
| `wizard-extras.png` | same | "Done", "Skip" |
| `friends-later.png` | `?core=beta11` | Friends |
| `identity.png` | `?core=beta11` | Settings, Identity |
| `identity-new-id.png` | `?core=beta11` | Settings, Identity, "Generate new" |
| `game-no-send.png` | `?friends=send-one&core=beta11` | Open Baldur's Gate 3 (without `core=beta11` it has "Send to friend") |
