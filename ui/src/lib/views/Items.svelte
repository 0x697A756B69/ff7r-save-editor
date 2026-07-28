<script lang="ts">
  import FlaskConical from '@lucide/svelte/icons/flask-conical';
  import KeyRound from '@lucide/svelte/icons/key-round';
  import Music from '@lucide/svelte/icons/music';
  import Coins from '@lucide/svelte/icons/coins';
  import { app } from '../state.svelte';
  import { CAT } from '../types';
  import { formatNumber } from '../format';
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
        <li class="row"><GameIcon name={inventoryIcon(r.category, r.itemId)} size="2rem" /><span class="truncate">{app.name('items', r.itemId)}</span><span class="val num">{formatNumber(r.quantity, app.lang)}</span></li>
      {/each}
    </ul>
  {/if}
</div>
