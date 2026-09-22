<script lang="ts">
  import Lock from '@lucide/svelte/icons/lock';
  import PenLine from '@lucide/svelte/icons/pen-line';
  import X from '@lucide/svelte/icons/x';
  import { app } from '../state.svelte';
  import { LANGS, type Lang } from '../i18n';
  import type { Section } from '../types';
  import ConfirmWrite from './ConfirmWrite.svelte';

  const order: Section[] = ['overview', 'gear', 'characters', 'items', 'materia', 'progress', 'about'];
</script>

<nav class="topnav" aria-label="Sections">
  {#each order as id (id)}
    <button
      type="button"
      onclick={() => app.go(id)}
      aria-current={app.section === id && !app.searching ? 'page' : undefined}
    >{app.t.nav[id]}</button>
  {/each}
  <span class="tools">
    <input type="search" bind:value={app.query} placeholder={app.t.search.split(' ').slice(0, 2).join(' ') + '…'} disabled={!app.save} aria-label={app.t.search} />
    <select value={app.lang} aria-label={app.t.language} onchange={(e) => app.setLang(e.currentTarget.value as Lang)}>
      {#each LANGS as l (l)}<option value={l}>{l.toUpperCase()}</option>{/each}
    </select>
    {#if app.writeEnabled}
      <button type="button" class="flex items-center gap-1 text-[var(--warm)]" title={app.t.write.onHint} onclick={() => app.setWrite(false)}><PenLine size={13} aria-hidden="true" />{app.t.write.on}</button>
    {:else}
      <button type="button" class="flex items-center gap-1" title={app.t.readOnlyHint} disabled={!app.save?.writable} onclick={() => (app.confirmingWrite = true)}><Lock size={13} aria-hidden="true" />{app.t.readOnly}</button>
    {/if}
    {#if app.save}
      <button type="button" onclick={() => app.close()} aria-label="Close" title={app.save.fileName}><X size={15} /></button>
    {/if}
  </span>
</nav>
<ConfirmWrite bind:open={app.confirmingWrite} />
