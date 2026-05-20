<script lang="ts">
  import type { Snippet } from 'svelte';
  let { title, sub, children }: { title: string; sub?: string; children?: Snippet } = $props();
</script>

<div class="mb-5 flex flex-wrap items-end gap-x-4 gap-y-1">
  <h1 class="text-3xl font-semibold">{title}</h1>
  {#if sub}<p class="pb-1 text-sm text-muted">{sub}</p>{/if}
  {#if children}<div class="ml-auto">{@render children()}</div>{/if}
</div>
