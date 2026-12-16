<script lang="ts">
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

<div class="choice" role="alert">
  <p>
    The emulator uses the game's own id as its app id. This game is
    <span class="mono">{namespace}:{existing}</span>, not <span class="mono">{typed}</span>.
  </p>
  <div class="options">
    <Button variant="primary" {disabled} onclick={onrelink}>
      Use {typed} (changes the game's {namespace} id)
    </Button>
    <Button variant="primary" {disabled} onclick={onkeep}>Use {existing}</Button>
  </div>
</div>

<style>
  .choice {
    display: grid;
    gap: 0.5rem;
    margin-top: 0.5rem;
    color: var(--status-warn);
    overflow-wrap: anywhere;
  }

  .options {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }
</style>
