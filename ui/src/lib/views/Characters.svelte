<script lang="ts">
  import { app } from '../state.svelte';
  import { formatNumber, percent } from '../format';
  import { materiaColor } from '../portraits';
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

<div class="grid items-start gap-4 lg:grid-cols-[14rem_1fr]">
  <ul class="panel">
    {#each chars as c (c.id)}
      <li class="border-b border-line last:border-b-0">
        <button
          type="button"
          onclick={() => (app.selectedCharacter = c.id)}
          aria-pressed={current?.id === c.id}
          class="flex w-full items-center gap-3 border-l-4 p-2 text-left transition-colors
            {current?.id === c.id ? 'border-accent bg-raised' : 'border-transparent hover:bg-raised'}"
        >
          <Portrait id={c.id} w="48px" h="60px" dim={!c.available} label="" />
          <span class="min-w-0">
            <span class="block font-display text-xl leading-none font-semibold">{app.name('characters', c.id)}</span>
            <span class="num block text-xs text-muted">
              {c.available ? `${app.t.common.level} ${c.level}` : app.t.characters.unavailable}
            </span>
          </span>
        </button>
      </li>
    {/each}
  </ul>

  <section class="panel min-h-64 p-5">
    {#if !current}
      <p class="text-muted">{app.t.characters.pick}</p>
    {:else}
      <div class="mb-5 flex items-end gap-5">
        <Portrait id={current.id} w="9rem" h="12rem" dim={!current.available} label={app.name('characters', current.id)} />
        <div>
          <h2 class="text-4xl leading-none">{app.name('characters', current.id)}</h2>
          <p class="num mt-1 font-display text-xl text-muted">{app.t.common.level} {current.level} · {formatNumber(current.experience, app.lang)} {app.t.characters.xp}</p>
          <p class="mt-1 text-xs text-muted">{app.t.characters.portraitNote}</p>
        </div>
      </div>

      <div class="mb-6 grid max-w-xl gap-3">
        {#each [['hp', current.hpCurrent, current.hpMax, 'var(--hp)'], ['mp', current.mpCurrent, current.mpMax, 'var(--mp)']] as [k, v, mx, col] (k)}
          <div>
            <div class="mb-1 flex justify-between">
              <span class="font-display text-lg">{label(String(k))}</span>
              <span class="num font-display text-lg text-muted">{formatNumber(Number(v), app.lang)} / {formatNumber(Number(mx), app.lang)}</span>
            </div>
            <div class="bar"><i style="width: {percent(Number(v), Number(mx))}%; background: {col}"></i></div>
          </div>
        {/each}
      </div>

      <p class="rule-title">{app.t.characters.stats}</p>
      <dl class="mb-6 grid max-w-xl grid-cols-2 gap-x-8 sm:grid-cols-3">
        {#each stats as [k, v] (k)}
          <div class="flex justify-between border-t border-line py-1">
            <dt class="font-display text-lg text-muted">{label(k)}</dt><dd class="num font-display text-lg">{formatNumber(v, app.lang)}</dd>
          </div>
        {/each}
      </dl>

      <p class="rule-title">{app.t.characters.materiaOwned}</p>
      {#if owned.length === 0}
        <p class="text-sm text-muted">{app.t.common.none}</p>
      {:else}
        <ul class="flex flex-wrap gap-2">
          {#each owned as m (m.slot)}
            <li class="flex items-center gap-2 border border-line bg-bg py-1 pr-3 pl-1.5 text-sm">
              <span class="gem" style="--s: 18px; --c: {materiaColor(catalogs.materia?.get(m.itemId)?.category)}"></span>
              {app.name('materia', m.itemId)}
            </li>
          {/each}
        </ul>
      {/if}
    {/if}
  </section>
</div>
