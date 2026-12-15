<script lang="ts">
  import type { Wizard } from '../../stores/wizard.svelte';
  import SaveSuggestionList from './SaveSuggestionList.svelte';

  let { wiz }: { wiz: Wizard } = $props();
</script>

<SaveSuggestionList
  suggestions={wiz.suggestions} problem={wiz.suggestProblem} bind:picked={wiz.picked}
/>
