<script lang="ts">
  import FlaskConical from '@lucide/svelte/icons/flask-conical';
  import KeyRound from '@lucide/svelte/icons/key-round';
  import Music from '@lucide/svelte/icons/music';
  import Coins from '@lucide/svelte/icons/coins';
  import { app } from '../state.svelte';
  import { CAT } from '../types';
  import { formatNumber } from '../format';
  import { parseQuantity } from '../edit';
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
  {#if rows.length === 0}
    <p class="px-4 text-[var(--muted)]">{app.t.common.empty}</p>
  {:else}
    <ul class="rows">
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
        </li>
      {/each}
      {#if canEdit || message}
        <li class="row qty-note" id="qty-help" aria-live="polite">
          <span class={app.editError ? 'warn' : ''}>{message ?? app.t.write.qtyRange}</span>
        </li>
      {/if}
    </ul>
  {/if}
</div>

<style>
  .qty-edit { display: flex; align-items: center; gap: 0.6rem; }
  .qty-edit input { width: 5rem; text-align: right; font: inherit; font-variant-numeric: tabular-nums; color: var(--warm);
    background: rgb(0 10 50 / 0.7); border: 1px solid var(--accent); padding: 0.1rem 0.5rem; }
  .qty-edit input:focus-visible { outline: 2px solid #fff; outline-offset: 1px; }
  .qty-note { font-size: 1.15rem; color: var(--muted); min-height: 0; }
  .qty-note .warn { color: var(--warm); }
</style>
