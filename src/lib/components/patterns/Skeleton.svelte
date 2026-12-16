<script lang="ts">
  type Props = {
    width?: string;
    height?: string;
    radius?: string;
    /** A line of text: full width, one text-height tall. */
    text?: boolean;
  };

  let { width, height, radius, text = false }: Props = $props();
</script>

<!-- Loading placeholder: the sheen exists only while this is rendered. -->
<span
  class={['skeleton', text && 'text']}
  aria-hidden="true"
  style:width
  style:height
  style:border-radius={radius}
></span>

<style>
  .skeleton {
    position: relative;
    display: block;
    overflow: hidden;
    background: var(--bg-elevated);
    border-radius: calc(var(--radius-base) * 0.75);
  }

  .text {
    width: 100%;
    height: 0.875em;
  }

  .skeleton::after {
    content: '';
    position: absolute;
    inset: 0;
    background: linear-gradient(90deg, transparent, var(--bg-hover), transparent);
    transform: translateX(-100%);
    animation: sheen calc(var(--motion-slow) * 2) var(--ease-standard) infinite;
  }

  @keyframes sheen {
    to {
      transform: translateX(100%);
    }
  }
</style>
