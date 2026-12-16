<script lang="ts">
  import CircleCheck from 'lucide-svelte/icons/circle-check';
  import EyeOff from 'lucide-svelte/icons/eye-off';
  import Unplug from 'lucide-svelte/icons/unplug';
  import { FIX_LABELS, hasLibraryPermission, problemView, statusChip, type ProblemFix } from '../../discord-status';
  import type { DiscordForm } from '../../discord-types';
  import { extensions } from '../../stores/extensions.svelte';
  import { discord } from '../../stores/discord.svelte';
  import { ui } from '../../stores/ui.svelte';
  import DiscordSections from '../discord/DiscordSections.svelte';
  import Notice from '../patterns/Notice.svelte';
  import ProblemRow from '../patterns/ProblemRow.svelte';
  import StatusChip from '../patterns/StatusChip.svelte';

  // The defaults apply on change; the preview beside this panel shows them live.
  const form: DiscordForm = {
    mode: 'defaults',
    get settings() { return discord.defaults; },
    get defaults() { return discord.defaults; },
    overrides: {},
    get tags() { return discord.tags; },
    get collections() { return discord.collections; },
    set: (key, value) => discord.saveDefaults({ ...discord.defaults, [key]: value }),
    reset: () => {},
  };

  $effect(() => {
    if (!discord.loaded) void discord.load();
  });
  $effect(() => {
    void discord.loadStatus();
  });

  const chip = $derived(discord.status ? statusChip(discord.status) : null);
  const ICONS = { installed: CircleCheck, neutral: EyeOff, warn: Unplug } as const;
  // The extension's own standing problem comes with the status; the config's is the fallback.
  const problem = $derived(discord.status?.problem ?? discord.problem);
  const libraryGranted = $derived(
    hasLibraryPermission(extensions.overview.extensions.find((item) => item.id === 'lapis-discord')?.permissions),
  );
  const view = $derived(problem ? problemView(problem, libraryGranted) : null);

  function runFix(kind: ProblemFix): void {
    ui.settingsOpen = false;
    if (kind === 'open-extensions') ui.go({ kind: 'extensions' });
    else if (discord.sampleId) ui.go({ kind: 'game', id: discord.sampleId });
  }
</script>

{#if chip}
  <div class="status"><StatusChip tone={chip.tone} icon={ICONS[chip.tone]} label={chip.label} /></div>
{/if}
{#if problem && view}
  <ProblemRow
    message={view.message}
    code={problem.code}
    detail={view.fix === 'open-game' ? 'Open a game, choose Edit, then Discord > Advanced to set its application id.' : undefined}
    fixLabel={view.fix ? FIX_LABELS[view.fix] : undefined}
    onfix={view.fix ? () => runFix(view.fix!) : undefined}
  />
{/if}
{#if discord.error}
  <Notice tone="error" error={discord.error}>Discord settings were not saved.</Notice>
{/if}
<DiscordSections {form} />

<style>
  .status {
    display: flex;
  }
</style>
