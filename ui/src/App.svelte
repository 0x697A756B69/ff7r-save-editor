<script lang="ts">
  import { onMount } from 'svelte';
  import { app } from './lib/state.svelte';
  import TopNav from './lib/components/TopNav.svelte';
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

  const key = $derived(app.section === 'about' ? 'about' : !app.save ? 'open' : app.searching ? 'search' : app.section);
  const title = $derived(
    key === 'open' ? app.t.open.title : key === 'search' ? app.t.searchResults : app.t.nav[key],
  );
  const hint = $derived((app.t.hint as Record<string, string>)[key] ?? '');
</script>

<div class="menu">
  <h1 class="strip">{title}</h1>
  <TopNav />
  <main class="stage">
    {#if key === 'about'}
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
  <p class="hint">{hint}</p>
</div>
