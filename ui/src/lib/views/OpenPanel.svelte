<script lang="ts">
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import FileText from '@lucide/svelte/icons/file';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import { app } from '../state.svelte';
  import { fill } from '../i18n';
  import { formatSize } from '../format';
  import PageHeader from '../components/PageHeader.svelte';

  function fileLabel(name: string): string {
    const m = /^ff7remake(\d{3})\.sav$/i.exec(name);
    if (m) return fill(app.t.open.slot, { n: Number(m[1]) });
    if (/common/i.test(name)) return app.t.open.common;
    if (/device/i.test(name)) return app.t.open.device;
    return app.t.open.unknownFile;
  }
  const storeName = (s: string) => (app.t.open.store as Record<string, string>)[s] ?? app.t.open.store.other;
  const errorText = (code: string) => (app.t.errors as Record<string, string>)[code] ?? app.t.errors.unknown;
</script>

<PageHeader title={app.t.open.title} />
<p class="mb-6 max-w-xl text-muted">{app.t.open.intro}</p>

{#if app.error}
  <div role="alert" class="mb-5 flex max-w-xl items-start gap-3 rounded-lg border border-warm/60 bg-raised p-3 text-sm">
    <TriangleAlert size={18} class="mt-0.5 shrink-0 text-warm" />
    <span>{errorText(app.error.code)}</span>
  </div>
{/if}

<div class="mb-8 max-w-2xl">
  <h2 class="mb-3 text-lg font-semibold">{app.t.open.detected}</h2>
  {#if app.locations.length === 0}
    <p class="text-muted">{app.t.open.none}</p>
  {/if}
  {#each app.locations as loc (loc.store + loc.account)}
    <section class="card mb-4 p-4">
      <p class="mb-3 text-sm text-muted">
        {storeName(loc.store)} · {app.t.open.account} <code class="text-ink">{loc.account}</code>
      </p>
      <ul class="grid gap-2 sm:grid-cols-2">
        {#each loc.files as f (f.handle)}
          <li>
            <button
              type="button"
              disabled={app.busy}
              onclick={() => app.open(f.handle)}
              class="flex w-full items-center gap-3 rounded-lg border border-line bg-bg px-3 py-2 text-left hover:border-accent disabled:opacity-60"
            >
              <FileText size={18} class="shrink-0 text-accent" aria-hidden="true" />
              <span class="min-w-0 flex-1">
                <span class="block font-medium">{fileLabel(f.name)}</span>
                <span class="block truncate text-xs text-muted">{f.name} · {formatSize(f.size)}</span>
              </span>
            </button>
          </li>
        {/each}
      </ul>
    </section>
  {/each}
</div>

<button
  type="button"
  disabled={app.busy}
  onclick={() => app.pick()}
  class="inline-flex items-center gap-2 rounded-lg bg-accent px-4 py-2 font-semibold text-accent-ink hover:brightness-110 disabled:opacity-60"
>
  <FolderOpen size={18} aria-hidden="true" />
  {app.t.open.button}
</button>
{#if app.demo}<p class="mt-4 text-sm text-muted">{app.t.open.demo}</p>{/if}
