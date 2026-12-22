<script lang="ts">
  import { app } from '../state.svelte';
  import { catalogs } from '../names';
  import MenuList from '../components/MenuList.svelte';
  import Art from '../components/Art.svelte';

  let tab = $state<string | number | null>('chapters');
  const slot = $derived(app.slot);
  const n = $derived(slot?.progress.chapterNumber ?? 0);
  const chapterIds = $derived([...(catalogs.chapters?.keys() ?? [])].sort((a, b) => a - b));
  const members = $derived((slot?.characters ?? []).filter((c) => c.available && c.id <= 6));
  const statusOf = (id: number) => {
    const st = slot?.chapter?.partyStatus[id];
    return st === undefined ? '-' : app.partyStatus(st);
  };
  const items = $derived([
    { id: 'chapters', label: app.t.progress.chaptersList },
    { id: 'party', label: app.t.progress.party },
  ]);
</script>

<div class="col-left">
  <MenuList {items} bind:value={tab} />
  <Art id={app.current?.id} />
</div>
<div class="col-main">
  {#if slot}
    <h2 class="pane-title">{tab === 'chapters' ? app.name('chapters', n) : app.t.progress.party}</h2>
    <p class="pane-label max-w-[32rem]">{tab === 'chapters' ? `${n} / 18` : app.t.progress.chapterBlock}</p>
    <ul class="rows">
      {#if tab === 'chapters'}
        {#each chapterIds as id (id)}
          <li class="row" style:opacity={id > n ? 0.5 : 1}>
            <span class="gem" style:--s={'1rem'} style:--c={id <= n ? 'var(--accent)' : 'var(--line)'}></span>
            <span class="truncate" style:font-weight={id === n ? 500 : 300}>{app.name('chapters', id)}</span>
            {#if id === n}<span class="val !text-[1.2rem] text-[var(--accent)]">{app.t.progress.current}</span>{/if}
          </li>
        {/each}
      {:else}
        {#each members as c (c.id)}
          <li class="row"><span>{app.name('characters', c.id)}</span><span class="val !text-[1.2rem] text-[var(--muted)]">{statusOf(c.id)}</span></li>
        {/each}
        <li class="row"><span>{app.t.progress.chapterBlock}</span><span class="val !text-[1.2rem] text-[var(--muted)]">{slot.chapter ? (slot.chapter.isActive ? app.t.progress.active : app.t.progress.inactive) : app.t.progress.missing}</span></li>
      {/if}
    </ul>
  {/if}
</div>
