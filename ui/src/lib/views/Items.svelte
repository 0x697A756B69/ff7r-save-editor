<script lang="ts">
  import FlaskConical from '@lucide/svelte/icons/flask-conical';
  import KeyRound from '@lucide/svelte/icons/key-round';
  import Music from '@lucide/svelte/icons/music';
  import Coins from '@lucide/svelte/icons/coins';
  import { app } from '../state.svelte';
  import { CAT } from '../types';
  import { formatNumber } from '../format';
  import { parseQuantity, addableIds, addQuantityRange, isRemovable, type AddCategory } from '../edit';
  import { matches } from '../search';
  import { allNames, catalogs } from '../names';
  import MenuList from '../components/MenuList.svelte';
  import Art from '../components/Art.svelte';
  import GameIcon from '../components/GameIcon.svelte';
  import { inventoryIcon } from '../icons';

  const ids = ['consumable', 'keyItem', 'music', 'currency'] as const;
  type Id = (typeof ids)[number];
  const icons = { consumable: FlaskConical, keyItem: KeyRound, music: Music, currency: Coins };
  let filter = $state<string | number | null>('consumable');
  const inv = $derived((app.slot?.inventory ?? []).filter((i) => i.itemId > 0));
  const by = (id: Id) => inv.filter((i) => i.category === CAT[id]);
  const items = $derived(ids.map((id) => ({ id, label: app.t.items[id], sub: String(by(id).length), Icon: icons[id] })));
  const rows = $derived(by((filter as Id) ?? 'consumable'));

  /** Only consumables are editable, and only while writing is on and the file is safe to write. */
  const canEdit = $derived(filter === 'consumable' && app.writeEnabled && !!app.save?.writable);
  /** Adding and removing: consumables, key items and music tracks, while writing is on and the file is safe to write. */
  const canAdd = $derived((filter === 'consumable' || filter === 'keyItem' || filter === 'music') && app.writeEnabled && !!app.save?.writable);
  let query = $state('');
  let pick = $state<number | null>(null);
  let addText = $state('1');
  const owned = $derived(new Set(inv.map((i) => i.itemId)));
  const candidates = $derived(
    canAdd
      ? addableIds(filter as AddCategory)
          .filter((id) => !owned.has(id))
          .filter((id) => query.trim() === '' || matches([...allNames(catalogs.items, id), String(id)], query))
          .slice(0, 60)
      : [],
  );
  const addRange = $derived(canAdd ? addQuantityRange(filter as AddCategory) : [1, 1]);
  async function add(e: Event) {
    e.preventDefault();
    localMsg = null;
    if (pick === null) return;
    const value = addRange[1] === 1 ? 1 : parseQuantity(addText);
    if (value === null) { localMsg = app.t.write.qtyInvalid; return; }
    if (await app.addItem(pick, value)) { pick = null; query = ''; addText = '1'; texts = {}; }
  }
  async function remove(slot: number) {
    localMsg = null;
    if (await app.removeItem(slot)) texts = {};
  }
  let texts = $state<Record<number, string>>({});
  let localMsg = $state<string | null>(null);
  const errorText = (code: string) => (app.t.errors as Record<string, string>)[code] ?? app.t.errors.unknown;
  const message = $derived(app.editError ? errorText(app.editError.code) : (localMsg ?? app.notice));
  const textOf = (id: number, q: number) => texts[id] ?? String(q);

  async function apply(e: Event, id: number, current: number) {
    e.preventDefault();
    localMsg = null;
    const value = parseQuantity(textOf(id, current));
    if (value === null) { localMsg = app.t.write.qtyInvalid; return; }
    if (value === current) { localMsg = app.t.write.gilUnchanged; return; }
    if (await app.setQuantity(id, value)) texts = {};
  }
</script>

<div class="col-left">
  <MenuList {items} bind:value={filter} />
  <Art id={app.current?.id} />
</div>
<div class="col-main">
  <h2 class="pane-title">{app.t.items[(filter as Id) ?? 'consumable']}</h2>
  <p class="pane-label max-w-[32rem]">{app.t.menu.inventory}</p>
  {#if rows.length === 0 && !canAdd}
    <p class="px-4 text-[var(--muted)]">{app.t.common.empty}</p>
  {:else}
    <div class={["split", canAdd && "with-add"]}>
    <ul class="rows">
      {#if rows.length === 0}
        <li class="row text-[var(--muted)]">{app.t.common.empty}</li>
      {/if}
      {#each rows as r (r.slot)}
        <li class="row"><GameIcon name={inventoryIcon(r.category, r.itemId)} size="2rem" /><span class="truncate">{app.name('items', r.itemId)}</span>
          {#if canEdit}
            <form class="val qty-edit" onsubmit={(e) => apply(e, r.itemId, r.quantity)}>
              <input type="number" min="1" max="99" step="1" autocomplete="off" value={textOf(r.itemId, r.quantity)} oninput={(e) => (texts[r.itemId] = e.currentTarget.value)} aria-label={app.name('items', r.itemId)} aria-describedby="qty-help" disabled={app.busy} />
              <button type="submit" class="btn" disabled={app.busy}>{app.t.write.apply}</button>
            </form>
          {:else}
            <span class="val num">{formatNumber(r.quantity, app.lang)}</span>
          {/if}
          {#if canAdd && isRemovable(r.category, r.itemId)}
            <button type="button" class="btn rm" onclick={() => remove(r.slot)} disabled={app.busy} aria-label="{app.t.write.removeButton} {app.name('items', r.itemId)}">{app.t.write.removeButton}</button>
          {/if}
        </li>
      {/each}
      {#if canEdit || message}
        <li class="row qty-note" id="qty-help" aria-live="polite">
          <span class={app.editError ? 'warn' : ''}>{message ?? app.t.write.qtyRange}</span>
        </li>
      {/if}
    </ul>
    {#if canAdd}
      <aside class="add-panel">
        <form class="add" onsubmit={add}>
          <label class="pane-label" for="add-search">{app.t.write.addTitle}</label>
          <input id="add-search" type="search" autocomplete="off" placeholder={app.t.write.addSearch} bind:value={query} disabled={app.busy} />
          <ul class="picker" role="listbox" aria-label={app.t.write.addTitle}>
            {#each candidates as id (id)}
              <li role="option" aria-selected={pick === id}>
                <button type="button" class={["pick", pick === id && "on"]} onclick={() => (pick = id)} disabled={app.busy}>
                  <GameIcon name={inventoryIcon(CAT[filter as AddCategory], id)} size="1.6rem" /><span class="truncate">{app.name('items', id)}</span>
                </button>
              </li>
            {:else}
              <li class="none">{app.t.write.addNone}</li>
            {/each}
          </ul>
          {#if addRange[1] > 1}
            <input type="number" min={addRange[0]} max={addRange[1]} step="1" class="addq" bind:value={addText} aria-label={app.t.common.quantity} disabled={app.busy} />
          {/if}
          <button type="submit" class="btn" disabled={app.busy || pick === null}>{app.t.write.addButton}</button>
          <span class="pane-label">{app.t.write.addHint}</span>
        </form>
      </aside>
    {/if}
    </div>
  {/if}
</div>

<style>
  .rm { margin-left: 0.6rem; }
  .split { display: block; }
  .split.with-add { display: grid; grid-template-columns: minmax(0, 1fr) minmax(16rem, 22rem); gap: 1.2rem; align-items: start; }
  .add-panel { position: sticky; top: 0.5rem; padding: 0.6rem 0.8rem; border: 1px solid var(--accent); background: rgb(0 10 50 / 0.45); }
  @media (max-width: 900px) { .split.with-add { grid-template-columns: minmax(0, 1fr); } .add-panel { position: static; } }
  .add { display: flex; flex-direction: column; gap: 0.4rem; align-items: flex-start; }
  .add input[type='search'], .addq { font: inherit; color: var(--warm); background: rgb(0 10 50 / 0.7); border: 1px solid var(--accent); padding: 0.1rem 0.5rem; }
  .add input[type='search'] { width: 100%; }
  .addq { width: 5rem; text-align: right; }
  .picker { list-style: none; padding: 0; margin: 0; width: 100%; max-height: min(26rem, 50vh); overflow-y: auto; }
  .picker .none { color: var(--muted); padding: 0.2rem 0.5rem; }
  .pick { display: flex; align-items: center; gap: 0.6rem; width: 100%; text-align: left; font: inherit; color: inherit; background: transparent; border: 0; padding: 0.1rem 0.5rem; }
  .pick:hover, .pick.on { background: rgb(30 120 255 / 0.45); }
  .pick:focus-visible, .add input:focus-visible { outline: 2px solid #fff; outline-offset: 1px; }
  .qty-edit { display: flex; align-items: center; gap: 0.6rem; }
  .qty-edit input { width: 5rem; text-align: right; font: inherit; font-variant-numeric: tabular-nums; color: var(--warm);
    background: rgb(0 10 50 / 0.7); border: 1px solid var(--accent); padding: 0.1rem 0.5rem; }
  .qty-edit input:focus-visible { outline: 2px solid #fff; outline-offset: 1px; }
  .qty-note { font-size: 1.15rem; color: var(--muted); min-height: 0; }
  .qty-note .warn { color: var(--warm); }
</style>
