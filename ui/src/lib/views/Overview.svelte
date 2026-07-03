<script lang="ts">
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import { app } from '../state.svelte';
  import { fill } from '../i18n';
  import { formatNumber, formatPlayTime } from '../format';
  import MenuList from '../components/MenuList.svelte';
  import Art from '../components/Art.svelte';

  const slot = $derived(app.slot);
  const notes = $derived([...(app.save?.warnings ?? []), ...(app.save?.issues ?? [])]);
  const members = $derived(slot?.characters.filter((c) => c.available && c.id <= 6) ?? []);
  const statusName = (id: number) => {
    const s = slot?.chapter?.partyStatus[id];
    return s === undefined ? '' : app.partyStatus(s);
  };
  const items = $derived(members.map((c) => ({ id: c.id, label: app.name('characters', c.id), sub: `${app.t.common.level} ${c.level}` })));
  let sel = $state<string | number | null>(null);
  $effect(() => { sel = app.current?.id ?? null; });
  $effect(() => { if (typeof sel === 'number') app.selectedCharacter = sel; });
</script>

<div class="col-left">
  {#if slot}<MenuList {items} bind:value={sel} />{/if}
  <Art id={app.current?.id} />
</div>
<div class="col-main">
  {#if !slot}
    <h2 class="pane-title">{app.save?.fileName ?? ''}</h2>
    <p class="max-w-xl px-1 py-3 text-[var(--muted)]">{app.t.settingsFile}</p>
    <button type="button" onclick={() => app.close()} class="btn mt-3"><FolderOpen size={18} /> {app.t.open.another}</button>
  {:else}
    <h2 class="pane-title">{fill(app.t.overview.chapter, { n: slot.progress.chapterNumber })}{#if slot.progress.zoneName}<span class="ml-4 text-[1.4rem] text-[var(--muted)]">{slot.progress.zoneName}</span>{/if}</h2>
    <p class="pane-label max-w-[32rem]">{app.t.overview.file}</p>
    <ul class="rows">
      <li class="row"><span>{app.t.overview.gil}</span><span class="val num text-[var(--warm)]">{slot.gil === null ? '-' : formatNumber(slot.gil, app.lang)}</span></li>
      <li class="row"><span>{app.t.overview.playTime}</span><span class="val num">{formatPlayTime(slot.progress.playTimeSeconds)}</span></li>
      <li class="row"><span>{app.t.overview.savedAt}</span><span class="val num">{slot.progress.savedAt}</span></li>
      <li class="row"><span>{app.t.overview.controlled}</span><span class="val">{app.name('characters', slot.progress.controlledCharacter)}</span></li>
      {#each members as c (c.id)}
        {#if statusName(c.id)}<li class="row"><span>{app.name('characters', c.id)}</span><span class="val !text-[1.2rem] text-[var(--muted)]">{statusName(c.id)}</span></li>{/if}
      {/each}
    </ul>
    <h3 class="pane-title mt-6 !text-[1.9rem]">{app.t.overview.notes}</h3>
    {#if notes.length === 0}
      <p class="flex items-center gap-2 px-1 py-2 text-[1.2rem] text-[var(--muted)]"><CircleCheck size={18} class="text-[var(--accent)]" /> {app.t.overview.noNotes}</p>
    {:else}
      <ul class="max-w-2xl space-y-1 px-1 py-2 text-[1.2rem]">
        {#each notes as n (n)}<li class="flex items-start gap-2"><TriangleAlert size={18} class="mt-0.5 shrink-0 text-[var(--warm)]" /> {n}</li>{/each}
      </ul>
    {/if}
    <button type="button" onclick={() => app.pick()} class="btn mt-4"><FolderOpen size={18} /> {app.t.open.another}</button>
  {/if}
</div>
