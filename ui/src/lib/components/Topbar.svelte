<script lang="ts">
  import Search from '@lucide/svelte/icons/search';
  import Sun from '@lucide/svelte/icons/sun';
  import Moon from '@lucide/svelte/icons/moon';
  import Languages from '@lucide/svelte/icons/languages';
  import { app } from '../state.svelte';
  import { LANGS, type Lang } from '../i18n';
</script>

<header class="flex items-center gap-3 border-b border-line px-8 py-3">
  <label class="relative block max-w-xl flex-1">
    <span class="sr-only">{app.t.search}</span>
    <Search size={17} class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-muted" aria-hidden="true" />
    <input
      type="search"
      bind:value={app.query}
      placeholder={app.t.search}
      disabled={!app.save}
      class="w-full rounded-lg border border-line bg-surface py-2 pr-3 pl-9 text-sm placeholder:text-muted focus:border-accent focus:outline-none disabled:opacity-50"
    />
  </label>

  <div class="ml-auto flex items-center gap-2">
    {#if app.demo}
      <span class="rounded-md bg-raised px-2 py-1 text-xs text-muted" title={app.t.open.demo}>Demo</span>
    {/if}
    <label class="flex items-center gap-2 text-sm text-muted">
      <Languages size={17} aria-hidden="true" />
      <span class="sr-only">{app.t.language}</span>
      <select
        class="rounded-md border border-line bg-surface px-2 py-1 text-ink"
        value={app.lang}
        onchange={(e) => app.setLang(e.currentTarget.value as Lang)}
      >
        {#each LANGS as l (l)}
          <option value={l}>{l === 'fr' ? 'Français' : 'English'}</option>
        {/each}
      </select>
    </label>
    <button
      type="button"
      onclick={() => app.toggleTheme()}
      class="rounded-md border border-line bg-surface p-2 text-muted hover:text-ink"
      aria-label={app.theme === 'dark' ? app.t.theme.switchToLight : app.t.theme.switchToDark}
      title={app.theme === 'dark' ? app.t.theme.switchToLight : app.t.theme.switchToDark}
    >
      {#if app.theme === 'dark'}<Sun size={17} />{:else}<Moon size={17} />{/if}
    </button>
  </div>
</header>
