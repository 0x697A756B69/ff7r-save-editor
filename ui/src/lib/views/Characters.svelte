<script lang="ts">
  import { app } from '../state.svelte';
  import { formatNumber } from '../format';
  import GameIcon from '../components/GameIcon.svelte';
  import { materiaIcon, statIcon } from '../icons';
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
  const stats = $derived(current ? ([
    ['attack', current.attack], ['magicAttack', current.magicAttack],
    ['defense', current.defense], ['magicDefense', current.magicDefense],
    ['strength', current.strength], ['magic', current.magic],
    ['vitality', current.vitality], ['spirit', current.spirit], ['luck', current.luck],
  ] as const) : []);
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
      {#each stats as [k, v] (k)}
        <li class="row"><GameIcon name={statIcon(k)} size="1.6rem" /><span>{label(k)}</span><span class="val num">{fmt(v)}</span></li>
      {/each}
    </ul>
    {#if owned.length}
      <h3 class="pane-title mt-6 !text-[1.9rem]">{app.t.characters.materiaOwned}</h3>
      <ul class="rows mt-1">
        {#each owned as m (m.slot)}
          <li class="row"><GameIcon name={materiaIcon(m.itemId)} size="1.8rem" />{app.name('materia', m.itemId)}<span class="val num">{app.t.common.level} {m.level}</span></li>
        {/each}
      </ul>
    {/if}
  {/if}
</div>
