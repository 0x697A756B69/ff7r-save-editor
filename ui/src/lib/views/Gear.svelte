<script lang="ts">
  import { app } from '../state.svelte';
  import { formatNumber, percent } from '../format';
  import GameIcon from '../components/GameIcon.svelte';
  import { gearIcon, materiaIcon, statIcon } from '../icons';
  import { gearInfo, socketCount } from '../gearinfo';
  import MenuList from '../components/MenuList.svelte';
  import SocketRow from '../components/SocketRow.svelte';
  import { editableSockets, freeMateria, offerableWeapons, isWeaponRemovable, weaponUser } from '../edit';
  import { catalogs, allNames } from '../names';
  import { matches } from '../search';

  const slot = $derived(app.slot);
  const current = $derived(app.current);
  const eq = $derived(slot?.equipment.find((e) => e.character === current?.id) ?? null);
  const weapon = $derived(slot?.weapons.find((w) => w.slot === eq?.weaponRef && w.itemId > 0) ?? null);
  const inv = (ref: number | undefined) => slot?.inventory.find((i) => i.slot === ref && i.itemId > 0) ?? null;
  const armor = $derived(inv(eq?.armorRef));
  const accessory = $derived(inv(eq?.accessoryRef));

  const weaponInfo = $derived(gearInfo(weapon?.itemId, app.lang));
  const armorInfo = $derived(gearInfo(armor?.itemId, app.lang));
  const accessoryInfo = $derived(gearInfo(accessory?.itemId, app.lang));

  /**
   * Materia of the weapon, in socket order; null for an empty socket. The count is the real capacity (base + bought
   * MATERIA_UP nodes, spec 05 Q35), or the old estimate for a weapon outside the table; filled positions are always drawn.
   */
  const capacity = $derived(weapon ? editableSockets(weapon.itemId, weaponInfo?.baseSockets ?? 0, weapon.upgradeNodes, weapon.materiaSlotRefs) : 0);
  const weaponSockets = $derived.by(() => {
    const refs = weapon?.materiaSlotRefs ?? [];
    const cells = refs.map((r) => (r >= 0 ? (slot?.materia.find((m) => m.slot === r && m.itemId > 0) ?? null) : null));
    const last = cells.reduce((acc, m, i) => (m ? i : acc), -1);
    const count = socketCount(capacity, last);
    return cells.slice(0, count).concat(Array(Math.max(0, count - cells.length)).fill(null));
  });
  /** Socket editing (weapon only, narrow scope): shown only while writing is on and the file is safe to write. */
  const canEdit = $derived(app.writeEnabled && !!app.save?.writable && !!weapon);
  const editable = $derived(capacity);
  const socketOptions = $derived(Array.from({ length: editable }, (_, i) => {
    const ref = weapon?.materiaSlotRefs[i] ?? -1;
    const m = ref >= 0 ? slot?.materia.find((x) => x.slot === ref && x.itemId > 0) : undefined;
    return { pos: i, label: `${i + 1} - ${m ? app.name('materia', m.itemId) : app.t.gear.noMateria}`, filled: !!m };
  }));
  const free = $derived(slot ? freeMateria(slot) : []);
  let editPos = $state(0);
  let editMateria = $state('');
  const pos = $derived(Math.min(editPos, Math.max(0, editable - 1)));
  const errorText = (code: string) => (app.t.errors as Record<string, string>)[code] ?? app.t.errors.unknown;
  const message = $derived(app.editError ? errorText(app.editError.code) : app.notice);
  async function placeMateria(e: Event) {
    e.preventDefault();
    if (!weapon || editMateria === '') return;
    if (await app.setWeaponSocket(weapon.slot, pos, Number(editMateria))) editMateria = '';
  }
  async function unequip() {
    if (weapon) await app.setWeaponSocket(weapon.slot, pos, null);
  }
  /** Weapon list, add panel and remove button: only while writing is on and the file is safe to write. NOT verified in game. */
  const canManage = $derived(app.writeEnabled && !!app.save?.writable && !!slot);
  const ownedWeapons = $derived((slot?.weapons ?? []).filter((w) => w.itemId > 0 && weaponUser(w.itemId, w.slot, slot?.equipment ?? []) === current?.id));
  const isWorn = (w: number) => slot?.equipment.some((e) => e.weaponRef === w) ?? false;
  let wquery = $state('');
  let wpick = $state<number | null>(null);
  /** Weapons that can be added, filtered by the search text, grouped by character (order of the characters). */
  const wgroups = $derived.by(() => {
    if (!canManage || !slot) return [];
    const ids = offerableWeapons(slot).filter((id) => wquery.trim() === '' || matches([...allNames(catalogs.weapons, id), String(id)], wquery));
    const by = new Map<number, number[]>();
    for (const id of ids) {
      const c = catalogs.weapons?.get(id)?.character_id ?? -1;
      by.set(c, [...(by.get(c) ?? []), id]);
    }
    return [...by.entries()].sort((a, b) => a[0] - b[0]).map(([c, list]) => ({ c, list }));
  });
  async function addWeapon(e: Event) {
    e.preventDefault();
    if (wpick === null) return;
    if (await app.addWeapon(wpick)) { wpick = null; wquery = ''; }
  }
  /** Protection materia by stored socket position, same rule for the count. */
  const protectionSockets = $derived.by(() => {
    const list = current?.protectionMateria ?? [];
    const last = list.reduce((acc, m) => Math.max(acc, m.position), -1);
    const count = socketCount(armorInfo?.baseSockets ?? 0, last);
    return Array.from({ length: count }, (_, i) => list.find((m) => m.position === i) ?? null);
  });

  const stats = $derived(current ? ([
    ['attack', current.attack], ['magicAttack', current.magicAttack],
    ['defense', current.defense], ['magicDefense', current.magicDefense],
    ['strength', current.strength], ['magic', current.magic],
    ['vitality', current.vitality], ['spirit', current.spirit], ['luck', current.luck],
  ] as const) : []);
  const label = (k: string) => (app.t.characters as Record<string, string>)[k] ?? k;
  const fmt = (n: number) => formatNumber(n, app.lang);
  const items = $derived(app.party.map((c) => ({ id: c.id, label: app.name('characters', c.id), disabled: !c.available })));
  let sel = $state<string | number | null>(null);
  $effect(() => { sel = app.current?.id ?? null; });
  $effect(() => { if (typeof sel === 'number') app.selectedCharacter = sel; });
  const owned = $derived((slot?.materia ?? []).filter((m) => m.owner === current?.id && m.itemId > 0));
  const art = $derived(current ? app.portraitOf(current.id) : undefined);

  /** Stat chips of an item: only the non-zero ones, with the game's stat names as tooltips. */
  const chips = (i: ReturnType<typeof gearInfo>, keys: readonly ('attack' | 'magicAttack' | 'defense' | 'magicDefense')[]) =>
    keys.filter((k) => (i?.[k] ?? 0) > 0).map((k) => ({ k, icon: statIcon(k), label: label(k), value: i![k] }));

  const slots = $derived([
    { k: 'weapon', icon: weapon ? gearIcon('weapon', weapon.itemId) : undefined, title: app.t.gear.weapon,
      name: weapon ? app.name('weapons', weapon.itemId) : '-', chips: chips(weaponInfo, ['attack', 'magicAttack']), text: [] as string[] },
    { k: 'armor', icon: armor ? gearIcon('armor', armor.itemId) : undefined, title: app.t.gear.armorOne,
      name: armor ? app.name('armor', armor.itemId) : '-', chips: chips(armorInfo, ['defense', 'magicDefense']), text: [] as string[] },
    { k: 'accessory', icon: accessory ? gearIcon('accessory', accessory.itemId) : undefined, title: app.t.gear.accessory,
      name: accessory ? app.name('accessories', accessory.itemId) : '-', chips: [],
      text: accessory ? [...(accessoryInfo?.effects ?? []), ...(accessoryInfo?.description ? [accessoryInfo.description] : [])] : [] },
  ]);
</script>

<div class="col-left noline"><MenuList {items} bind:value={sel} /></div>

<div class="col-main gear">
  {#if current}
    <ul class="slots">
      {#each slots as s (s.k)}
        <li class="slot">
          <span class="diamond"><GameIcon name={s.icon} size="3.3rem" /></span>
          <div class="slot-body">
            <div class="slot-head">
              <p class="slot-name" title={s.title}>{s.name}</p>
              {#if s.chips.length}
                <ul class="chips">
                  {#each s.chips as c (c.k)}
                    <li title={c.label}><GameIcon name={c.icon} size="1.6rem" /><span class="num">{c.value}</span></li>
                  {/each}
                </ul>
              {/if}
            </div>
            <div class="slot-sub">
              {#if s.k === 'weapon' && weapon}<SocketRow cells={weaponSockets} label={app.t.gear.materiaSlots} />
              {:else if s.k === 'armor' && armor}<SocketRow cells={protectionSockets} label={app.t.gear.protectionSockets} />
              {:else if s.text.length}<div class="slot-text">{#each s.text as t, i (i)}<p class={i < (accessoryInfo?.effects.length ?? 0) ? 'fx' : ''}>{t}</p>{/each}</div>
              {:else}<span class="slot-desc">{s.title}</span>{/if}
            </div>
          </div>
        </li>
      {/each}
    </ul>

    {#if canEdit && weapon}
      <form class="sock-edit" onsubmit={placeMateria} aria-label={app.t.write.socketTitle}>
        <label>{app.t.write.socketLabel}
          <select value={pos} onchange={(e) => (editPos = Number(e.currentTarget.value))} aria-describedby="sock-help" disabled={app.busy || editable === 0}>
            {#each socketOptions as o (o.pos)}<option value={o.pos}>{o.label}</option>{/each}
          </select>
        </label>
        <label>{app.t.write.socketMateria}
          <select bind:value={editMateria} aria-describedby="sock-help" disabled={app.busy || free.length === 0}>
            <option value="">{free.length ? app.t.write.socketPick : app.t.write.socketNoneFree}</option>
            {#each free as m (m.slot)}<option value={String(m.slot)}>{app.name('materia', m.itemId)} ({app.t.common.level} {m.level})</option>{/each}
          </select>
        </label>
        <button type="submit" class="btn" disabled={app.busy || editMateria === ''}>{app.t.write.socketEquip}</button>
        <button type="button" class="btn" onclick={unequip} disabled={app.busy || !socketOptions[pos]?.filled}>{app.t.write.socketUnequip}</button>
        <p id="sock-help" class="sock-note" aria-live="polite"><span class={app.editError ? 'warn' : ''}>{message ?? app.t.write.socketRange}</span></p>
      </form>
    {/if}

    {#if canManage && slot}
      <div class="wsplit">
        <div class="wlist">
          <p class="cyan">{app.t.write.weaponsTitle}</p>
          <ul class="wrows">
            {#each ownedWeapons as w (w.slot)}
              <li>
                <GameIcon name={gearIcon('weapon', w.itemId)} size="1.8rem" />
                <span class="truncate">{app.name('weapons', w.itemId)}{isWorn(w.slot) ? ` (${app.t.write.weaponWorn})` : ''}</span>
                <span class="dim num" title={app.t.write.weaponSocketsTip}>{app.t.write.weaponSockets.replace('{n}', String(editableSockets(w.itemId, gearInfo(w.itemId, app.lang)?.baseSockets ?? 0, w.upgradeNodes, w.materiaSlotRefs)))}</span>
                {#if isWeaponRemovable(slot, w)}
                  <button type="button" class="btn" onclick={() => app.removeWeapon(w.slot)} disabled={app.busy} aria-label="{app.t.write.removeButton} {app.name('weapons', w.itemId)}">{app.t.write.removeButton}</button>
                {/if}
              </li>
            {:else}
              <li class="dim">{app.t.common.none}</li>
            {/each}
          </ul>
        </div>
        <aside class="add-panel">
          <form class="add" onsubmit={addWeapon}>
            <label class="pane-label" for="weapon-add-search">{app.t.write.weaponAddTitle}</label>
            <input id="weapon-add-search" type="search" autocomplete="off" placeholder={app.t.write.weaponAddSearch} bind:value={wquery} disabled={app.busy} />
            <ul class="picker" role="listbox" aria-label={app.t.write.weaponAddTitle}>
              {#each wgroups as g (g.c)}
                <li class="group" role="presentation">{g.c >= 0 ? app.name('characters', g.c) : '-'}</li>
                {#each g.list as id (id)}
                  <li role="option" aria-selected={wpick === id}>
                    <button type="button" class={['pick', wpick === id && 'on']} onclick={() => (wpick = id)} disabled={app.busy}>
                      <GameIcon name={gearIcon('weapon', id)} size="1.6rem" /><span class="truncate">{app.name('weapons', id)}</span>
                    </button>
                  </li>
                {/each}
              {:else}
                <li class="none">{app.t.write.weaponAddNone}</li>
              {/each}
            </ul>
            <button type="submit" class="btn" disabled={app.busy || wpick === null}>{app.t.write.addButton}</button>
            <span class="pane-label">{app.t.write.weaponAddHint}</span>
            {#if app.editError || app.notice}<span class={['pane-label', app.editError && 'warn']} aria-live="polite">{message}</span>{/if}
          </form>
        </aside>
      </div>
    {/if}

    <h3 class="attr-title">{app.t.menu.attributes}</h3>
    <div class="attrs">
      <ul class="stat-rows">
        {#each stats as [k, v] (k)}
          <li><GameIcon name={statIcon(k)} size="1.5rem" /><span class="lbl">{label(k)}</span><span class="num">{fmt(v)}</span></li>
        {/each}
      </ul>
      <div class="attr-right">
        <p class="cyan">{app.t.characters.materiaOwned}</p>
        <ul>
          {#each owned as m (m.slot)}
            <li><GameIcon name={materiaIcon(m.itemId)} size="1.5rem" />{app.name('materia', m.itemId)}<span class="lv num">{m.level}</span></li>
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
      <span class="exp-val num">{fmt(current.experience)}<small>/ {app.t.menu.max}</small></span>
    </div>
    <div class="vit">
      <div><b>{app.t.characters.hp}</b><span class="num big">{fmt(current.hpCurrent)}</span><small class="num">/ {fmt(current.hpMax)}</small></div>
      <i class="vbar" style:--p={`${percent(current.hpCurrent, current.hpMax)}%`}></i>
      <div><b>{app.t.characters.mp}</b><span class="num big">{fmt(current.mpCurrent)}</span><small class="num">/ {fmt(current.mpMax)}</small></div>
      <i class="vbar" style:--p={`${percent(current.mpCurrent, current.mpMax)}%`}></i>
    </div>
  </aside>
{/if}

<style>
  .gear { padding-right: 20rem; padding-top: 0.2rem; }
  .slots { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 0; }
  .slot { height: 9rem; display: flex; align-items: stretch; gap: 1.2rem; }
  .slot > :global(.diamond) { align-self: flex-start; }
  .slot-body { flex: 1; margin-top: 0.3rem; min-width: 0; border-bottom: 1px solid var(--line-hi); padding-bottom: 0.25rem; display: flex; flex-direction: column; justify-content: flex-start; }
  .slot-head { display: flex; align-items: baseline; justify-content: space-between; gap: 1.5rem; }
  .slot-name { margin: 0; font-size: 2.6rem; line-height: 1.1; color: #fff; font-weight: 300; min-width: 0; }
  .chips { list-style: none; margin: 0; padding: 0; display: flex; gap: 1.4rem; flex: none; align-self: center; }
  .chips li { display: flex; align-items: center; gap: 0.5rem; font-size: 1.7rem; color: #fff; }
  .slot-text { font-size: 1.2rem; line-height: 1.25; color: var(--muted); }
  .slot-text p { margin: 0; }
  .slot-text .fx { color: var(--accent); font-size: 1.35rem; }
  .slot-sub { min-height: 2.4rem; display: flex; align-items: center; }
  .slot-desc { color: var(--accent); font-size: 1.25rem; }
  .attr-title { text-align: center; font-size: 1.7rem; color: #fff; margin: 0.2rem 0 0.2rem; border-bottom: 1px solid transparent;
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
  .sock-edit { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem 1rem; margin: 0.3rem 0 0.2rem; font-size: 1.2rem; color: var(--muted); }
  .sock-edit label { display: flex; align-items: center; gap: 0.4rem; }
  .sock-edit select { font: inherit; color: var(--warm); background: rgb(0 10 50 / 0.7); border: 1px solid var(--accent); padding: 0.1rem 0.4rem; max-width: 16rem; }
  .sock-edit select:focus-visible { outline: 2px solid #fff; outline-offset: 1px; }
  .sock-note { flex-basis: 100%; margin: 0; font-size: 1.1rem; }
  .sock-note .warn { color: var(--warm); }
  .wsplit { display: grid; grid-template-columns: minmax(0, 1fr) minmax(15rem, 18rem); gap: 1.2rem; align-items: start; margin: 0.4rem 0; }
  .wlist .cyan { color: var(--accent); margin: 0 0 0.2rem 0.8rem; font-size: 1.4rem; }
  .wrows { list-style: none; margin: 0; padding: 0; font-size: 1.4rem; }
  .wrows li { display: flex; align-items: center; gap: 0.6rem; min-height: 2.2rem; padding: 0 0.8rem; }
  .wrows li:nth-child(even) { background: rgb(30 80 160 / 0.5); }
  .wrows .btn { margin-left: auto; flex: none; }
  .wrows .num { white-space: nowrap; flex: none; }
  .add-panel { padding: 0.6rem 0.8rem; border: 1px solid var(--accent); background: rgb(0 10 50 / 0.45); }
  @media (max-width: 900px) { .wsplit { grid-template-columns: minmax(0, 1fr); } }
  .add { display: flex; flex-direction: column; gap: 0.4rem; align-items: flex-start; }
  .add input[type='search'] { width: 100%; font: inherit; color: var(--warm); background: rgb(0 10 50 / 0.7); border: 1px solid var(--accent); padding: 0.1rem 0.5rem; }
  .picker { list-style: none; padding: 0; margin: 0; width: 100%; max-height: min(22rem, 30vh); overflow-y: auto; }
  .picker .none { color: var(--muted); padding: 0.2rem 0.5rem; }
  .picker .group { color: var(--accent); padding: 0.2rem 0.5rem 0; font-size: 1.2rem; }
  .pick { display: flex; align-items: center; gap: 0.6rem; width: 100%; text-align: left; font: inherit; color: inherit; background: transparent; border: 0; padding: 0.1rem 0.5rem; }
  .pick:hover, .pick.on { background: rgb(30 120 255 / 0.45); }
  .pick:focus-visible, .add input:focus-visible { outline: 2px solid #fff; outline-offset: 1px; }
  .add .warn { color: var(--warm); }

  .charcard { position: absolute; z-index: 2; right: 0; top: 0; bottom: 0; width: 20rem; pointer-events: none; }
  .name-vert { position: absolute; right: 0.3rem; top: 2.2rem; writing-mode: vertical-rl; font-size: 4.4rem; line-height: 1; color: #fff; letter-spacing: 0.02em; }
  .card-art { position: absolute; right: 5.4rem; top: 1.2rem; width: 19rem; aspect-ratio: 1; object-fit: contain; object-position: top right;
    -webkit-mask-image: linear-gradient(180deg, #000 70%, transparent 100%); mask-image: linear-gradient(180deg, #000 70%, transparent 100%); }
  .charcard::before { /* diamond behind the level, with the diagonal rule of the game's status plate */
    content: ''; position: absolute; right: 4.1rem; bottom: 11.8rem; width: 5.2rem; height: 5.2rem; transform: rotate(45deg);
    border-left: 2px solid var(--accent); border-bottom: 2px solid var(--accent);
    background: linear-gradient(45deg, rgb(30 120 255 / 0.55), transparent 70%);
  }
  .charcard::after { content: ''; position: absolute; left: 0.6rem; bottom: 1.4rem; width: 4.2rem; height: 1px; background: var(--accent); transform-origin: left center; transform: rotate(-42deg); opacity: 0.8; }
  .lvl { position: absolute; right: 1.2rem; bottom: 8.4rem; width: 14rem; text-align: right; display: grid; justify-items: end; }
  .lvl-lbl { font-size: 1.25rem; }
  .lvl-num { font-size: 5rem; line-height: 0.95; font-weight: 300; }
  .exp-lbl { color: var(--accent); font-size: 1.2rem; }
  .exp-bar { width: 12rem; height: 3px; background: var(--accent); }
  .exp-val { font-size: 1.6rem; } .exp-val small { font-size: 1rem; margin-left: 0.4rem; }
  .vit { position: absolute; right: 1.2rem; bottom: 1rem; width: 15rem; display: grid; gap: 0.1rem; text-align: right; }
  .vit > div { display: flex; justify-content: flex-end; align-items: baseline; gap: 0.5rem; }
  .vit b { font-weight: 300; font-size: 1.3rem; margin-right: auto; }
  .vit .big { font-size: 2.5rem; line-height: 1; }
  .vit small { font-size: 1.1rem; }
  .vbar { display: block; height: 2px; background: linear-gradient(90deg, var(--accent) var(--p), rgb(70 150 255 / 0.4) var(--p)); }
</style>
