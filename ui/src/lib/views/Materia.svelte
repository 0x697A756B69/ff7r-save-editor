<script lang="ts">
  import { app } from '../state.svelte';
  import { catalogs } from '../names';
  import { formatNumber } from '../format';
  import MenuList from '../components/MenuList.svelte';
  import Art from '../components/Art.svelte';
  import GameIcon from '../components/GameIcon.svelte';
  import { materiaIcon } from '../icons';

  let filter = $state<string | number | null>('all');
  const list = $derived((app.slot?.materia ?? []).filter((m) => m.itemId > 0));
  const catOf = (id: number) => catalogs.materia?.get(id)?.category ?? 'other';
  const catLabel = (c: string) => (app.t.materia.category as Record<string, string>)[c] ?? c;
  const items = $derived([
    { id: 'all', label: app.t.common.all, sub: String(list.length) },
    ...[...new Set(list.map((m) => catOf(m.itemId)))].sort().map((c) => ({
      id: c, label: catLabel(c), sub: String(list.filter((m) => catOf(m.itemId) === c).length),
    })),
  ]);
  const rows = $derived(list.filter((m) => filter === 'all' || catOf(m.itemId) === filter));
</script>

<div class="col-left">
  <MenuList {items} bind:value={filter} />
  <Art id={app.current?.id} />
</div>
<div class="col-main">
  <h2 class="pane-title">{filter === 'all' ? app.t.materia.title : catLabel(String(filter))}</h2>
  <p class="pane-label max-w-[32rem]">{app.t.materia.ap}</p>
  {#if rows.length === 0}
    <p class="px-4 text-[var(--muted)]">{app.t.common.empty}</p>
  {:else}
    <ul class="rows">
      {#each rows as m (m.slot)}
        <li class="row">
          <GameIcon name={materiaIcon(m.itemId)} size="2rem" />
          <span class="truncate">{app.name('materia', m.itemId)}</span>
          <span class="num ml-2 text-[1.1rem] text-[var(--muted)]">{app.t.common.level} {m.level} · {m.owner <= 6 ? app.name('characters', m.owner) : app.t.common.unassigned}</span>
          <span class="val num">{formatNumber(m.ap, app.lang)}</span>
        </li>
      {/each}
    </ul>
  {/if}
</div>
