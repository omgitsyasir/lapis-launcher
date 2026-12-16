# lapis-launcher

Desktop game launcher UI for Lapis (Tauri 2 + Svelte 5 + TypeScript + Vite, pnpm). Spec: `DESIGN.md`.

## Rules
- **Scope:** Only read what the task lists. Never scan unrelated folders.
- **Colors:** Zero hardcoded colors. Literals live in `src/lib/styles/` only; components use tokens.
- **Size:** 300-line cap per source file, one concern per file.
- **Safety:** No `unwrap()`/`expect()` in Rust.
- **Packages:** pnpm only.
- **Verify:** Run `just verify` before finishing.
- **Commits:** No `Co-Authored-By` trailers. Keep `CLAUDE.md` under 60 lines.

## Area Map (Read ONLY what matches the task)
| Area | Path |
| :--- | :--- |
| Design tokens, theme presets, base styles | `src/lib/styles` |
| Theme store, persistence, artwork color extraction | `src/lib/theme` |
| Library and UI state | `src/lib/stores` |
| Data adapter and DTOs (Tauri or mock) | `src/lib/api.ts`, `src/lib/adapter`, `src/lib/types.ts` |
| Mock data and cover art | `src/lib/mock`, `src/lib/assets` |
| The six UI primitives | `src/lib/components/ui` |
| Shared patterns built from the primitives (Dialog, Notice, EmptyState, SectionHeader); new screens use them | `src/lib/components/patterns` |
| Rail, top bar, drawer | `src/lib/components/shell`, `.../drawer` |
| Library grid, game detail, tool views | `src/lib/components/library`, `.../detail`, `.../views` |
| Settings modal and Appearance | `src/lib/components/settings` |
| Tauri shell and commands | `src-tauri` |
| Workflow and developer scripts | `scripts`, `.lapis/templates`, `justfile` |
| Bundled official extensions (pins, fetch, engine folder) | `src-tauri/bundled-extensions.json`, `scripts/release`, `src-tauri/src/bundled_dir.rs` |
| Reference docs for every command, event and adapter method; `just docs-check` keeps them in step | `docs/reference` |

## Workflow (`.lapis/`)
- **Git:** Never run `git commit` or `git push` directly unless asked; `just ship` handles it.
- **Fast Track** (small change, `plan.json` `id` empty): edit, fill `.lapis/change.json`, `just ship`.
- **Full Track:** Planner -> Worker -> Auditor, each in a fresh session, then `just ship`.
- **Planner:** Write `.lapis/plan.json` (shape in `.lapis/templates/`) with a unique `id`, narrow `areas`/`files`, testable `acceptance`. No code edits. Then `just prompt-worker`.
- **Worker:** Read `CLAUDE.md` + `.lapis/plan.json`; touch only listed areas/files; pass `check_cmd` and `just verify`; fill `.lapis/change.json`; stop. Then `just prompt-audit`.
- **Extensions:** `just fetch-extensions` downloads the pinned bundled zips; the bundled-extensions test needs them (it fails without them in CI).
- **Core pins:** `just verify` also runs docs-check. Work needing an untagged core goes on a `feat/*` branch with a `rev=` pin; merge to `dev` only once it pins a tag.
- **Auditor:** Check the diff against `acceptance`, safety rules, edge cases, area boundaries; write `.lapis/audit.json` (`pass`/`fail` + notes); no code edits; stop.

## Terminology
- **Filesystem overlay (`lapis-fs`)**: generic `.lapis-vanilla/` layering mechanism (used by emulators, patches, mods).
- **Storefront emulators (`lapis-emu-*`)**: emulator extensions (`lapis-emu-steam`, `lapis-emu-epic`, etc.) applied via a filesystem overlay.
- **In-game HUD (`lapis-hud`)**: rendered in-game overlay UI talking over Lapis IPC.

## Session Handoff (1-Click)
- Keep handoff prompts short (<= 6 lines): state the next role, plan id, and which `.lapis/*.json` file to read. Never paste code or diffs into the prompt.
- **Planner** -> after writing `.lapis/plan.json`, start a new **Worker** session (Sonnet medium).
- **Worker** -> after `check_cmd`, `just verify`, and `.lapis/change.json` are done, start a new **Auditor** session (Sonnet high).
- **Auditor** -> on `fail`, start a new **Worker** fix session (Sonnet medium) scoped to `.lapis/audit.json` (after 2 failed loops, pause and ask the user whether to escalate the model). On `pass`, stop and hand off to `just ship-push`.
