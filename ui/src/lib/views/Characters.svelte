<script lang="ts">
  import Sword from '@lucide/svelte/icons/sword';
  import Wand from '@lucide/svelte/icons/wand-sparkles';
  import Shield from '@lucide/svelte/icons/shield';
  import ShieldHalf from '@lucide/svelte/icons/shield-half';
  import Dumbbell from '@lucide/svelte/icons/dumbbell';
  import Sparkles from '@lucide/svelte/icons/sparkles';
  import Heart from '@lucide/svelte/icons/heart';
  import Star from '@lucide/svelte/icons/star';
  import Clover from '@lucide/svelte/icons/clover';
  import { app } from '../state.svelte';
  import { formatNumber } from '../format';
  import { materiaColor } from '../portraits';
  import { catalogs } from '../names';
  import MenuList from '../components/MenuList.svelte';
  import Art from '../components/Art.svelte';

  const current = $derived(app.current);
  const items = $derived(app.party.map((c) => ({
    id: c.id, label: app.name('characters', c.id), sub: c.available ? `${app.t.common.level} ${c.level}` : app.t.characters.unavailable, disabled: !c.available,
  })));
  let sel = $state<string | number | null>(null);
  $effect(() => { sel = app.current?.id ?? null; });
  $effect(() => { if (typeof sel === 'number') app.selectedCharacter = sel; });
  const owned = $derived((app.slot?.materia ?? []).filter((m) => m.owner === current?.id && m.itemId > 0));
  const stats = $derived(current ? [
    ['attack', current.attack, Sword], ['magicAttack', current.magicAttack, Wand],
    ['defense', current.defense, Shield], ['magicDefense', current.magicDefense, ShieldHalf],
    ['strength', current.strength, Dumbbell], ['magic', current.magic, Sparkles],
    ['vitality', current.vitality, Heart], ['spirit', current.spirit, Star], ['luck', current.luck, Clover],
  ] as const : []);
  const label = (k: string) => (app.t.characters as Record<string, string>)[k] ?? k;
  const fmt = (n: number) => formatNumber(n, app.lang);
</script>

<div class="col-left">
  <MenuList {items} bind:value={sel} />
  <Art id={current?.id} />
</div>
<div class="col-main">
  {#if current}
    <h2 class="pane-title">{app.name('characters', current.id)}</h2>
    <p class="pane-label max-w-[32rem]">{app.t.common.level} {current.level}</p>
    <ul class="rows">
      <li class="row"><span>{app.t.characters.hp}</span><span class="val num">{fmt(current.hpCurrent)} / {fmt(current.hpMax)}</span></li>
      <li class="row"><span>{app.t.characters.mp}</span><span class="val num">{fmt(current.mpCurrent)} / {fmt(current.mpMax)}</span></li>
      <li class="row"><span>{app.t.characters.xp}</span><span class="val num">{fmt(current.experience)}</span></li>
    </ul>
    <h3 class="pane-title mt-6 !text-[1.9rem]">{app.t.characters.stats}</h3>
    <ul class="rows mt-1">
      {#each stats as [k, v, I] (k)}
        <li class="row"><I class="ico" aria-hidden="true" /><span>{label(k)}</span><span class="val num">{fmt(v)}</span></li>
      {/each}
    </ul>
    {#if owned.length}
      <h3 class="pane-title mt-6 !text-[1.9rem]">{app.t.characters.materiaOwned}</h3>
      <ul class="rows mt-1">
        {#each owned as m (m.slot)}
          <li class="row"><span class="gem" style="--s: 1.4rem; --c: {materiaColor(catalogs.materia?.get(m.itemId)?.category)}"></span>{app.name('materia', m.itemId)}<span class="val num">{app.t.common.level} {m.level}</span></li>
        {/each}
      </ul>
    {/if}
  {/if}
</div>
