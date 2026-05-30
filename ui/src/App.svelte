<script lang="ts">
  import { onMount } from 'svelte';
  import { app } from './lib/state.svelte';
  import Sidebar from './lib/components/Sidebar.svelte';
  import Topbar from './lib/components/Topbar.svelte';
  import ReadOnlyBanner from './lib/components/ReadOnlyBanner.svelte';
  import OpenPanel from './lib/views/OpenPanel.svelte';
  import Overview from './lib/views/Overview.svelte';
  import Items from './lib/views/Items.svelte';
  import Materia from './lib/views/Materia.svelte';
  import Gear from './lib/views/Gear.svelte';
  import Characters from './lib/views/Characters.svelte';
  import Progress from './lib/views/Progress.svelte';
  import About from './lib/views/About.svelte';
  import SearchResults from './lib/views/SearchResults.svelte';

  onMount(() => app.init());
</script>

<div class="grid h-full grid-cols-[13.5rem_1fr]">
  <Sidebar />
  <div class="flex min-h-0 min-w-0 flex-col">
    <Topbar />
    <ReadOnlyBanner />
    <main class="min-h-0 flex-1 overflow-y-auto px-6 py-5">
      {#if app.section === 'about'}
        <About />
      {:else if !app.save}
        <OpenPanel />
      {:else if app.searching}
        <SearchResults />
      {:else if app.section === 'overview'}
        <Overview />
      {:else if app.section === 'items'}
        <Items />
      {:else if app.section === 'materia'}
        <Materia />
      {:else if app.section === 'gear'}
        <Gear />
      {:else if app.section === 'characters'}
        <Characters />
      {:else if app.section === 'progress'}
        <Progress />
      {/if}
    </main>
  </div>
</div>
