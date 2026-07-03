<script lang="ts">
  import { app } from '../state.svelte';
  import { fill } from '../i18n';
  import MenuList from '../components/MenuList.svelte';

  const order = ['items', 'weapons', 'materia', 'gear', 'progress'] as const;
  let g = $state<string | number | null>('all');
  const groups = $derived(order.map((k) => ({ k, hits: app.hits.filter((h) => h.group === k) })).filter((x) => x.hits.length > 0));
  const items = $derived([
    { id: 'all', label: app.t.common.all, sub: String(app.hits.length) },
    ...groups.map((x) => ({ id: x.k, label: app.t.groups[x.k], sub: String(x.hits.length) })),
  ]);
  const shown = $derived(app.hits.filter((h) => g === 'all' || h.group === g));
</script>

<div class="col-left"><MenuList {items} bind:value={g} /></div>
<div class="col-main">
  <h2 class="pane-title">{app.t.searchResults}</h2>
  <p class="pane-label max-w-[32rem]">{app.query.trim()}</p>
  {#if shown.length === 0}
    <p class="px-4 text-[1.2rem] text-[var(--muted)]">{fill(app.t.noResults, { q: app.query.trim() })}</p>
  {:else}
    <ul class="rows">
      {#each shown as h, i (i)}
        <li><button type="button" class="row w-full text-left" onclick={() => app.go(h.section)}><span class="truncate">{h.label}</span><span class="val num !text-[1.2rem] text-[var(--muted)]">{h.detail}</span></button></li>
      {/each}
    </ul>
  {/if}
</div>
