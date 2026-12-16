<script lang="ts">
  import { onMount } from 'svelte';
  import { MAX_TOOLS, newToolDraft } from '../../processor-logic';
  import type { ProcessorTool } from '../../processor-types';
  import { library } from '../../stores/library.svelte';
  import { processor } from '../../stores/processor.svelte';
  import Button from '../ui/Button.svelte';
  import ProcessorToolForm from './ProcessorToolForm.svelte';
  import ProcessorToolRow from './ProcessorToolRow.svelte';
  import Wrench from 'lucide-svelte/icons/wrench';
  import SettingsSection from '../patterns/SettingsSection.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';

  /** `index` is the tool being edited; `null` adds a new one. */
  let editing = $state<{ index: number | null } | null>(null);
  let removing = $state<string | null>(null);

  let tools = $derived(processor.settings?.tools ?? []);
  const usage = (id: string) =>
    library.games.filter((game) => game.processor?.toolId === id).length;
  let form = $derived(
    editing ? (editing.index === null ? newToolDraft() : (tools[editing.index] ?? newToolDraft())) : null,
  );

  onMount(() => {
    processor.error = null;
    void processor.load();
  });

  function startAdd(): void {
    processor.error = null;
    removing = null;
    editing = { index: null };
  }

  function startEdit(index: number): void {
    processor.error = null;
    removing = null;
    editing = { index };
  }

  async function save(tool: ProcessorTool): Promise<void> {
    const at = editing?.index ?? null;
    const next = at === null ? [...tools, tool] : tools.map((item, index) => (index === at ? tool : item));
    if (await processor.saveTools(next)) editing = null;
  }

  async function remove(id: string): Promise<void> {
    removing = null;
    await processor.saveTools(tools.filter((tool) => tool.id !== id));
  }

  function cancel(): void {
    editing = null;
    processor.error = null;
  }
</script>

<p class="hint intro">
  A tool runs on a copy of a game's executable. While the game runs, the result is swapped in
  through Lapis's overlay, and the original is restored when the game exits.
</p>

{#if tools.length}
  <SettingsSection title="Tools">
    <ul>
      {#each tools as tool, index (tool.id)}
        <ProcessorToolRow
          {tool}
          used={usage(tool.id)}
          confirming={removing === tool.id}
          disabled={processor.busy || editing !== null}
          onedit={() => startEdit(index)}
          onremove={() => (removing = tool.id)}
          onconfirm={() => void remove(tool.id)}
          oncancel={() => (removing = null)}
        />
      {/each}
    </ul>
  </SettingsSection>
{:else if processor.settings}
  <div class="empty"><EmptyState text="No tools yet." /></div>
{/if}

{#if form && editing}
  <ProcessorToolForm
    tool={form}
    editing={editing.index !== null}
    otherIds={tools.filter((_, index) => index !== editing?.index).map((tool) => tool.id)}
    busy={processor.busy}
    onsave={(tool) => void save(tool)}
    oncancel={cancel}
  />
{:else}
  <SettingsSection title="Add a tool">
    <SettingsRow title="New tool" icon={Wrench} description="Point Lapis at a program that rewrites a game executable.">
      {#snippet control()}
        <Button variant="primary" data-focus-key="tool-add" disabled={tools.length >= MAX_TOOLS || processor.busy} onclick={startAdd}>
          Add tool
        </Button>
        {#if tools.length >= MAX_TOOLS}<span class="muted">The limit is {MAX_TOOLS} tools.</span>{/if}
      {/snippet}
    </SettingsRow>
  </SettingsSection>
{/if}
{#if processor.error}
  <Notice tone="error" error={processor.error} />
{/if}

<style>
  .intro,
  .empty {
    margin-bottom: var(--space-4);
  }

  ul {
    margin: 0;
  }
</style>
