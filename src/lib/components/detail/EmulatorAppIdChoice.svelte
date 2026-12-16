<script lang="ts">
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  type Props = {
    /** The pack's canonical-id namespace, e.g. `steam`. */
    namespace: string;
    /** The id the player typed. */
    typed: string;
    /** The id the game already has in that namespace. */
    existing: string;
    disabled: boolean;
    onrelink: () => void;
    onkeep: () => void;
  };

  let { namespace, typed, existing, disabled, onrelink, onkeep }: Props = $props();
</script>

<div class="choice">
  <Notice tone="warn">
    The emulator uses the game's own id as its app id. This game is
    <span class="mono">{namespace}:{existing}</span>, not <span class="mono">{typed}</span>.
  </Notice>
  <div class="options">
    <Button {disabled} onclick={onrelink}>
      Use {typed} (changes the game's {namespace} id)
    </Button>
    <Button variant="primary" {disabled} onclick={onkeep}>Use {existing}</Button>
  </div>
</div>

<style>
  .choice {
    display: grid;
    gap: var(--space-2);
    margin-top: var(--space-2);
  }

  .options {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
