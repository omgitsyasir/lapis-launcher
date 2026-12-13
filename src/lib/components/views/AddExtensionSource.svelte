<script lang="ts">
  import FileArchive from 'lucide-svelte/icons/file-archive';
  import { describeInstallError } from '../../install-errors';
  import { extensionInstalls, isRepoShape } from '../../stores/extension-installs.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';

  let repo = $state('');
  let tag = $state('');
  let tagPrefix = $state('');

  let source = $derived({
    repo: repo.trim(),
    tag: tag.trim() || undefined,
    tagPrefix: tagPrefix.trim() || undefined,
  });
  let shapeOk = $derived(isRepoShape(repo));
  let installing = $derived(extensionInstalls.isPending(extensionInstalls.repoKey(source)));
  let fromFile = $derived(extensionInstalls.isPending(extensionInstalls.fileKey));

  async function add(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (shapeOk && (await extensionInstalls.install(source))) repo = tag = tagPrefix = '';
  }
</script>

<Card>
  <h2>Add an extension</h2>
  <p class="muted">
    Installing only downloads it. You trust the publisher, approve the build and enable it
    yourself, one step at a time.
  </p>
  <form onsubmit={add}>
    <input bind:value={repo} placeholder="owner/repo" aria-label="GitHub repository" required />
    <input bind:value={tag} placeholder="Tag (optional)" aria-label="Release tag" />
    <input bind:value={tagPrefix} placeholder="Tag prefix (optional)" aria-label="Release tag prefix" />
    <Button type="submit" disabled={!shapeOk || installing}>
      {installing ? 'Installing…' : 'Add from GitHub repo'}
    </Button>
  </form>
  {#if repo.trim() && !shapeOk}
    <p class="muted">Use the form owner/repo.</p>
  {/if}
  <div class="file">
    <Button icon={FileArchive} disabled={fromFile} onclick={() => void extensionInstalls.installFile()}>
      {fromFile ? 'Installing…' : 'Install from file…'}
    </Button>
    <span class="muted">A signed .zip someone sent you.</span>
  </div>
  {#if extensionInstalls.error}
    <p role="alert">{describeInstallError(extensionInstalls.error)}</p>
  {/if}
</Card>

<style>
  p {
    margin: 0.375rem 0;
    overflow-wrap: anywhere;
  }

  form,
  .file {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    margin-top: 0.625rem;
  }

  input {
    min-width: 0;
    flex: 1 1 8rem;
  }
</style>
