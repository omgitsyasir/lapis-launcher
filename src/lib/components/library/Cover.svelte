<script lang="ts">
  type Props = { title: string; cover: string | null; class?: string };

  let { title, cover, class: extra = '' }: Props = $props();
</script>

{#if cover}
  <img class={['art', extra]} src={cover} alt="" width="300" height="400" />
{:else}
  <span class={['art', 'placeholder', extra]} aria-hidden="true">
    <span class="name">{title}</span>
  </span>
{/if}

<style>
  .art {
    display: block;
    width: 100%;
    height: auto;
    aspect-ratio: 3 / 4;
    object-fit: cover;
  }

  .placeholder {
    display: grid;
    place-items: center;
    padding: 0.5rem;
    overflow: hidden;
    background: var(--bg-active);
    color: var(--text-secondary);
    font-family: var(--font-heading);
    font-weight: 600;
    text-align: center;
  }

  .name {
    max-width: 100%;
    overflow-wrap: anywhere;
  }
</style>
