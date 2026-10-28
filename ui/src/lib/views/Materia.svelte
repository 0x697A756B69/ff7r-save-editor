<script lang="ts">
  import { app } from '../state.svelte';
  import { catalogs } from '../names';
  import { formatNumber } from '../format';
  import MenuList from '../components/MenuList.svelte';
  import Art from '../components/Art.svelte';
  import GameIcon from '../components/GameIcon.svelte';
  import { materiaIcon } from '../icons';
  import { parseMateriaAp, parseMateriaLevel } from '../edit';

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

  async function apply(e: Event, slot: number, curLevel: number, curAp: number) {
    e.preventDefault();
    localMsg = null;
    const level = parseMateriaLevel(levels[slot] ?? String(curLevel));
    const ap = parseMateriaAp(aps[slot] ?? String(curAp));
    if (level === null || ap === null) { localMsg = app.t.write.matInvalid; return; }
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
  <p class="pane-label max-w-[32rem]">{app.t.materia.ap}</p>
  {#if rows.length === 0}
    <p class="px-4 text-[var(--muted)]">{app.t.common.empty}</p>
  {:else}
    <ul class="rows">
      {#each rows as m (m.slot)}
        <li class="row">
          <GameIcon name={materiaIcon(m.itemId)} size="2rem" />
          <span class="truncate">{app.name('materia', m.itemId)}</span>
          <span class="num ml-2 text-[1.1rem] text-[var(--muted)]">{canEdit ? '' : `${app.t.common.level} ${m.level} · `}{m.owner <= 6 ? app.name('characters', m.owner) : app.t.common.unassigned}</span>
          {#if canEdit}
            <form class="val mat-edit" onsubmit={(e) => apply(e, m.slot, m.level, m.ap)}>
              <label>{app.t.write.level}
                <input class="lv" type="number" min="1" max="5" step="1" autocomplete="off" value={levels[m.slot] ?? String(m.level)} oninput={(e) => (levels[m.slot] = e.currentTarget.value)} aria-describedby="mat-help" disabled={app.busy} />
              </label>
              <label>{app.t.write.ap}
                <input class="ap" type="number" min="0" max="10000" step="1" autocomplete="off" value={aps[m.slot] ?? String(m.ap)} oninput={(e) => (aps[m.slot] = e.currentTarget.value)} aria-describedby="mat-help" disabled={app.busy} />
              </label>
              <button type="submit" class="btn" disabled={app.busy}>{app.t.write.apply}</button>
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
  {/if}
</div>

<style>
  .mat-edit { display: flex; align-items: center; gap: 0.6rem; }
  .mat-edit label { display: flex; align-items: center; gap: 0.4rem; font-size: 1.1rem; color: var(--muted); }
  .mat-edit input { text-align: right; font: inherit; font-variant-numeric: tabular-nums; color: var(--warm);
    background: rgb(0 10 50 / 0.7); border: 1px solid var(--accent); padding: 0.1rem 0.5rem; }
  .mat-edit .lv { width: 3.5rem; }
  .mat-edit .ap { width: 5.5rem; }
  .mat-edit input:focus-visible { outline: 2px solid #fff; outline-offset: 1px; }
  .mat-note { font-size: 1.15rem; color: var(--muted); min-height: 0; }
  .mat-note .warn { color: var(--warm); }
</style>
