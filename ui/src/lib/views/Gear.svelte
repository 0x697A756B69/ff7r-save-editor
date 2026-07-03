<script lang="ts">
  import Sword from '@lucide/svelte/icons/sword';
  import Shield from '@lucide/svelte/icons/shield';
  import Gem from '@lucide/svelte/icons/gem';
  import Wand from '@lucide/svelte/icons/wand-sparkles';
  import ShieldHalf from '@lucide/svelte/icons/shield-half';
  import Dumbbell from '@lucide/svelte/icons/dumbbell';
  import Sparkles from '@lucide/svelte/icons/sparkles';
  import Heart from '@lucide/svelte/icons/heart';
  import Star from '@lucide/svelte/icons/star';
  import Clover from '@lucide/svelte/icons/clover';
  import { app } from '../state.svelte';
  import { formatNumber, percent } from '../format';
  import { materiaColor } from '../portraits';
  import { catalogs } from '../names';
  import MenuList from '../components/MenuList.svelte';
  import SocketRow from '../components/SocketRow.svelte';

  const slot = $derived(app.slot);
  const current = $derived(app.current);
  const eq = $derived(slot?.equipment.find((e) => e.character === current?.id) ?? null);
  const weapon = $derived(slot?.weapons.find((w) => w.slot === eq?.weaponRef && w.itemId > 0) ?? null);
  const inv = (ref: number | undefined) => slot?.inventory.find((i) => i.slot === ref && i.itemId > 0) ?? null;
  const armor = $derived(inv(eq?.armorRef));
  const accessory = $derived(inv(eq?.accessoryRef));

  /** Materia of the weapon, in socket order; null for an empty socket. The real socket count is not in the save. */
  const weaponSockets = $derived.by(() => {
    const refs = weapon?.materiaSlotRefs ?? [];
    const cells = refs.map((r) => (r >= 0 ? (slot?.materia.find((m) => m.slot === r && m.itemId > 0) ?? null) : null));
    const last = cells.reduce((acc, m, i) => (m ? i : acc), -1);
    const count = Math.max(2, last + 1 + ((last + 1) % 2));
    return cells.slice(0, count).concat(Array(Math.max(0, count - cells.length)).fill(null));
  });
  /** Protection materia by stored socket position; the socket count is unknown, so pad to a pair. */
  const protectionSockets = $derived.by(() => {
    const list = current?.protectionMateria ?? [];
    const last = list.reduce((acc, m) => Math.max(acc, m.position), -1);
    const count = Math.max(2, last + 1 + ((last + 1) % 2));
    return Array.from({ length: count }, (_, i) => list.find((m) => m.position === i) ?? null);
  });

  const stats = $derived(current ? [
    ['attack', current.attack, Sword], ['magicAttack', current.magicAttack, Wand],
    ['defense', current.defense, Shield], ['magicDefense', current.magicDefense, ShieldHalf],
    ['strength', current.strength, Dumbbell], ['magic', current.magic, Sparkles],
    ['vitality', current.vitality, Heart], ['spirit', current.spirit, Star], ['luck', current.luck, Clover],
  ] as const : []);
  const label = (k: string) => (app.t.characters as Record<string, string>)[k] ?? k;
  const fmt = (n: number) => formatNumber(n, app.lang);
  const items = $derived(app.party.map((c) => ({ id: c.id, label: app.name('characters', c.id), disabled: !c.available })));
  let sel = $state<string | number | null>(null);
  $effect(() => { sel = app.current?.id ?? null; });
  $effect(() => { if (typeof sel === 'number') app.selectedCharacter = sel; });
  const owned = $derived((slot?.materia ?? []).filter((m) => m.owner === current?.id && m.itemId > 0));
  const art = $derived(current ? app.portraitOf(current.id) : undefined);

  const slots = $derived([
    { k: 'weapon', icon: Sword, title: app.t.gear.weapon, name: weapon ? app.name('weapons', weapon.itemId) : '-' },
    { k: 'armor', icon: Shield, title: app.t.gear.armorOne, name: armor ? app.name('armor', armor.itemId) : '-' },
    { k: 'accessory', icon: Gem, title: app.t.gear.accessory, name: accessory ? app.name('accessories', accessory.itemId) : '-' },
  ] as const);
</script>

<div class="col-left noline"><MenuList {items} bind:value={sel} /></div>

<div class="col-main gear">
  {#if current}
    <ul class="slots">
      {#each slots as s (s.k)}
        <li class="slot">
          <span class="diamond"><s.icon size={26} aria-hidden="true" /></span>
          <div class="slot-body">
            <p class="slot-name" title={s.title}>{s.name}</p>
            <div class="slot-sub">
              {#if s.k === 'weapon' && weapon}<SocketRow cells={weaponSockets} label={app.t.gear.materiaSlots} />
              {:else if s.k === 'armor' && armor}<SocketRow cells={protectionSockets} label={app.t.gear.protectionSockets} />
              {:else}<span class="slot-desc">{s.title}</span>{/if}
            </div>
          </div>
        </li>
      {/each}
    </ul>

    <h3 class="attr-title">{app.t.menu.attributes}</h3>
    <div class="attrs">
      <ul class="stat-rows">
        {#each stats as [k, v, I] (k)}
          <li><I class="ico" aria-hidden="true" /><span class="lbl">{label(k)}</span><span class="num">{fmt(v)}</span></li>
        {/each}
      </ul>
      <div class="attr-right">
        <p class="cyan">{app.t.characters.materiaOwned}</p>
        <ul>
          {#each owned as m (m.slot)}
            <li><span class="gem" style="--s: 1rem; --c: {materiaColor(catalogs.materia?.get(m.itemId)?.category)}"></span>{app.name('materia', m.itemId)}<span class="lv num">{m.level}</span></li>
          {/each}
          {#if owned.length === 0}<li class="dim">{app.t.common.none}</li>{/if}
        </ul>
      </div>
    </div>
  {/if}
</div>

{#if current}
  <aside class="charcard" aria-label={app.name('characters', current.id)}>
    <div class="name-vert">{app.name('characters', current.id)}</div>
    {#if art}<img class="card-art" src={art} alt="" draggable="false" />{/if}
    <div class="lvl">
      <span class="lvl-lbl">{app.t.menu.level}</span>
      <span class="lvl-num num">{current.level}</span>
      <span class="exp-lbl">{app.t.menu.exp}</span>
      <i class="exp-bar"></i>
      <span class="exp-val num">{fmt(current.experience)}<small> / {app.t.menu.max}</small></span>
    </div>
    <div class="vit">
      <div><b>{app.t.characters.hp}</b><span class="num big">{fmt(current.hpCurrent)}</span><small class="num">/ {fmt(current.hpMax)}</small></div>
      <i class="vbar" style="--p: {percent(current.hpCurrent, current.hpMax)}%"></i>
      <div><b>{app.t.characters.mp}</b><span class="num big">{fmt(current.mpCurrent)}</span><small class="num">/ {fmt(current.mpMax)}</small></div>
      <i class="vbar" style="--p: {percent(current.mpCurrent, current.mpMax)}%"></i>
    </div>
  </aside>
{/if}

<style>
  .gear { padding-right: 20rem; padding-top: 0.2rem; }
  .slots { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 0; }
  .slot { height: 9.1rem; display: flex; align-items: flex-start; gap: 1.2rem; }
  .slot-body { flex: 1; margin-top: 0.3rem; min-width: 0; border-bottom: 1px solid var(--line-hi); padding-bottom: 0.25rem; }
  .slot-name { margin: 0; font-size: 2.6rem; line-height: 1.1; color: #fff; font-weight: 300; }
  .slot-sub { min-height: 2.4rem; display: flex; align-items: center; }
  .slot-desc { color: var(--accent); font-size: 1.25rem; }
  .attr-title { text-align: center; font-size: 1.7rem; color: #fff; margin: -1.4rem 0 0.2rem; border-bottom: 1px solid transparent;
    background: linear-gradient(90deg, transparent, var(--line-hi), transparent) bottom / 12rem 1px no-repeat; padding-bottom: 0.3rem; }
  .attrs { display: grid; grid-template-columns: 24rem 1fr; gap: 0; }
  .stat-rows { list-style: none; margin: 0; padding: 0; border-right: 1px solid var(--line-hi); }
  .stat-rows li { display: flex; align-items: center; gap: 0.7rem; height: 2rem; padding: 0 1.2rem 0 0.4rem; font-size: 1.5rem; color: var(--accent); }
  .stat-rows li:nth-child(odd) { background: rgb(30 80 160 / 0.5); }
  .stat-rows .lbl { flex: 1; }
  .stat-rows .num { color: #fff; }
  .stat-rows :global(.ico) { width: 1.4rem; height: 1.4rem; }
  .attr-right { padding-left: 1.5rem; font-size: 1.5rem; }
  .attr-right ul { list-style: none; margin: 0; padding: 0; }
  .attr-right li { display: flex; align-items: center; gap: 0.6rem; height: 2rem; padding: 0 0.8rem; }
  .attr-right li:nth-child(even) { background: rgb(30 80 160 / 0.5); }
  .attr-right .cyan { color: var(--accent); margin: 0 0 0 0.8rem; }
  .attr-right .lv { margin-left: auto; }
  .dim { color: var(--muted); }

  .charcard { position: absolute; z-index: 2; right: 0; top: 0; bottom: 0; width: 20rem; pointer-events: none; }
  .name-vert { position: absolute; right: 0.3rem; top: 2.2rem; writing-mode: vertical-rl; font-size: 4.4rem; line-height: 1; color: #fff; letter-spacing: 0.02em; }
  .card-art { position: absolute; right: 5.4rem; top: 1.2rem; width: 19rem; aspect-ratio: 1; object-fit: contain; object-position: top right;
    -webkit-mask-image: linear-gradient(180deg, #000 70%, transparent 100%); mask-image: linear-gradient(180deg, #000 70%, transparent 100%); }
  .charcard::before { /* diamond behind the level, with the diagonal rule of the game's status plate */
    content: ''; position: absolute; right: 1.6rem; bottom: 7.6rem; width: 9rem; height: 9rem; transform: rotate(45deg);
    border-left: 2px solid var(--accent); border-bottom: 2px solid var(--accent);
    background: linear-gradient(45deg, rgb(30 120 255 / 0.55), transparent 70%);
  }
  .charcard::after { content: ''; position: absolute; left: 0.6rem; bottom: 1.4rem; width: 12rem; height: 1px; background: var(--accent); opacity: 0.5; transform-origin: left center; transform: rotate(-42deg); opacity: 0.8; }
  .lvl { position: absolute; right: 1.2rem; bottom: 8.4rem; width: 14rem; text-align: right; display: grid; justify-items: end; }
  .lvl-lbl { font-size: 1.25rem; }
  .lvl-num { font-size: 5rem; line-height: 0.95; font-weight: 300; }
  .exp-lbl { color: var(--accent); font-size: 1.2rem; }
  .exp-bar { width: 12rem; height: 3px; background: var(--accent); }
  .exp-val { font-size: 1.6rem; } .exp-val small { font-size: 1rem; }
  .vit { position: absolute; right: 1.2rem; bottom: 1rem; width: 15rem; display: grid; gap: 0.1rem; text-align: right; }
  .vit > div { display: flex; justify-content: flex-end; align-items: baseline; gap: 0.5rem; }
  .vit b { font-weight: 300; font-size: 1.3rem; margin-right: auto; }
  .vit .big { font-size: 2.5rem; line-height: 1; }
  .vit small { font-size: 1.1rem; }
  .vbar { display: block; height: 2px; background: linear-gradient(90deg, var(--accent) var(--p), rgb(70 150 255 / 0.4) var(--p)); }
</style>
