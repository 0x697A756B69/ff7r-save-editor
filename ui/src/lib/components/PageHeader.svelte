<script lang="ts">
  import type { Snippet } from 'svelte';
  let { title, sub, children }: { title: string; sub?: string; children?: Snippet } = $props();
</script>

<div class="band mb-4">
  <h1 class="text-[1.2rem] leading-none">{title}</h1>
  {#if sub}<span class="band-sub">{sub}</span>{/if}
  {#if children}<div class="ml-auto">{@render children()}</div>{/if}
</div>
