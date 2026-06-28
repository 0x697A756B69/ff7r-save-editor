<script lang="ts">
  import type { Component } from 'svelte';
  interface Item { id: string | number; label: string; sub?: string; disabled?: boolean; Icon?: Component<{ size?: number }> }
  let { items, value = $bindable() }: { items: Item[]; value: string | number | null } = $props();
</script>

<ul class="menu-list">
  {#each items as it (it.id)}
    <li>
      <button type="button" class="menu-item" disabled={it.disabled} aria-current={value === it.id} onclick={() => (value = it.id)}>
        {#if it.Icon}<it.Icon size={22} />{/if}
        <span class="truncate">{it.label}</span>
        {#if it.sub}<span class="sub num">{it.sub}</span>{/if}
      </button>
    </li>
  {/each}
</ul>
