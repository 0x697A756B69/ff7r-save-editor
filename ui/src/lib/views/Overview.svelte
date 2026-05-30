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
  <button type="button" onclick={() => app.close()} class="btn mt-5">
    <FolderOpen size={17} /> {app.t.open.another}
  </button>
{:else}
  <PageHeader
    title={fill(app.t.overview.chapter, { n: slot.progress.chapterNumber })}
    sub={slot.progress.zoneName ?? undefined}
  >
    <button type="button" onclick={() => app.pick()} class="btn">
      <FolderOpen size={16} /> {app.t.open.another}
    </button>
  </PageHeader>

  <dl class="panel mb-6 grid max-w-4xl grid-cols-2 gap-x-8 gap-y-3 p-4 sm:grid-cols-4">
    <div>
      <dt class="font-display text-lg text-muted">{app.t.overview.gil}</dt>
      <dd class="num flex items-center gap-2 font-display text-3xl leading-none font-semibold text-warm">
        <span class="gem" style="--s: 14px; --c: var(--warm)"></span>{slot.gil === null ? '-' : formatNumber(slot.gil, app.lang)}
      </dd>
    </div>
    <div>
      <dt class="font-display text-lg text-muted">{app.t.overview.playTime}</dt>
      <dd class="num font-display text-3xl leading-none font-semibold">{formatPlayTime(slot.progress.playTimeSeconds)}</dd>
    </div>
    <div>
      <dt class="font-display text-lg text-muted">{app.t.overview.savedAt}</dt>
      <dd class="num font-display text-2xl leading-none">{slot.progress.savedAt}</dd>
    </div>
    <div>
      <dt class="font-display text-lg text-muted">{app.t.overview.controlled}</dt>
      <dd class="font-display text-2xl leading-none">{app.name('characters', slot.progress.controlledCharacter)}</dd>
    </div>
  </dl>

  <p class="rule-title max-w-4xl">{app.t.overview.party}</p>
  <ul class="mb-6 flex flex-wrap gap-3">
    {#each members as c (c.id)}
      <li>
        <button
          type="button"
          onclick={() => { app.selectedCharacter = c.id; app.go('characters'); }}
          class="panel flex w-40 flex-col gap-2 p-2 text-left transition-colors hover:border-accent"
        >
          <Portrait id={c.id} w="100%" h="11rem" label={app.name('characters', c.id)} />
          <span class="font-display text-2xl leading-none font-semibold">{app.name('characters', c.id)}</span>
          <span class="num text-sm text-muted">{[`${app.t.common.level} ${c.level}`, statusName(c.id)].filter(Boolean).join(' · ')}</span>
        </button>
      </li>
    {/each}
  </ul>

  <p class="rule-title max-w-4xl">{app.t.overview.notes}</p>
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
