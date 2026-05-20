<script lang="ts">
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import CircleCheck from '@lucide/svelte/icons/circle-check';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import { app } from '../state.svelte';
  import { fill } from '../i18n';
  import { formatNumber, formatPlayTime } from '../format';
  import PageHeader from '../components/PageHeader.svelte';
  import Portrait from '../components/Portrait.svelte';

  const slot = $derived(app.slot);
  const notes = $derived([...(app.save?.warnings ?? []), ...(app.save?.issues ?? [])]);
  const partyOf = (id: number) => slot?.chapter?.partyStatus[id];
  const statusName = (id: number) => {
    const s = partyOf(id);
    return s === undefined ? '' : app.partyStatus(s);
  };
  const members = $derived(slot?.characters.filter((c) => c.available) ?? []);
</script>

{#if !slot}
  <PageHeader title={app.save?.fileName ?? ''} />
  <p class="max-w-xl text-muted">{app.t.settingsFile}</p>
  <button type="button" onclick={() => app.close()} class="mt-5 inline-flex items-center gap-2 rounded-lg border border-line px-3 py-2 hover:border-accent">
    <FolderOpen size={17} /> {app.t.open.another}
  </button>
{:else}
  <PageHeader
    title={fill(app.t.overview.chapter, { n: slot.progress.chapterNumber })}
    sub={slot.progress.zoneName ?? undefined}
  >
    <button type="button" onclick={() => app.pick()} class="inline-flex items-center gap-2 rounded-lg border border-line px-3 py-1.5 text-sm hover:border-accent">
      <FolderOpen size={16} /> {app.t.open.another}
    </button>
  </PageHeader>

  <dl class="card mb-8 grid max-w-3xl grid-cols-2 gap-x-8 gap-y-4 p-5 sm:grid-cols-4">
    <div>
      <dt class="text-sm text-muted">{app.t.overview.gil}</dt>
      <dd class="num flex items-center gap-2 text-xl font-semibold text-warm">
        <span class="orb" style="--s: 14px; --c: var(--warm)"></span>{slot.gil === null ? '-' : formatNumber(slot.gil, app.lang)}
      </dd>
    </div>
    <div>
      <dt class="text-sm text-muted">{app.t.overview.playTime}</dt>
      <dd class="num text-xl font-semibold">{formatPlayTime(slot.progress.playTimeSeconds)}</dd>
    </div>
    <div>
      <dt class="text-sm text-muted">{app.t.overview.savedAt}</dt>
      <dd class="num font-medium">{slot.progress.savedAt}</dd>
    </div>
    <div>
      <dt class="text-sm text-muted">{app.t.overview.controlled}</dt>
      <dd class="font-medium">{app.name('characters', slot.progress.controlledCharacter)}</dd>
    </div>
  </dl>

  <h2 class="mb-3 text-lg font-semibold">{app.t.overview.party}</h2>
  <ul class="mb-8 flex flex-wrap gap-4">
    {#each members as c (c.id)}
      <li>
        <button
          type="button"
          onclick={() => { app.selectedCharacter = c.id; app.go('characters'); }}
          class="card flex w-36 flex-col items-center gap-2 p-3 transition-colors hover:border-accent"
        >
          <Portrait id={c.id} size={84} label={app.name('characters', c.id)} />
          <span class="font-display font-semibold">{app.name('characters', c.id)}</span>
          <span class="num text-center text-xs text-muted">{[`${app.t.common.level} ${c.level}`, statusName(c.id)].filter(Boolean).join(' · ')}</span>
        </button>
      </li>
    {/each}
  </ul>

  <h2 class="mb-3 text-lg font-semibold">{app.t.overview.notes}</h2>
  {#if notes.length === 0}
    <p class="flex items-center gap-2 text-muted"><CircleCheck size={17} class="text-accent" /> {app.t.overview.noNotes}</p>
  {:else}
    <ul class="max-w-2xl space-y-1 text-sm">
      {#each notes as n (n)}
        <li class="flex items-start gap-2"><TriangleAlert size={16} class="mt-0.5 shrink-0 text-warm" /> {n}</li>
      {/each}
    </ul>
  {/if}
{/if}
