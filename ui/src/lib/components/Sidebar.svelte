<script lang="ts">
  import LayoutDashboard from '@lucide/svelte/icons/layout-dashboard';
  import Package from '@lucide/svelte/icons/package';
  import Gem from '@lucide/svelte/icons/gem';
  import Swords from '@lucide/svelte/icons/swords';
  import Users from '@lucide/svelte/icons/users';
  import Route from '@lucide/svelte/icons/route';
  import Info from '@lucide/svelte/icons/info';
  import X from '@lucide/svelte/icons/x';
  import { app } from '../state.svelte';
  import type { Section } from '../types';

  const nav = [
    { id: 'overview', icon: LayoutDashboard },
    { id: 'gear', icon: Swords },
    { id: 'characters', icon: Users },
    { id: 'items', icon: Package },
    { id: 'materia', icon: Gem },
    { id: 'progress', icon: Route },
    { id: 'about', icon: Info },
  ] as const satisfies readonly { id: Section; icon: unknown }[];
</script>

<aside class="flex min-h-0 flex-col border-r border-line bg-surface">
  <div class="border-b border-line px-4 py-3">
    <p class="font-display text-2xl leading-none font-bold tracking-wide text-accent">FF7R</p>
    <p class="font-display text-base leading-tight text-muted">{app.t.appName.replace(/^FF7R\s*/, '')}</p>
  </div>

  <nav class="flex flex-col py-2" aria-label="Sections">
    {#each nav as item (item.id)}
      {@const Icon = item.icon}
      {@const active = app.section === item.id && !app.searching}
      <button
        type="button"
        onclick={() => app.go(item.id)}
        aria-current={active ? 'page' : undefined}
        class="flex items-center gap-3 border-l-4 px-4 py-1.5 text-left font-display text-lg font-medium transition-colors
          {active ? 'border-accent bg-raised text-accent' : 'border-transparent text-muted hover:bg-raised hover:text-ink'}"
      >
        <Icon size={17} aria-hidden="true" />
        {app.t.nav[item.id]}
      </button>
    {/each}
  </nav>

  {#if app.save}
    <div class="mt-auto flex items-center gap-2 border-t border-line px-4 py-2 text-sm">
      <span class="min-w-0 flex-1 truncate font-display text-base" title={app.save.fileName}>{app.save.fileName}</span>
      <button type="button" class="text-muted hover:text-ink" onclick={() => app.close()} aria-label="Close">
        <X size={16} />
      </button>
    </div>
  {/if}
</aside>
