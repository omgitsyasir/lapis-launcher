<script lang="ts">
  import type { EmulatorCandidate, PlayInfo } from '../../play-types';
  import { STEAM_LANGUAGES } from '../../steam-languages';
  import { identity } from '../../stores/identity.svelte';
  import Dialog from '../patterns/Dialog.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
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

  let dialog = $state<ReturnType<typeof Dialog>>();

  const inFolder = (dir: string, name: string) => (dir ? `${dir}/${name}` : name);
  let language = $derived(
    STEAM_LANGUAGES.find((item) => item.code === identity.value?.language)?.name ?? identity.value?.language,
  );

  export function show(): void {
    void identity.load();
    dialog?.show();
  }

  function bind(): void {
    dialog?.close();
    onconfirm();
  }
</script>

<Dialog
  bind:this={dialog}
  size="md"
  title="Bind {candidate.displayName} to {title}"
  label="Bind emulator to {title}"
  lede="Nothing is changed until you start the game. The emulator is put in while it runs and taken out when it exits."
>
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
    <p class="hint">None from the launcher. The emulator writes its settings at launch.</p>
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
    <EmptyState status text="Reading the identity…" />
  {/if}
  <p>
    <Button size="sm" variant="ghost" onclick={() => { dialog?.close(); identity.show(); }}>
      Change in Settings › Identity
    </Button>
  </p>
  {#if info.overlayAskFirst}
    <Notice tone="warn">
      This game's protection is known: {info.protectionNotice ?? 'the emulator may not work with it'}.
      You are confirming that you want to try anyway.
    </Notice>
  {/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button variant="primary" onclick={bind}>Bind emulator</Button>
  {/snippet}
</Dialog>

<style>
  h3 {
    font-size: var(--text-sm);
  }

  ul {
    display: grid;
    gap: 0.125rem;
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }
</style>
