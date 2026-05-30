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
  <section class="panel mb-6 max-w-2xl p-4">
    <p class="font-display text-lg text-muted">{app.t.progress.current}</p>
    <p class="font-display text-4xl leading-tight font-semibold">{app.name('chapters', n)} <span class="text-base font-normal text-muted">{app.t.progress.of}</span></p>
    <div class="bar mt-3" role="progressbar" aria-valuenow={n} aria-valuemin={0} aria-valuemax={18}>
      <i class="bg-accent" style="width: {percent(n, 18)}%"></i>
    </div>
    {#if slot.progress.zoneName}<p class="mt-3 text-sm">{app.t.overview.zone} : {slot.progress.zoneName}</p>{/if}
  </section>

  <div class="grid max-w-4xl gap-8 lg:grid-cols-2">
    <section>
      <p class="rule-title">{app.t.progress.party}</p>
      {#each members as c (c.id)}
        <div class="flex justify-between border-t border-line py-2 text-sm">
          <span>{app.name('characters', c.id)}</span>
          <span class="text-muted">{statusOf(c.id)}</span>
        </div>
      {/each}
      <p class="rule-title mt-6">{app.t.progress.chapterBlock}</p>
      <p class="text-sm text-muted">
        {slot.chapter ? (slot.chapter.isActive ? app.t.progress.active : app.t.progress.inactive) : app.t.progress.missing}
      </p>
    </section>
    <section>
      <p class="rule-title">{app.t.progress.chaptersList}</p>
      <ol class="grid grid-cols-1 gap-1 text-sm sm:grid-cols-2">
        {#each chapterIds as id (id)}
          <li class="flex items-center gap-2 {id === n ? 'font-semibold text-ink' : id < n ? 'text-muted' : 'text-muted opacity-60'}">
            <span class="gem" style="--s: 10px; --c: {id <= n ? 'var(--accent)' : 'var(--line)'}"></span>
            {app.name('chapters', id)}
          </li>
        {/each}
      </ol>
    </section>
  </div>
{/if}

