<script lang="ts">
  import { app } from '../state.svelte';
  import { formatNumber, percent } from '../format';
  import { portrait, materiaColor } from '../portraits';
  import { catalogs } from '../names';
  import PageHeader from '../components/PageHeader.svelte';
  import Portrait from '../components/Portrait.svelte';

  const chars = $derived((app.slot?.characters ?? []).filter((c) => c.id <= 6));
  const current = $derived(
    chars.find((c) => c.id === app.selectedCharacter) ?? chars.find((c) => c.available) ?? null,
  );
  const owned = $derived((app.slot?.materia ?? []).filter((m) => m.owner === current?.id && m.itemId > 0));
  const stats = $derived(
    current
      ? ([
          ['attack', current.attack], ['magicAttack', current.magicAttack],
          ['defense', current.defense], ['magicDefense', current.magicDefense],
          ['strength', current.strength], ['magic', current.magic],
          ['vitality', current.vitality], ['spirit', current.spirit], ['luck', current.luck],
        ] as const)
      : [],
  );
  const label = (k: string) => (app.t.characters as Record<string, string>)[k] ?? k;
</script>

<PageHeader title={app.t.characters.title} />

<div class="grid gap-6 lg:grid-cols-[18rem_1fr]">
  <ul class="grid grid-cols-2 gap-3 self-start lg:grid-cols-1">
    {#each chars as c (c.id)}
      <li>
        <button
          type="button"
          onclick={() => (app.selectedCharacter = c.id)}
          aria-pressed={current?.id === c.id}
          class="card flex w-full items-center gap-3 p-2.5 text-left transition-colors hover:border-accent
            {current?.id === c.id ? 'border-accent! shadow-[0_0_0_1px_var(--accent)]' : ''}"
        >
          <Portrait id={c.id} size={52} dim={!c.available} label="" />
          <span class="min-w-0">
            <span class="block font-display font-semibold">{app.name('characters', c.id)}</span>
            <span class="num block text-xs text-muted">
              {c.available ? `${app.t.common.level} ${c.level}` : app.t.characters.unavailable}
            </span>
          </span>
        </button>
      </li>
    {/each}
  </ul>

  <section class="card min-h-64 p-6">
    {#if !current}
      <p class="text-muted">{app.t.characters.pick}</p>
    {:else}
      <div class="mb-6 flex items-center gap-5">
        <Portrait id={current.id} size={128} dim={!current.available} label={app.name('characters', current.id)} />
        <div>
          <h2 class="text-3xl font-semibold" style="color: {portrait(current.id).color}">{app.name('characters', current.id)}</h2>
          <p class="num text-muted">{app.t.common.level} {current.level} · {formatNumber(current.experience, app.lang)} {app.t.characters.xp}</p>
          <p class="mt-1 text-xs text-muted">{app.t.characters.portraitNote}</p>
        </div>
      </div>

      <div class="mb-6 grid max-w-xl gap-3">
        {#each [['hp', current.hpCurrent, current.hpMax, '#3fcf7a'], ['mp', current.mpCurrent, current.mpMax, '#4f9bf0']] as [k, v, mx, col] (k)}
          <div>
            <div class="mb-1 flex justify-between text-sm">
              <span class="font-medium">{label(String(k))}</span>
              <span class="num text-muted">{formatNumber(Number(v), app.lang)} / {formatNumber(Number(mx), app.lang)}</span>
            </div>
            <div class="h-2 overflow-hidden rounded-full bg-raised">
              <div class="h-full rounded-full" style="width: {percent(Number(v), Number(mx))}%; background: {col}"></div>
            </div>
          </div>
        {/each}
      </div>

      <h3 class="mb-2 text-lg font-semibold">{app.t.characters.stats}</h3>
      <dl class="mb-6 grid max-w-xl grid-cols-2 gap-x-8 sm:grid-cols-3">
        {#each stats as [k, v] (k)}
          <div class="flex justify-between border-t border-line py-1.5 text-sm">
            <dt class="text-muted">{label(k)}</dt><dd class="num font-medium">{formatNumber(v, app.lang)}</dd>
          </div>
        {/each}
      </dl>

      <h3 class="mb-2 text-lg font-semibold">{app.t.characters.materiaOwned}</h3>
      {#if owned.length === 0}
        <p class="text-sm text-muted">{app.t.common.none}</p>
      {:else}
        <ul class="flex flex-wrap gap-2">
          {#each owned as m (m.slot)}
            <li class="flex items-center gap-2 rounded-full border border-line bg-bg py-1 pr-3 pl-1.5 text-sm">
              <span class="orb" style="--s: 18px; --c: {materiaColor(catalogs.materia?.get(m.itemId)?.category)}"></span>
              {app.name('materia', m.itemId)}
            </li>
          {/each}
        </ul>
      {/if}
    {/if}
  </section>
</div>
