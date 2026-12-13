<script lang="ts">
  import { updates } from '../../stores/updates.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';

  $effect(() => {
    void updates.load();
  });

  let busy = $derived(updates.phase === 'checking' || updates.phase === 'installing');
  let enabled = $derived(updates.info?.updaterEnabled ?? false);
  let found = $derived(updates.update);
  let when = $derived(found?.date ? new Date(found.date).toLocaleDateString() : '');
</script>

<SettingsRow title="Version" description="The version of Lapis Launcher you are running.">
  {#snippet control()}
    <Pill>{updates.info?.version ?? '...'}</Pill>
  {/snippet}
</SettingsRow>
<SettingsRow
  title="Updates"
  description="Lapis never checks on its own. Check when you want to, and nothing installs until you confirm."
>
  {#snippet control()}
    <Button disabled={!enabled || busy} onclick={() => void updates.check()}>
      {updates.phase === 'checking' ? 'Checking...' : 'Check for updates'}
    </Button>
  {/snippet}
</SettingsRow>
{#if updates.info && !enabled}
  <p class="muted" role="status">{updates.info.updaterNote}</p>
{/if}

{#if updates.phase === 'upToDate'}
  <p role="status">You are on the latest version.</p>
{:else if found && (updates.phase === 'available' || updates.phase === 'confirming')}
  <SettingsRow
    title={`Version ${found.version} is available`}
    description={[when, found.notes].filter(Boolean).join(' - ')}
  >
    {#snippet control()}
      {#if updates.phase === 'available'}
        <Button variant="primary" onclick={() => updates.askInstall()}>Install and restart...</Button>
      {/if}
    {/snippet}
  </SettingsRow>
  {#if updates.phase === 'confirming'}
    <SettingsRow title={`Lapis will download v${found.version}, close and run the installer.`}>
      {#snippet control()}
        <Button variant="primary" onclick={() => void updates.install()}>Install now</Button>
        <Button variant="ghost" onclick={() => updates.cancel()}>Cancel</Button>
      {/snippet}
    </SettingsRow>
  {/if}
{:else if updates.phase === 'installing'}
  <p role="status">Downloading and installing the update...</p>
{:else if updates.phase === 'noRelease'}
  <p class="muted" role="status">No published release yet. Check back after the next release.</p>
{:else if updates.phase === 'error' && updates.error}
  <p role="alert">{updates.error.message} <span class="muted">({updates.error.code})</span></p>
{/if}

<p class="muted">
  Windows builds are not code-signed in v0.1.0, so SmartScreen may warn when you run the
  installer. On Linux only the AppImage updates itself; deb users update by installing a new .deb.
</p>
<p class="muted">
  Logo based on
  <a href="https://game-icons.net/1x1/lorc/crystalize.html" target="_blank" rel="noreferrer">"Crystalize"</a>
  by Lorc, game-icons.net,
  <a href="https://creativecommons.org/licenses/by/3.0/" target="_blank" rel="noreferrer">CC BY 3.0</a>.
</p>
