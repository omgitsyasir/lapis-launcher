<script lang="ts">
  import { onMount } from 'svelte';
  import { sync } from '../../stores/sync.svelte';
  import AddDeviceDialog from './sync/AddDeviceDialog.svelte';
  import MyDevicesSection from './sync/MyDevicesSection.svelte';
  import RemotesSection from './sync/RemotesSection.svelte';
  import ThisDeviceSection from './sync/ThisDeviceSection.svelte';

  const TICK_MS = 30_000;

  let now = $state(Date.now());
  let adding = $state<AddDeviceDialog>();

  onMount(() => {
    void sync.start();
    // Relative times ("4 min ago") keep up while the page is open.
    const timer = setInterval(() => (now = Date.now()), TICK_MS);
    return () => clearInterval(timer);
  });
</script>

<ThisDeviceSection {now} />
<MyDevicesSection {now} onadd={() => adding?.open()} />
<RemotesSection {now} />
<AddDeviceDialog bind:this={adding} />
