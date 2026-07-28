<script lang="ts">
  import { iconUrl } from '../icons';
  /** Game icon by file stem; renders nothing without a name. `size` is a CSS length. */
  let { name, size = '1.6rem', title }: { name: string | undefined; size?: string; title?: string } = $props();
</script>

{#if name}
  <img class="gi" src={iconUrl(name)} alt="" {title} draggable="false" style:width={size} style:height={size} />
{/if}

<style>
  .gi { flex: none; object-fit: contain; display: block; }
</style>
