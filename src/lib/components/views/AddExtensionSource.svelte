<script lang="ts">
  import FileArchive from 'lucide-svelte/icons/file-archive';
  import FolderOpen from 'lucide-svelte/icons/folder-open';
  import { describeInstallError } from '../../install-errors';
  import { parseRepoInput } from '../../extension-sections';
  import { extensionInstalls } from '../../stores/extension-installs.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';

  let input = $state('');
  let tag = $state('');
  let tagPrefix = $state('');

  let repo = $derived(parseRepoInput(input));
  let source = $derived({
    repo: repo ?? input.trim(),
    tag: tag.trim() || undefined,
    tagPrefix: tagPrefix.trim() || undefined,
  });
  let installing = $derived(extensionInstalls.isPending(extensionInstalls.repoKey(source)));
  let fromFile = $derived(extensionInstalls.isPending(extensionInstalls.fileKey));
  let fromFolder = $derived(extensionInstalls.isPending(extensionInstalls.folderKey));

  async function add(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (repo && (await extensionInstalls.install(source))) input = tag = tagPrefix = '';
  }
</script>

<Card>
  <h2>Add an extension</h2>
  <p class="muted">
    Installing downloads it and asks before turning it on.
  </p>
  <form onsubmit={add}>
    <input
      bind:value={input}
      placeholder="GitHub address or owner/repo"
      aria-label="GitHub repository"
      required
    />
    <input bind:value={tag} placeholder="Tag (optional)" aria-label="Release tag" />
    <input bind:value={tagPrefix} placeholder="Tag prefix (optional)" aria-label="Release tag prefix" />
    <Button type="submit" disabled={!repo || installing}>
      {installing ? 'Installing…' : 'Add from GitHub'}
    </Button>
  </form>
  {#if input.trim() && !repo}
    <p class="muted">Use a GitHub address or the form owner/repo.</p>
  {/if}
  <div class="file">
    <Button icon={FileArchive} disabled={fromFile} onclick={() => void extensionInstalls.installFile()}>
      {fromFile ? 'Installing…' : 'Install from file…'}
    </Button>
    <Button icon={FolderOpen} disabled={fromFolder} onclick={() => void extensionInstalls.installFolder()}>
      {fromFolder ? 'Installing…' : 'Install from folder…'}
    </Button>
    <span class="muted">A .zip or an unpacked folder someone sent you.</span>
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
