<script lang="ts">
  import { app } from '../state.svelte';
  import { fill } from '../i18n';
  import PageHeader from '../components/PageHeader.svelte';
  import { materiaColor } from '../portraits';

  const order = ['items', 'weapons', 'materia', 'gear', 'progress'] as const;
  const grouped = $derived(order.map((g) => ({ g, hits: app.hits.filter((h) => h.group === g) })).filter((x) => x.hits.length > 0));
</script>

<PageHeader title={app.t.searchResults} sub={app.hits.length ? fill(app.t.common.count, { n: app.hits.length }) : undefined} />

{#if app.hits.length === 0}
  <p class="text-muted">{fill(app.t.noResults, { q: app.query.trim() })}</p>
{/if}

{#each grouped as { g, hits } (g)}
  <section class="mb-6 max-w-3xl">
    <p class="rule-title">{app.t.groups[g]}</p>
    <ul>
      {#each hits as h, i (g + i)}
        <li class="border-t border-line">
          <button type="button" onclick={() => app.go(h.section)} class="flex w-full items-baseline justify-between gap-4 px-2 py-1.5 text-left hover:bg-raised hover:text-accent">
            <span>{h.label}</span><span class="num text-muted">{h.detail}</span>
          </button>
        </li>
      {/each}
    </ul>
  </section>
{/each}
