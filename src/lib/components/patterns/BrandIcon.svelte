<script lang="ts">
  import discord from '../../assets/brands/discord.svg';

  const BRANDS = { discord } as const;

  type Props = {
    brand: keyof typeof BRANDS;
    /** Same convention as lucide: any CSS length. */
    size?: string | number;
  };

  let { brand, size = '1rem' }: Props = $props();

  const dim = $derived(typeof size === 'number' ? `${size}px` : size);
</script>

<!-- A mask of the mark filled with currentColor, so it follows the text colour. The URL is
     quoted: Vite inlines the SVG as a data URI with single quotes, which an unquoted url()
     rejects, and the whole property was dropped. -->
<span
  class="brand"
  aria-hidden="true"
  style:width={dim}
  style:height={dim}
  style:--mark={`url("${BRANDS[brand]}")`}
></span>

<style>
  .brand {
    display: inline-block;
    flex-shrink: 0;
    background: currentColor;
    mask: var(--mark) center / contain no-repeat;
  }
</style>
