<script lang="ts">
  import { app } from '../state.svelte';
  import { formatNumber } from '../format';
  import GameIcon from '../components/GameIcon.svelte';
  import { materiaIcon, statIcon } from '../icons';
  import MenuList from '../components/MenuList.svelte';
  import Art from '../components/Art.svelte';
  import { parseCharacter, type CharacterValues } from '../edit';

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

  /** Editable only while writing is on and the file is safe to write. */
  const canEdit = $derived(app.writeEnabled && !!app.save?.writable);
  const fields = ['level', 'hpCurrent', 'hpMax', 'mpCurrent', 'mpMax', 'experience'] as const;
  let typed = $state<Partial<Record<keyof CharacterValues, string>>>({});
  let localMsg = $state<string | null>(null);
  const errorText = (code: string) => (app.t.errors as Record<string, string>)[code] ?? app.t.errors.unknown;
  const message = $derived(app.editError ? errorText(app.editError.code) : (localMsg ?? app.notice));
  // Typed values belong to one character: drop them when another one is shown.
  $effect(() => { void current?.id; typed = {}; localMsg = null; });
  const shown = (k: keyof CharacterValues) => typed[k] ?? String(current?.[k] ?? '');

  async function apply(e: Event) {
    e.preventDefault();
    localMsg = null;
    if (!current) return;
    const values = parseCharacter({
      level: shown('level'), hpCurrent: shown('hpCurrent'), hpMax: shown('hpMax'),
      mpCurrent: shown('mpCurrent'), mpMax: shown('mpMax'), experience: shown('experience'),
    });
    if (!values) { localMsg = app.t.write.charInvalid; return; }
    if (fields.every((k) => values[k] === current[k])) { localMsg = app.t.write.gilUnchanged; return; }
    if (await app.setCharacter(current.id, values)) typed = {};
  }
</script>

<div class="col-left">
  <MenuList {items} bind:value={sel} />
  <Art id={current?.id} />
</div>
<div class="col-main">
  {#if current}
    <h2 class="pane-title">{app.name('characters', current.id)}</h2>
    {#if canEdit}
      <form class="char-edit" onsubmit={apply}>
        <label>{app.t.common.level}
          <input class="n" type="number" min="1" max="50" step="1" autocomplete="off" value={shown('level')} oninput={(e) => (typed.level = e.currentTarget.value)} aria-describedby="char-help" disabled={app.busy} />
        </label>
        <label>{app.t.characters.hp}
          <input class="n" type="number" min="0" max="9999" step="1" autocomplete="off" value={shown('hpCurrent')} oninput={(e) => (typed.hpCurrent = e.currentTarget.value)} aria-describedby="char-help" disabled={app.busy} />
          /
          <input class="n" type="number" min="1" max="9999" step="1" autocomplete="off" value={shown('hpMax')} oninput={(e) => (typed.hpMax = e.currentTarget.value)} aria-describedby="char-help" aria-label={`${app.t.characters.hp} max`} disabled={app.busy} />
        </label>
        <label>{app.t.characters.mp}
          <input class="n" type="number" min="0" max="152" step="1" autocomplete="off" value={shown('mpCurrent')} oninput={(e) => (typed.mpCurrent = e.currentTarget.value)} aria-describedby="char-help" disabled={app.busy} />
          /
          <input class="n" type="number" min="0" max="152" step="1" autocomplete="off" value={shown('mpMax')} oninput={(e) => (typed.mpMax = e.currentTarget.value)} aria-describedby="char-help" aria-label={`${app.t.characters.mp} max`} disabled={app.busy} />
        </label>
        <label>{app.t.characters.xp}
          <input class="xp" type="number" min="0" max="1503489" step="1" autocomplete="off" value={shown('experience')} oninput={(e) => (typed.experience = e.currentTarget.value)} aria-describedby="char-help" disabled={app.busy} />
        </label>
        <button type="submit" class="btn" disabled={app.busy}>{app.t.write.apply}</button>
      </form>
      <p class="char-note {app.editError ? 'warn' : ''}" id="char-help" aria-live="polite">{message ?? app.t.write.charRange}</p>
    {:else}
      <p class="pane-label max-w-[32rem]">{app.t.common.level} {current.level}</p>
      <ul class="rows">
        <li class="row"><span>{app.t.characters.hp}</span><span class="val num">{fmt(current.hpCurrent)} / {fmt(current.hpMax)}</span></li>
        <li class="row"><span>{app.t.characters.mp}</span><span class="val num">{fmt(current.mpCurrent)} / {fmt(current.mpMax)}</span></li>
        <li class="row"><span>{app.t.characters.xp}</span><span class="val num">{fmt(current.experience)}</span></li>
      </ul>
    {/if}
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

<style>
  .char-edit { display: flex; flex-wrap: wrap; align-items: center; gap: 0.6rem 1.2rem; padding: 0.4rem 1rem; }
  .char-edit label { display: flex; align-items: center; gap: 0.4rem; font-size: 1.1rem; color: var(--muted); }
  .char-edit input { text-align: right; font: inherit; font-variant-numeric: tabular-nums; color: var(--warm);
    background: rgb(0 10 50 / 0.7); border: 1px solid var(--accent); padding: 0.1rem 0.5rem; }
  .char-edit .n { width: 5rem; }
  .char-edit .xp { width: 7.5rem; }
  .char-edit input:focus-visible { outline: 2px solid #fff; outline-offset: 1px; }
  .char-note { font-size: 1.15rem; color: var(--muted); padding: 0 1rem; max-width: 40rem; }
  .char-note.warn { color: var(--warm); }
</style>
