<script lang="ts">
  import { app } from '../state.svelte';
  import { catalogs } from '../names';
  import { CAT } from '../types';
  import { formatNumber } from '../format';
  import PageHeader from '../components/PageHeader.svelte';

  const slot = $derived(app.slot);
  const weapons = $derived((slot?.weapons ?? []).filter((w) => w.itemId > 0));
  const armor = $derived((slot?.inventory ?? []).filter((i) => i.category === CAT.armor && i.itemId > 0));
  const accessories = $derived((slot?.inventory ?? []).filter((i) => i.category === CAT.accessory && i.itemId > 0));
  const ownerOf = (itemId: number) => catalogs.weapons?.get(itemId)?.character_id;
  const invName = (ref: number, kind: 'armor' | 'accessories') => {
    const it = slot?.inventory.find((i) => i.slot === ref);
    return it ? app.name(kind, it.itemId) : app.t.common.none;
  };
  const weaponName = (ref: number) => {
    const w = slot?.weapons.find((x) => x.slot === ref);
    return w ? app.name('weapons', w.itemId) : app.t.common.none;
  };
  const equipped = $derived((slot?.equipment ?? []).filter((e) => slot?.characters.find((c) => c.id === e.character)?.available));
</script>

<PageHeader title={app.t.gear.title} />

<h2 class="mb-3 text-lg font-semibold">{app.t.gear.equipped}</h2>
<div class="card mb-8 max-w-4xl overflow-x-auto">
  <table class="w-full text-sm">
    <thead class="text-left text-muted">
      <tr>
        <th class="px-4 py-2 font-medium">{app.t.nav.characters}</th>
        <th class="px-4 py-2 font-medium">{app.t.gear.weapon}</th>
        <th class="px-4 py-2 font-medium">{app.t.gear.armorOne}</th>
        <th class="px-4 py-2 font-medium">{app.t.gear.accessory}</th>
      </tr>
    </thead>
    <tbody>
      {#each equipped as e (e.character)}
        <tr class="border-t border-line">
          <td class="px-4 py-2 font-medium">{app.name('characters', e.character)}</td>
          <td class="px-4 py-2">{weaponName(e.weaponRef)}</td>
          <td class="px-4 py-2">{invName(e.armorRef, 'armor')}</td>
          <td class="px-4 py-2">{invName(e.accessoryRef, 'accessories')}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<div class="grid max-w-4xl gap-8 lg:grid-cols-2">
  <section>
    <h2 class="mb-3 text-lg font-semibold">{app.t.gear.weapons}</h2>
    {#each weapons as w (w.slot)}
      <div class="flex items-baseline justify-between border-t border-line py-2 text-sm">
        <span>{app.name('weapons', w.itemId)}</span>
        <span class="text-muted">{#if ownerOf(w.itemId) !== undefined}{app.name('characters', ownerOf(w.itemId) ?? 0)}{/if}</span>
      </div>
    {:else}
      <p class="text-muted">{app.t.common.empty}</p>
    {/each}
  </section>
  <section>
    <h2 class="mb-3 text-lg font-semibold">{app.t.gear.armor}</h2>
    {#each armor as a (a.slot)}
      <div class="flex justify-between border-t border-line py-2 text-sm">
        <span>{app.name('armor', a.itemId)}</span><span class="num text-muted">{formatNumber(a.quantity, app.lang)}</span>
      </div>
    {:else}
      <p class="text-muted">{app.t.common.empty}</p>
    {/each}
    <h2 class="mt-6 mb-3 text-lg font-semibold">{app.t.gear.accessories}</h2>
    {#each accessories as a (a.slot)}
      <div class="flex justify-between border-t border-line py-2 text-sm">
        <span>{app.name('accessories', a.itemId)}</span><span class="num text-muted">{formatNumber(a.quantity, app.lang)}</span>
      </div>
    {:else}
      <p class="text-muted">{app.t.common.empty}</p>
    {/each}
  </section>
</div>
