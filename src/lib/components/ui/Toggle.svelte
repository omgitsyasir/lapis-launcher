<script lang="ts">
  type Props = { checked: boolean; label: string; onchange: (checked: boolean) => void; disabled?: boolean };

  let { checked, label, onchange, disabled = false }: Props = $props();
</script>

<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  {disabled}
  class="toggle"
  onclick={() => onchange(!checked)}
>
  <span class="thumb"></span>
</button>

<style>
  .toggle {
    flex-shrink: 0;
    width: 2.5rem;
    height: 1.375rem;
    padding: 0.125rem;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: var(--bg-active);
  }

  .thumb {
    display: block;
    width: 1rem;
    height: 1rem;
    border-radius: 999px;
    background: var(--text-primary);
    transition: transform var(--motion-base) var(--ease-spring);
  }

  .toggle:disabled {
    opacity: 0.5;
  }

  .toggle[aria-checked='true'] {
    background: var(--accent);
    border-color: var(--accent);
  }

  .toggle[aria-checked='true'] .thumb {
    background: var(--accent-fg);
    transform: translateX(1.125rem);
  }
</style>
