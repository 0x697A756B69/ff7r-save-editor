<script lang="ts">
  import { app } from '../state.svelte';
  import { formatNumber, percent } from '../format';
  import PageHeader from '../components/PageHeader.svelte';
  import SocketRow from '../components/SocketRow.svelte';
  import Portrait from '../components/Portrait.svelte';

  const slot = $derived(app.slot);
  const chars = $derived((slot?.characters ?? []).filter((c) => c.id <= 6));
  const current = $derived(
    chars.find((c) => c.id === app.selectedCharacter && c.available) ??
      chars.find((c) => c.id === slot?.progress.controlledCharacter && c.available) ??
      chars.find((c) => c.available) ??
      null,
  );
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
  const fmt = (n: number) => formatNumber(n, app.lang);
</script>

<PageHeader title={app.t.gear.title} sub={current ? app.name('characters', current.id) : undefined} />

{#if !current}
  <p class="text-muted">{app.t.common.empty}</p>
{:else}
  <div class="grid items-start gap-4 lg:grid-cols-[14rem_minmax(0,1fr)] xl:grid-cols-[14rem_minmax(0,1fr)_18rem]">
    <!-- Character rail -->
    <section class="panel" aria-label={app.t.gear.party}>
      <ul>
        {#each chars as c (c.id)}
          <li class="border-b border-line last:border-b-0">
            <button
              type="button"
              disabled={!c.available}
              onclick={() => (app.selectedCharacter = c.id)}
              aria-pressed={current.id === c.id}
              class="flex w-full items-center gap-3 border-l-4 p-2 text-left transition-colors
                {current.id === c.id ? 'border-accent bg-raised' : 'border-transparent hover:bg-raised'} {c.available ? '' : 'cursor-default'}"
            >
              <Portrait id={c.id} w="48px" h="60px" dim={!c.available} />
              <span class="min-w-0 flex-1">
                <span class="block font-display text-xl leading-none font-semibold {current.id === c.id ? 'text-accent' : ''}">{app.name('characters', c.id)}</span>
                {#if c.available}
                  <span class="num block text-sm text-muted">{app.t.common.level} {c.level}</span>
                  <span class="bar mt-1 block"><i class="bg-hp" style="width: {percent(c.hpCurrent, c.hpMax)}%"></i></span>
                {:else}
                  <span class="block text-sm text-muted">{app.t.characters.unavailable}</span>
                {/if}
              </span>
            </button>
          </li>
        {/each}
      </ul>
    </section>

    <!-- Slots -->
    <section class="panel min-w-0">
      <div class="flex">
        <Portrait id={current.id} w="11rem" h="14rem" label={app.name('characters', current.id)} />
        <div class="flex min-w-0 flex-1 flex-col justify-end border-b border-line px-4 py-3">
          <h2 class="text-4xl leading-none">{app.name('characters', current.id)}</h2>
          <p class="num mt-1 font-display text-xl text-muted">{app.t.common.level} {current.level}</p>
        </div>
      </div>

      <div class="divide-y divide-line">
        <div class="px-4 py-3">
          <p class="rule-title">{app.t.gear.weapon}</p>
          <p class="font-display text-2xl leading-tight font-medium">{weapon ? app.name('weapons', weapon.itemId) : app.t.common.none}</p>
          {#if weapon}
            <div class="mt-3"><SocketRow cells={weaponSockets} label={app.t.gear.materiaSlots} /></div>
            <p class="mt-2 text-xs text-muted">
              <abbr title={app.t.gear.estimatedTip} class="cursor-help no-underline">{app.t.gear.estimated}</abbr>
            </p>
          {/if}
        </div>

        <div class="px-4 py-3">
          <p class="rule-title">{app.t.gear.armorOne}</p>
          <p class="font-display text-2xl leading-tight font-medium">{armor ? app.name('armor', armor.itemId) : app.t.common.none}</p>
          <div class="mt-3"><SocketRow cells={protectionSockets} label={app.t.gear.protectionSockets} /></div>
          <p class="mt-2 text-xs text-muted">
            <abbr title={app.t.gear.unconfirmedTip} class="cursor-help no-underline">{app.t.gear.unconfirmed}</abbr>
          </p>
        </div>

        <div class="px-4 py-3">
          <p class="rule-title">{app.t.gear.accessory}</p>
          <p class="font-display text-2xl leading-tight font-medium">{accessory ? app.name('accessories', accessory.itemId) : app.t.common.none}</p>
        </div>
      </div>
    </section>

    <!-- Status -->
    <section class="panel min-w-0 p-4 lg:col-span-2 xl:col-span-1">
      <p class="rule-title">{app.t.gear.status}</p>
      <div class="mb-3 flex items-baseline justify-between">
        <span class="font-display text-lg text-muted">{app.t.common.level}</span>
        <span class="num font-display text-4xl leading-none font-semibold">{current.level}</span>
      </div>
      {#each [['hp', current.hpCurrent, current.hpMax, 'bg-hp'], ['mp', current.mpCurrent, current.mpMax, 'bg-mp']] as [k, v, mx, cls] (k)}
        <div class="mb-3">
          <div class="flex items-baseline justify-between">
            <span class="font-display text-lg">{label(String(k))}</span>
            <span class="num font-display text-xl">{fmt(Number(v))}<span class="ml-1 text-muted">/ {fmt(Number(mx))}</span></span>
          </div>
          <div class="bar"><i class={String(cls)} style="width: {percent(Number(v), Number(mx))}%"></i></div>
        </div>
      {/each}
      <div class="mb-4 flex items-baseline justify-between border-t border-line pt-2">
        <span class="font-display text-lg">{app.t.characters.xp}</span>
        <span class="num font-display text-xl">{fmt(current.experience)}</span>
      </div>

      <p class="rule-title">{app.t.characters.stats}</p>
      <dl>
        {#each stats as [k, v] (k)}
          <div class="flex items-baseline justify-between border-b border-line py-1 last:border-b-0">
            <dt class="font-display text-lg text-muted">{label(k)}</dt>
            <dd class="num font-display text-xl">{fmt(v)}</dd>
          </div>
        {/each}
      </dl>
    </section>
  </div>
{/if}
