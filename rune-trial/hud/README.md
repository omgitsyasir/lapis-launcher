# Lapis HUD, Rune trial

A small overlay in a corner of the game's screen: the time, how long this session has lasted,
the game's name in its accent colour, and CPU, GPU and memory. A crate of its own, apart from the
launcher trial beside it.

```
cargo run -- --demo
cargo run -- --game "Celeste" --accent ff4f9a --played 5400 --expanded
```

| Key | |
| :--- | :--- |
| `Ctrl+Alt+H` | Show or hide |
| `Ctrl+Alt+J` | Compact or expanded |

While the HUD runs no other program gets these keys; `--toggle-key` and `--mode-key` change them.
The other options are in `src/args.rs`. A HUD started with `--game` or `--demo` runs until it is
stopped: whoever starts it ends it.

## With the engine

Without arguments it is a Lapis companion (`lapis-core/protocol/v1/lapis-companion.md`). It reads
`LAPIS_IPC_ENDPOINT` and `LAPIS_IPC_TOKEN` and speaks IPC 1: `hello`, then `sessionInfo` every
10 s, and it hears `suspended` and `resumed`. When the run is over it fades out and exits.

The protocol doesn't carry an accent. It comes from the game's icon when the engine gives one, and
otherwise from the shipped launcher's hash of the name and id. `--accent` overrides both.

`examples/fake_engine.rs` plays the engine over a real pipe:

```
cargo build
cargo run --example fake_engine -- target/debug/lapis-rune-hud.exe 10
```

## What it is not

- **Not injected.** It is a topmost, click-through window, like the shipped HUD. It can't be seen
  over a game in exclusive full screen, only over borderless or windowed ones.
- **No frame rate.** That needs a hook in the game or event tracing, which needs more rights.
- **No toasts and no quick menu.** Achievements, save sync, snapshots and the private switch are
  only in `lapis-hud`. The engine runs one HUD, so this one would replace those.
- **Not clickable.** Only the hotkeys control it, and the mode isn't remembered.
- Readings are for Windows only. GPU is the busiest 3D engine, from the performance counters.

## Motion

Rune follows Windows' "Animation effects" setting. With it off the HUD only fades; `--full-motion`
slides and resizes anyway. The bars jump to their value on purpose, so that the overlay draws
nothing between readings.

## Drawing

The card is drawn on the CPU (`RendererKind::Cpu`), which leaves the GPU to the game. With Rune's
GPU renderer the AMD driver kept a whole core busy in most runs on the machine this was made on.

## Looking at it without a window

```
lapis-rune-hud --window lapis-rune-hud --scene expanded --snap out.png --settle --scale 1
```

Scenes: `compact`, `expanded`, `suspended`, `long-name`, and `motion` for `--script` and `--strip`.
