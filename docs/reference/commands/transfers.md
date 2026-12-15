# transfers commands

Transfer jobs (installs, downloads, p2p receives). `TransferJob` is in `src/lib/types.ts`. Errors are the engine's `EngineError` (or the engine's open failure).

### `list_transfers`

- **Since**: `0.3.0`
- **Params**: `limit: u32` (`limit`)
- **Result**: `TransferJob[]`.
- **Errors**: engine errors only.
- **Events**: none (updates arrive as `engine-event` `transferChanged` / `transferRemoved`)
- **Example**: `listTransfers: (limit) => invoke('list_transfers', { limit })`
- **Notes**: Read-only.

### `enqueue_transfer`

- **Since**: `0.3.0`
- **Params**: `request: TransferRequestDto` (`request`)
- **Result**: `EnqueueResult` (contains the queued `job`).
- **Errors**: engine validation errors for the request (e.g. `transfer.badDestination`, `transfer.unknownProvider`).
- **Events**: `transferChanged`, `gameStateChanged`
- **Example**: ``enqueueTransfer: (request) => invoke('enqueue_transfer', { request })`` with `{ canonicalId: 'steam:620', title: 'Portal 2', source: { kind: 'Depot', driverKey: 'depot', scope: '', externalKey: '620', label: null, manifestHash: null }, driverKey: 'depot', kind: 'Depot', destination: 'D:\\Games' }`
- **Notes**: Queues a transfer; the engine runs it in the background. Called by the adapter since `0.4.0` (the Acquire dialog, see `acquireRequest` in `registry-logic.ts`); `alreadyActive: true` means the game already had an active job and nothing was added. The Rust side still enqueues p2p installs directly.

### `pause_transfer`

- **Since**: `0.3.0`
- **Params**: `id: Uuid` (`id`)
- **Result**: `TransferJob` after pausing.
- **Errors**: engine errors (unknown job, invalid state).
- **Events**: `transferChanged`
- **Example**: `pauseTransfer: (id) => invoke('pause_transfer', { id })`
- **Notes**: none

### `resume_transfer`

- **Since**: `0.3.0`
- **Params**: `id: Uuid` (`id`)
- **Result**: `TransferJob` after resuming.
- **Errors**: engine errors (unknown job, invalid state).
- **Events**: `transferChanged`
- **Example**: `resumeTransfer: (id) => invoke('resume_transfer', { id })`
- **Notes**: Also used to retry a failed job.

### `cancel_transfer`

- **Since**: `0.3.0`
- **Params**: `id: Uuid` (`id`)
- **Result**: `TransferJob` after cancelling.
- **Errors**: engine errors (unknown job, invalid state).
- **Events**: `transferChanged`
- **Example**: `cancelTransfer: (id) => invoke('cancel_transfer', { id })`
- **Notes**: The job stays in the list as cancelled until discarded.

### `discard_transfer`

- **Since**: `0.3.0`
- **Params**: `id: Uuid` (`id`)
- **Result**: `void`
- **Errors**: engine errors (unknown job, job still active).
- **Events**: `transferRemoved`
- **Example**: `discardTransfer: (id) => invoke('discard_transfer', { id })`
- **Notes**: Removes a finished job's record.
