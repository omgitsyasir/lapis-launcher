# RunAttributesApi

Used by the game page's Play privately (this session) switch while a game runs (`components/detail/PlayPrivatelyToggle.svelte`, store `stores/run-privacy.svelte.ts`): on sets `private: "true"`, off removes it (`null`), and `runAttributesChanged` keeps the switch in step with other writers such as the HUD.

Attributes of a live run. Source: `src/lib/run-attributes-types.ts`; live: `adapter/tauri.ts`; mock: `adapter/mock-run-attributes.ts`. The launcher sends only `private: "true"`, at launch (`launchGame`'s `attributes`); these calls read and change a running game's attributes.

### `runAttributes`

- **Since**: `0.4.0`
- **Signature**: `runAttributes(gameId: string): Promise<Record<string, string>>`
- **Params**: `gameId`
- **Result**: The live run's attributes.
- **Errors**: `game.notRunning`. Mock: also `game.notFound`.
- **Events**: None.
- **Live**: [`run_attributes`](../commands/run_attributes.md#run_attributes)
- **Mock**: Kept in memory per running game; begins with the launch's `attributes`, gone at exit.
- **Notes**: None.

### `setRunAttributes`

- **Since**: `0.4.0`
- **Signature**: `setRunAttributes(gameId: string, changes: Record<string, string | null>): Promise<Record<string, string>>`
- **Params**: `gameId`; `changes`: a string sets a key, `null` removes it.
- **Result**: The whole map after the change.
- **Errors**: `game.notRunning`; `run.invalidAttribute` (`data.paths`).
- **Events**: `runAttributesChanged` when something changed.
- **Live**: [`set_run_attributes`](../commands/run_attributes.md#set_run_attributes)
- **Mock**: Applies the core's key and size rules, all or nothing, and emits once on a real change.
- **Notes**: Nothing in the window calls it yet.
