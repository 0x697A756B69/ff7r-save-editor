<script lang="ts">
  let { options, value = $bindable() }: { options: { id: string; label: string; count?: number }[]; value: string } = $props();
</script>

<div class="flex flex-wrap gap-2" role="group">
  {#each options as o (o.id)}
    <button
      type="button"
      aria-pressed={value === o.id}
      onclick={() => (value = o.id)}
      class="rounded-full border px-3 py-1 text-sm transition-colors
        {value === o.id ? 'border-accent bg-accent text-accent-ink' : 'border-line bg-surface text-muted hover:text-ink'}"
    >
      {o.label}{#if o.count !== undefined}<span class="num ml-1.5 opacity-70">{o.count}</span>{/if}
    </button>
  {/each}
</div>
