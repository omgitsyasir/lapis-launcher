<script lang="ts" generics="T extends string">
  import type { Choice } from '../../discord-options';

  type Props = { label: string; value: T; choices: Choice<T>[]; onchange: (value: T) => void };

  let { label, value, choices, onchange }: Props = $props();
</script>

<select aria-label={label} {value} onchange={(event) => onchange(event.currentTarget.value as T)}>
  {#each choices as choice (choice.value)}
    <option value={choice.value}>{choice.label}</option>
  {/each}
</select>
