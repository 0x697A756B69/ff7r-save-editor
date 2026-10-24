<script lang="ts">
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Archive from '@lucide/svelte/icons/archive';
  import { app } from '../state.svelte';
  import { fill } from '../i18n';
  import { formatNumber, formatPlayTime } from '../format';
  import { parseGil } from '../edit';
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

  /** The gil row becomes an input only while writing is on and the library considers the file safe to write. */
  const canEdit = $derived(app.writeEnabled && !!app.save?.writable && slot?.gil !== null && slot?.gil !== undefined);
  let gilText = $state('');
  let localMsg = $state<string | null>(null);
  $effect(() => { gilText = slot?.gil === null || slot?.gil === undefined ? '' : String(slot.gil); });
  const errorText = (code: string) => (app.t.errors as Record<string, string>)[code] ?? app.t.errors.unknown;
  const gilMessage = $derived(app.editError ? errorText(app.editError.code) : (localMsg ?? app.notice));

  async function applyGil(e: Event) {
    e.preventDefault();
    localMsg = null;
    const value = parseGil(gilText);
    if (value === null) { localMsg = app.t.write.gilInvalid; return; }
    if (value === slot?.gil) { localMsg = app.t.write.gilUnchanged; return; }
    await app.setGil(value);
  }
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
      <li class="row">
        <span>{app.t.overview.gil}</span>
        {#if canEdit}
          <form class="val gil-edit" onsubmit={applyGil}>
            <input type="text" inputmode="numeric" autocomplete="off" bind:value={gilText} aria-label={app.t.overview.gil} aria-describedby="gil-help" disabled={app.busy} />
            <button type="submit" class="btn" disabled={app.busy}>{app.t.write.apply}</button>
          </form>
        {:else}
          <span class="val num text-[var(--warm)]">{slot.gil === null ? '-' : formatNumber(slot.gil, app.lang)}</span>
        {/if}
      </li>
      {#if canEdit || gilMessage}
        <li class="row gil-note" id="gil-help" aria-live="polite">
          <span class={app.editError ? 'warn' : ''}>{gilMessage ?? app.t.write.gilRange}</span>
        </li>
      {/if}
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
    <div class="mt-4 flex flex-wrap gap-3">
      <button type="button" onclick={() => app.pick()} class="btn"><FolderOpen size={18} /> {app.t.open.another}</button>
      <button type="button" onclick={() => app.openFolder('saves')} class="btn"><FolderOpen size={18} /> {app.t.open.openSaves}</button>
      <button type="button" onclick={() => app.openFolder('backups')} class="btn"><Archive size={18} /> {app.t.open.openBackups}</button>
    </div>
    {#if app.editError && !canEdit}<p role="alert" class="px-1 pt-2 text-[1.15rem] text-[var(--warm)]">{errorText(app.editError.code)}</p>{/if}
  {/if}
</div>

<style>
  .gil-edit { display: flex; align-items: center; gap: 0.6rem; }
  .gil-edit input { width: 11rem; text-align: right; font: inherit; font-variant-numeric: tabular-nums; color: var(--warm);
    background: rgb(0 10 50 / 0.7); border: 1px solid var(--accent); padding: 0.1rem 0.5rem; }
  .gil-edit input:focus-visible { outline: 2px solid #fff; outline-offset: 1px; }
  .gil-note { font-size: 1.15rem; color: var(--muted); min-height: 0; }
  .gil-note .warn { color: var(--warm); }
</style>
