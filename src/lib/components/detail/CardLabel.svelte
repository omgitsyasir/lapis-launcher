<script lang="ts">
  let { text }: { text: string } = $props();
</script>

<h3 class="label">{text}</h3>

<style>
  .label {
    margin: 0 0 var(--space-3);
    font-size: var(--text-label);
    font-weight: 650;
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    color: var(--text-muted);
  }
</style>
