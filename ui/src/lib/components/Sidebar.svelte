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
    { id: 'items', icon: Package },
    { id: 'materia', icon: Gem },
    { id: 'gear', icon: Swords },
    { id: 'characters', icon: Users },
    { id: 'progress', icon: Route },
    { id: 'about', icon: Info },
  ] as const satisfies readonly { id: Section; icon: unknown }[];
</script>

<aside class="flex min-h-0 flex-col border-r border-line bg-surface px-3 py-5">
  <div class="mb-6 flex items-center gap-3 px-2">
    <span class="orb" style="--s: 30px"></span>
    <span class="font-display text-lg leading-tight font-semibold">{app.t.appName}</span>
  </div>

  <nav class="flex flex-col gap-1" aria-label="Sections">
    {#each nav as item (item.id)}
      {@const Icon = item.icon}
      {@const active = app.section === item.id && !app.searching}
      <button
        type="button"
        onclick={() => app.go(item.id)}
        aria-current={active ? 'page' : undefined}
        class="flex items-center gap-3 rounded-lg px-3 py-2 text-left text-sm transition-colors
          {active ? 'bg-raised font-semibold text-ink shadow-[inset_3px_0_0_var(--accent)]' : 'text-muted hover:bg-raised hover:text-ink'}"
      >
        <Icon size={18} aria-hidden="true" />
        {app.t.nav[item.id]}
      </button>
    {/each}
  </nav>

  {#if app.save}
    <div class="mt-auto flex items-center gap-2 rounded-lg border border-line px-3 py-2 text-sm">
      <span class="min-w-0 flex-1 truncate" title={app.save.fileName}>{app.save.fileName}</span>
      <button type="button" class="text-muted hover:text-ink" onclick={() => app.close()} aria-label="Close">
        <X size={16} />
      </button>
    </div>
  {/if}
</aside>
