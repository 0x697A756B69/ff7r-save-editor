<script lang="ts">
  import { app } from '../state.svelte';
  import { catalogs } from '../names';
  import { fill } from '../i18n';
  import { percent } from '../format';
  import PageHeader from '../components/PageHeader.svelte';

  const slot = $derived(app.slot);
  const n = $derived(slot?.progress.chapterNumber ?? 0);
  const chapterIds = $derived([...(catalogs.chapters?.keys() ?? [])].sort((a, b) => a - b));
  const members = $derived((slot?.characters ?? []).filter((c) => c.available));
  const statusOf = (id: number) => {
    const st = slot?.chapter?.partyStatus[id];
    return st === undefined ? '-' : app.partyStatus(st);
  };
</script>

<PageHeader title={app.t.progress.title} />

{#if slot}
  <section class="card mb-8 max-w-2xl p-5">
    <p class="text-sm text-muted">{app.t.progress.current}</p>
    <p class="font-display text-2xl font-semibold">{app.name('chapters', n)} <span class="text-base font-normal text-muted">{app.t.progress.of}</span></p>
    <div class="mt-3 h-2 overflow-hidden rounded-full bg-raised" role="progressbar" aria-valuenow={n} aria-valuemin={0} aria-valuemax={18}>
      <div class="h-full rounded-full bg-accent" style="width: {percent(n, 18)}%"></div>
    </div>
    {#if slot.progress.zoneName}<p class="mt-3 text-sm">{app.t.overview.zone} : {slot.progress.zoneName}</p>{/if}
  </section>

  <div class="grid max-w-4xl gap-8 lg:grid-cols-2">
    <section>
      <h2 class="mb-3 text-lg font-semibold">{app.t.progress.party}</h2>
      {#each members as c (c.id)}
        <div class="flex justify-between border-t border-line py-2 text-sm">
          <span>{app.name('characters', c.id)}</span>
          <span class="text-muted">{statusOf(c.id)}</span>
        </div>
      {/each}
      <h2 class="mt-6 mb-3 text-lg font-semibold">{app.t.progress.chapterBlock}</h2>
      <p class="text-sm text-muted">
        {slot.chapter ? (slot.chapter.isActive ? app.t.progress.active : app.t.progress.inactive) : app.t.progress.missing}
      </p>
    </section>
    <section>
      <h2 class="mb-3 text-lg font-semibold">{app.t.progress.chaptersList}</h2>
      <ol class="grid grid-cols-1 gap-1 text-sm sm:grid-cols-2">
        {#each chapterIds as id (id)}
          <li class="flex items-center gap-2 {id === n ? 'font-semibold text-ink' : id < n ? 'text-muted' : 'text-muted opacity-60'}">
            <span class="orb" style="--s: 10px; --c: {id <= n ? 'var(--accent)' : 'var(--line)'}"></span>
            {app.name('chapters', id)}
          </li>
        {/each}
      </ol>
    </section>
  </div>
{/if}

