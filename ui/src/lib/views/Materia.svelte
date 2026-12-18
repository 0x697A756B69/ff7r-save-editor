<script lang="ts">
  import { app } from '../state.svelte';
  import { catalogs, allNames } from '../names';
  import { formatNumber } from '../format';
  import MenuList from '../components/MenuList.svelte';
  import Art from '../components/Art.svelte';
  import GameIcon from '../components/GameIcon.svelte';
  import { materiaIcon } from '../icons';
  import { parseMateriaAp, parseMateriaLevel, offerableMateria, isMateriaRemovable, materiaLimits, materiaApCap } from '../edit';
  import { matches } from '../search';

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

  /** Editable only while writing is on and the file is safe to write. */
  const canEdit = $derived(app.writeEnabled && !!app.save?.writable);
  let levels = $state<Record<number, string>>({});
  let aps = $state<Record<number, string>>({});
  let localMsg = $state<string | null>(null);
  const errorText = (code: string) => (app.t.errors as Record<string, string>)[code] ?? app.t.errors.unknown;
  const message = $derived(app.editError ? errorText(app.editError.code) : (localMsg ?? app.notice));

  /** Adding and removing: only while writing is on and the file is safe to write. */
  let query = $state('');
  let pick = $state<number | null>(null);
  const candidates = $derived(
    canEdit && app.slot
      ? offerableMateria(app.slot)
          .filter((id) => filter === 'all' || catOf(id) === filter)
          .filter((id) => query.trim() === '' || matches([...allNames(catalogs.materia, id), String(id)], query))
      : [],
  );
  async function add(e: Event) {
    e.preventDefault();
    localMsg = null;
    if (pick === null) return;
    if (await app.addMateria(pick)) { pick = null; query = ''; levels = {}; aps = {}; }
  }
  async function remove(slot: number) {
    localMsg = null;
    if (await app.removeMateria(slot)) { levels = {}; aps = {}; }
  }

  /** Highest level and highest AP at the level typed (or current) of a materia: shown in the hint and the input limits. */
  const maxLevel = (id: number) => materiaLimits(id)?.max ?? 1;
  const apCap = (id: number, slot: number, curLevel: number) => {
    const typed = Number(levels[slot] ?? curLevel);
    return materiaApCap(id, typed) ?? materiaApCap(id, curLevel) ?? 0;
  };

  async function apply(e: Event, slot: number, id: number, curLevel: number, curAp: number) {
    e.preventDefault();
    localMsg = null;
    const level = parseMateriaLevel(levels[slot] ?? String(curLevel), id);
    const ap = level === null ? null : parseMateriaAp(aps[slot] ?? String(curAp), id, level);
    if (level === null || ap === null) {
      localMsg = app.t.write.matInvalid.replace('{max}', String(maxLevel(id))).replace('{ap}', String(apCap(id, slot, curLevel)));
      return;
    }
    if (level === curLevel && ap === curAp) { localMsg = app.t.write.gilUnchanged; return; }
    if (await app.setMateria(slot, level, ap)) { levels = {}; aps = {}; }
  }
</script>

<div class="col-left">
  <MenuList {items} bind:value={filter} />
  <Art id={app.current?.id} />
</div>
<div class="col-main">
  <h2 class="pane-title">{filter === 'all' ? app.t.materia.title : catLabel(String(filter))}</h2>
  {#if !canEdit}<p class="pane-label max-w-[32rem]">{app.t.materia.ap}</p>{/if}
  {#if rows.length === 0 && !canEdit}
    <p class="px-4 text-[var(--muted)]">{app.t.common.empty}</p>
  {:else}
    <div class={['split', canEdit && 'with-add']}>
    <ul class="rows">
      {#if rows.length === 0}
        <li class="row text-[var(--muted)]">{app.t.common.empty}</li>
      {/if}
      {#each rows as m (m.slot)}
        <li class="row">
          <GameIcon name={materiaIcon(m.itemId)} size="2rem" />
          <span class="truncate">{app.name('materia', m.itemId)}</span>
          <span class="num owner ml-2 text-[1.1rem] text-[var(--muted)]">{canEdit ? '' : `${app.t.common.level} ${m.level} · `}{m.owner <= 6 ? app.name('characters', m.owner) : app.t.common.unassigned}</span>
          {#if canEdit}
            <form class="val mat-edit" onsubmit={(e) => apply(e, m.slot, m.itemId, m.level, m.ap)}>
              <label>{app.t.write.level}
                <input class="lv" type="number" min="1" max={maxLevel(m.itemId)} step="1" autocomplete="off" value={levels[m.slot] ?? String(m.level)} oninput={(e) => (levels[m.slot] = e.currentTarget.value)} aria-describedby="mat-help" disabled={app.busy} />
              </label>
              <label>{app.t.write.ap}
                <input class="ap" type="number" min="0" max={apCap(m.itemId, m.slot, m.level)} step="1" autocomplete="off" value={aps[m.slot] ?? String(m.ap)} oninput={(e) => (aps[m.slot] = e.currentTarget.value)} aria-describedby="mat-help" disabled={app.busy} />
              </label>
              <button type="submit" class="btn" disabled={app.busy}>{app.t.write.apply}</button>
              {#if app.slot && isMateriaRemovable(app.slot, m)}
                <button type="button" class="btn" onclick={() => remove(m.slot)} disabled={app.busy} aria-label="{app.t.write.removeButton} {app.name('materia', m.itemId)}">{app.t.write.removeButton}</button>
              {/if}
            </form>
          {:else}
            <span class="val num">{formatNumber(m.ap, app.lang)}</span>
          {/if}
        </li>
      {/each}
      {#if canEdit || message}
        <li class="row mat-note" id="mat-help" aria-live="polite">
          <span class={app.editError ? 'warn' : ''}>{message ?? app.t.write.matRange}</span>
        </li>
      {/if}
    </ul>
    {#if canEdit}
      <aside class="add-panel">
        <form class="add" onsubmit={add}>
          <label class="pane-label" for="mat-add-search">{app.t.write.matAddTitle}</label>
          <input id="mat-add-search" type="search" autocomplete="off" placeholder={app.t.write.matAddSearch} bind:value={query} disabled={app.busy} />
          <ul class="picker" role="listbox" aria-label={app.t.write.matAddTitle}>
            {#each candidates as id (id)}
              <li role="option" aria-selected={pick === id}>
                <button type="button" class={['pick', pick === id && 'on']} onclick={() => (pick = id)} disabled={app.busy}>
                  <GameIcon name={materiaIcon(id)} size="1.6rem" /><span class="truncate">{app.name('materia', id)}</span>
                </button>
              </li>
            {:else}
              <li class="none">{app.t.write.matAddNone}</li>
            {/each}
          </ul>
          <button type="submit" class="btn" disabled={app.busy || pick === null}>{app.t.write.addButton}</button>
          <span class="pane-label">{app.t.write.matAddHint}</span>
        </form>
      </aside>
    {/if}
    </div>
  {/if}
</div>

<style>
  .mat-edit { display: flex; align-items: center; gap: 0.4rem; }
  .mat-edit label { display: flex; align-items: center; gap: 0.4rem; font-size: 1.1rem; color: var(--muted); }
  .mat-edit input { text-align: right; font: inherit; font-variant-numeric: tabular-nums; color: var(--warm);
    background: rgb(0 10 50 / 0.7); border: 1px solid var(--accent); padding: 0.1rem 0.5rem; }
  .mat-edit .lv { width: 3.5rem; }
  .mat-edit .ap { width: 5.5rem; }
  .mat-edit input:focus-visible { outline: 2px solid #fff; outline-offset: 1px; }
  .split { display: block; }
  .split.with-add .rows { max-width: none; }
  .owner { white-space: nowrap; flex: none; width: 8.5rem; margin-left: 0 !important; }
  .mat-edit { flex: none; }
  .mat-edit .btn { white-space: nowrap; }
  .split.with-add { display: grid; grid-template-columns: minmax(0, 1fr) minmax(15rem, 17rem); gap: 1.2rem; align-items: start; }
  .add-panel { position: sticky; top: 0.5rem; padding: 0.6rem 0.8rem; border: 1px solid var(--accent); background: rgb(0 10 50 / 0.45); }
  @media (max-width: 900px) { .split.with-add { grid-template-columns: minmax(0, 1fr); } .add-panel { position: static; } }
  .add { display: flex; flex-direction: column; gap: 0.4rem; align-items: flex-start; }
  .add input[type='search'] { width: 100%; font: inherit; color: var(--warm); background: rgb(0 10 50 / 0.7); border: 1px solid var(--accent); padding: 0.1rem 0.5rem; }
  .picker { list-style: none; padding: 0; margin: 0; width: 100%; max-height: min(26rem, 50vh); overflow-y: auto; }
  .picker .none { color: var(--muted); padding: 0.2rem 0.5rem; }
  .pick { display: flex; align-items: center; gap: 0.6rem; width: 100%; text-align: left; font: inherit; color: inherit; background: transparent; border: 0; padding: 0.1rem 0.5rem; }
  .pick:hover, .pick.on { background: rgb(30 120 255 / 0.45); }
  .pick:focus-visible, .add input:focus-visible { outline: 2px solid #fff; outline-offset: 1px; }
  .mat-note { font-size: 1.15rem; color: var(--muted); min-height: 0; }
  .mat-note .warn { color: var(--warm); }
</style>
