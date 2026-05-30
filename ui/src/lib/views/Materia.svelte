<script lang="ts">
  import { app } from '../state.svelte';
  import { catalogs } from '../names';
  import { materiaColor } from '../portraits';
  import { formatNumber } from '../format';
  import PageHeader from '../components/PageHeader.svelte';
  import Chips from '../components/Chips.svelte';

  let filter = $state('all');
  const list = $derived((app.slot?.materia ?? []).filter((m) => m.itemId > 0));
  const catOf = (id: number) => catalogs.materia?.get(id)?.category ?? 'other';
  const catLabel = (c: string) => (app.t.materia.category as Record<string, string>)[c] ?? c;
  const options = $derived([
    { id: 'all', label: app.t.common.all, count: list.length },
    ...[...new Set(list.map((m) => catOf(m.itemId)))].sort().map((c) => ({
      id: c, label: catLabel(c), count: list.filter((m) => catOf(m.itemId) === c).length,
    })),
  ]);
  const rows = $derived(list.filter((m) => filter === 'all' || catOf(m.itemId) === filter));
</script>

<PageHeader title={app.t.materia.title} />
<div class="mb-5"><Chips {options} bind:value={filter} /></div>

{#if rows.length === 0}
  <p class="text-muted">{app.t.common.empty}</p>
{:else}
  <ul class="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
    {#each rows as m (m.slot)}
      <li class="panel flex items-center gap-3 p-3">
        <span class="gem" style="--s: 34px; --c: {materiaColor(catOf(m.itemId))}"></span>
        <div class="min-w-0 flex-1">
          <p class="truncate font-display text-xl leading-tight font-medium">{app.name('materia', m.itemId)}</p>
          <p class="num text-xs text-muted">
            {app.t.common.level} {m.level} · {formatNumber(m.ap, app.lang)} {app.t.materia.ap}
            · {m.owner <= 6 ? app.name('characters', m.owner) : app.t.common.unassigned}
          </p>
        </div>
      </li>
    {/each}
  </ul>
{/if}
