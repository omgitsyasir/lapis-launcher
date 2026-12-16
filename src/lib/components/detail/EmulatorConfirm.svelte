<script lang="ts">
  import type { EmulatorCandidate, PlayInfo } from '../../play-types';
  import { STEAM_LANGUAGES } from '../../steam-languages';
  import { identity } from '../../stores/identity.svelte';
  import Button from '../ui/Button.svelte';

  type Props = {
    title: string;
    candidate: EmulatorCandidate;
    appId: string;
    /** Folders holding the library to replace; '' is the game folder. */
    targets: string[];
    info: PlayInfo;
    onconfirm: () => void;
  };

  let { title, candidate, appId, targets, info, onconfirm }: Props = $props();

  let dialog = $state<HTMLDialogElement>();
  let opener: HTMLElement | null = null;

  const inFolder = (dir: string, name: string) => (dir ? `${dir}/${name}` : name);
  let language = $derived(
    STEAM_LANGUAGES.find((item) => item.code === identity.value?.language)?.name ?? identity.value?.language,
  );

  export function show(): void {
    opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    void identity.load();
    dialog?.showModal();
  }

  function bind(): void {
    dialog?.close();
    onconfirm();
  }
</script>

<dialog bind:this={dialog} aria-label="Bind emulator to {title}" onclose={() => opener?.focus()}>
  <h2>Bind {candidate.displayName} to {title}</h2>
  <p class="muted">
    Nothing is changed until you start the game. The emulator is put in while it runs and taken
    out when it exits.
  </p>
  <h3>Game files replaced</h3>
  <ul class="mono">
    {#each targets as dir (dir)}
      {#each candidate.replaces as name (name)}
        <li>{inFolder(dir, name)} <span class="muted">(only where it exists; the original is kept)</span></li>
      {/each}
    {/each}
  </ul>
  <h3>Files added</h3>
  {#if candidate.prepare}
    <p class="muted">None from the launcher. The emulator writes its settings at launch.</p>
  {/if}
  <ul class="mono">
    {#each candidate.adds as path (path)}
      <li>{path}</li>
    {/each}
    {#each candidate.prepare ? [] : targets as dir (dir)}
      {#each ['steam_appid.txt', 'configs.user.ini', 'configs.app.ini'] as name (name)}
        <li>{inFolder(dir, `steam_settings/${name}`)}</li>
      {/each}
      <li>{inFolder(dir, 'steam_settings/achievements.json')} <span class="muted">(if the game has achievements)</span></li>
    {/each}
  </ul>
  <h3>Identity used</h3>
  {#if identity.value}
    <p>
      {identity.value.accountName} · Steam ID <span class="mono">{identity.value.steamId64}</span> ·
      {language} · app id <span class="mono">{appId}</span>
    </p>
  {:else}
    <p class="muted">Reading the identity…</p>
  {/if}
  <p>
    <Button size="sm" variant="ghost" onclick={() => { dialog?.close(); identity.show(); }}>
      Change in Settings › Identity
    </Button>
  </p>
  {#if info.overlayAskFirst}
    <p class="warn" role="alert">
      This game's protection is known: {info.protectionNotice ?? 'the emulator may not work with it'}.
      You are confirming that you want to try anyway.
    </p>
  {/if}
  <div class="actions">
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button variant="primary" onclick={bind}>Bind emulator</Button>
  </div>
</dialog>

<style>
  dialog {
    width: min(36rem, 100vw - 2rem);
    max-height: calc(100vh - 2rem);
    margin: auto;
    padding: 1.25rem;
    background: var(--bg-elevated);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    box-shadow: 0 1.5rem 4rem var(--shadow-color);
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  h3 {
    margin-top: 0.75rem;
    font-size: 0.8125rem;
  }

  ul {
    display: grid;
    gap: 0.125rem;
    font-size: 0.8125rem;
    overflow-wrap: anywhere;
  }

  .warn {
    margin-top: 0.5rem;
    color: var(--status-warn);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
    margin-top: 1rem;
  }
</style>
