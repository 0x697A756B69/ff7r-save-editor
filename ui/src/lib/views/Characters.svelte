<script lang="ts">
  import { app } from '../state.svelte';
  import { formatNumber, percent } from '../format';
  import GameIcon from '../components/GameIcon.svelte';
  import { materiaIcon, statIcon } from '../icons';
  import MenuList from '../components/MenuList.svelte';
  import Portrait from '../components/Portrait.svelte';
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
</div>
<div class="col-main chars">
  {#if current}
    <section class="hero">
      <div class="hero-art"><Portrait id={current.id} w="100%" h="100%" label={app.name('characters', current.id)} /></div>
      <div class="hero-body">
        <header class="hero-head">
          <h2 class="pane-title hero-name">{app.name('characters', current.id)}</h2>
          <div class="lv" aria-label={`${app.t.common.level} ${current.level}`}>
            <span class="lv-lbl">{app.t.common.level}</span><span class="lv-num num">{current.level}</span>
          </div>
        </header>
        {#if canEdit}
          <form class="char-edit" onsubmit={apply}>
            <label class="f"><span class="cap">{app.t.common.level}</span>
              <input class="n" type="number" min="1" max="50" step="1" autocomplete="off" value={shown('level')} oninput={(e) => (typed.level = e.currentTarget.value)} aria-describedby="char-help" disabled={app.busy} />
            </label>
            <label class="f"><span class="cap">{app.t.characters.xp}</span>
              <input class="xp" type="number" min="0" max="1503489" step="1" autocomplete="off" value={shown('experience')} oninput={(e) => (typed.experience = e.currentTarget.value)} aria-describedby="char-help" disabled={app.busy} />
            </label>
            <label class="f hp"><span class="cap">{app.t.characters.hp}</span>
              <span class="pair">
                <input class="n" type="number" min="0" max="9999" step="1" autocomplete="off" value={shown('hpCurrent')} oninput={(e) => (typed.hpCurrent = e.currentTarget.value)} aria-describedby="char-help" disabled={app.busy} />
                <span class="sep">/</span>
                <input class="n" type="number" min="1" max="9999" step="1" autocomplete="off" value={shown('hpMax')} oninput={(e) => (typed.hpMax = e.currentTarget.value)} aria-describedby="char-help" aria-label={`${app.t.characters.hp} max`} disabled={app.busy} />
              </span>
            </label>
            <label class="f mp"><span class="cap">{app.t.characters.mp}</span>
              <span class="pair">
                <input class="n" type="number" min="0" max="152" step="1" autocomplete="off" value={shown('mpCurrent')} oninput={(e) => (typed.mpCurrent = e.currentTarget.value)} aria-describedby="char-help" disabled={app.busy} />
                <span class="sep">/</span>
                <input class="n" type="number" min="0" max="152" step="1" autocomplete="off" value={shown('mpMax')} oninput={(e) => (typed.mpMax = e.currentTarget.value)} aria-describedby="char-help" aria-label={`${app.t.characters.mp} max`} disabled={app.busy} />
              </span>
            </label>
            <button type="submit" class="btn apply" disabled={app.busy}>{app.t.write.apply}</button>
          </form>
          <p class="char-note {app.editError ? 'warn' : ''}" id="char-help" aria-live="polite">{message ?? app.t.write.charRange}</p>
        {:else}
          <div class="gauge hp">
            <span class="g-lbl">{app.t.characters.hp}</span>
            <span class="g-val num"><b>{fmt(current.hpCurrent)}</b><small>/ {fmt(current.hpMax)}</small></span>
            <i class="g-bar" style:--p={`${percent(current.hpCurrent, current.hpMax)}%`}></i>
          </div>
          <div class="gauge mp">
            <span class="g-lbl">{app.t.characters.mp}</span>
            <span class="g-val num"><b>{fmt(current.mpCurrent)}</b><small>/ {fmt(current.mpMax)}</small></span>
            <i class="g-bar" style:--p={`${percent(current.mpCurrent, current.mpMax)}%`}></i>
          </div>
          <div class="xpline">
            <span class="g-lbl">{app.t.characters.xp}</span>
            <span class="num">{fmt(current.experience)}</span>
          </div>
        {/if}
      </div>
    </section>

    <h3 class="sec-title">{app.t.characters.stats}</h3>
    <ul class="stat-grid">
      {#each stats as [k, v] (k)}
        <li><GameIcon name={statIcon(k)} size="1.6rem" /><span class="s-lbl">{label(k)}</span><span class="num s-val">{fmt(v)}</span></li>
      {/each}
    </ul>
    {#if owned.length}
      <h3 class="sec-title">{app.t.characters.materiaOwned}</h3>
      <ul class="stat-grid mat">
        {#each owned as m (m.slot)}
          <li><GameIcon name={materiaIcon(m.itemId)} size="1.8rem" /><span class="s-lbl">{app.name('materia', m.itemId)}</span><span class="num s-val">{app.t.common.level} {m.level}</span></li>
        {/each}
      </ul>
    {/if}
  {/if}
</div>

<style>
  .chars { padding-top: 0.2rem; }
  .hero { display: grid; grid-template-columns: minmax(12rem, 22rem) 1fr; gap: 1.6rem; padding: 1rem; background: var(--surface);
    border: 1px solid var(--line); border-left: 3px solid var(--accent); }
  .hero-art { min-height: 20rem; clip-path: polygon(0 0, 100% 0, 100% calc(100% - 2rem), calc(100% - 2rem) 100%, 0 100%); }
  .hero-art :global(.portrait) { border: 0; }
  .hero-body { display: flex; flex-direction: column; justify-content: center; gap: 1rem; min-width: 0; }
  .hero-head { display: flex; align-items: flex-end; justify-content: space-between; gap: 1rem;
    border-bottom: 1px solid var(--line-hi); padding-bottom: 0.4rem; }
  .hero-name { margin: 0; line-height: 1; }
  .lv { display: flex; align-items: baseline; gap: 0.6rem; color: var(--accent); }
  .lv-lbl { font-size: 1.2rem; text-transform: uppercase; letter-spacing: 0.12em; }
  .lv-num { font-size: 4.4rem; line-height: 0.9; font-weight: 300; color: #fff; }

  .gauge { display: grid; grid-template-columns: 3.5rem 1fr; grid-template-rows: auto auto; column-gap: 1rem; align-items: baseline; }
  .g-lbl { font-size: 1.2rem; letter-spacing: 0.12em; text-transform: uppercase; color: var(--accent); }
  .g-val { text-align: right; color: #fff; }
  .g-val b { font-weight: 300; font-size: 2.8rem; line-height: 1; }
  .g-val small { font-size: 1.3rem; margin-left: 0.5rem; color: var(--muted); }
  .g-bar { grid-column: 1 / -1; display: block; height: 0.7rem; margin-top: 0.2rem; background: rgb(0 10 50 / 0.7);
    border: 1px solid var(--line); position: relative; transform: skewX(-25deg); }
  .g-bar::after { content: ''; position: absolute; inset: 0; width: var(--p); }
  .gauge.hp .g-bar::after { background: linear-gradient(90deg, #2f9e4f, #9bf06b); box-shadow: 0 0 0.6rem rgb(120 240 110 / 0.5); }
  .gauge.mp .g-bar::after { background: linear-gradient(90deg, #1f6fd8, #55c8ff); box-shadow: 0 0 0.6rem rgb(80 190 255 / 0.5); }
  .xpline { display: flex; justify-content: space-between; align-items: baseline; font-size: 1.5rem; color: #fff;
    border-top: 1px solid var(--line); padding-top: 0.5rem; }

  .sec-title { font-size: 1.5rem; font-weight: 400; letter-spacing: 0.12em; text-transform: uppercase; color: var(--accent);
    margin: 1.4rem 0 0.4rem; padding-bottom: 0.3rem; border-bottom: 1px solid var(--line-hi); }
  .stat-grid { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(21rem, 1fr)); gap: 0.2rem 0.8rem; }
  .stat-grid li { display: flex; align-items: center; gap: 0.7rem; min-height: 2.6rem; padding: 0 1rem 0 0.5rem; font-size: 1.5rem; background: var(--row); color: var(--accent); }
  .stat-grid .s-lbl { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .stat-grid .s-val { color: #fff; }
  .stat-grid.mat .s-lbl { color: var(--ink); }

  .char-edit { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 0.8rem 1.4rem; }
  .char-edit .f { display: flex; flex-direction: column; gap: 0.2rem; }
  .char-edit .cap { font-size: 1.05rem; letter-spacing: 0.12em; text-transform: uppercase; color: var(--muted); }
  .char-edit .hp .cap { color: #9bf06b; }
  .char-edit .mp .cap { color: #55c8ff; }
  .char-edit .pair { display: flex; align-items: center; gap: 0.5rem; }
  .char-edit .sep { color: var(--muted); }
  .char-edit input { text-align: right; font: inherit; font-size: 1.4rem; font-variant-numeric: tabular-nums; color: var(--warm);
    background: rgb(0 10 50 / 0.7); border: 1px solid var(--accent); padding: 0.15rem 0.5rem; min-width: 0; }
  .char-edit .n { width: 6rem; }
  .char-edit .xp { width: 100%; }
  .char-edit input:focus-visible { outline: 2px solid #fff; outline-offset: 1px; }
  .char-edit .apply { grid-column: 1 / -1; justify-self: start; }
  .char-note { font-size: 1.15rem; color: var(--muted); margin: 0.2rem 0 0; max-width: 40rem; }
  .char-note.warn { color: var(--warm); }
  @media (max-width: 1000px) { .hero { grid-template-columns: 12rem 1fr; } .lv-num { font-size: 3.4rem; } }
</style>
