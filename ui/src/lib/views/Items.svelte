<script lang="ts">
  import { app } from '../state.svelte';
  import { CAT } from '../types';
  import { formatNumber } from '../format';
  import PageHeader from '../components/PageHeader.svelte';
  import Chips from '../components/Chips.svelte';

  let filter = $state('consumable');
  const groups = $derived.by(() => {
    const inv = (app.slot?.inventory ?? []).filter((i) => i.itemId > 0);
    const by = (cat: number) => inv.filter((i) => i.category === cat);
    return {
      consumable: by(CAT.consumable),
      keyItem: by(CAT.keyItem),
      music: by(CAT.music),
      currency: by(CAT.currency),
    };
  });
  const options = $derived(
    (['consumable', 'keyItem', 'music', 'currency'] as const).map((id) => ({
      id, label: app.t.items[id], count: groups[id].length,
    })),
  );
  const rows = $derived(groups[filter as keyof typeof groups] ?? []);
</script>

<PageHeader title={app.t.items.title} />
<div class="mb-5"><Chips {options} bind:value={filter} /></div>

{#if rows.length === 0}
  <p class="text-muted">{app.t.common.empty}</p>
{:else}
  <table class="w-full max-w-3xl text-sm">
    <thead class="text-left font-display text-lg text-muted">
      <tr><th class="py-1 font-medium">{app.t.common.name}</th><th class="py-1 text-right font-medium">{app.t.common.quantity}</th></tr>
    </thead>
    <tbody>
      {#each rows as r (r.slot)}
        <tr class="border-t border-line hover:bg-raised">
          <td class="px-2 py-1.5">{app.name('items', r.itemId)}</td>
          <td class="num px-2 py-1.5 text-right font-display text-lg">{formatNumber(r.quantity, app.lang)}</td>
        </tr>
      {/each}
    </tbody>
  </table>
{/if}
