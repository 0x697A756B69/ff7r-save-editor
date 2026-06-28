<script lang="ts">
  import { app } from '../state.svelte';
  /** User-supplied art of a character at the bottom of the left column; nothing without an image. */
  let { id, flip = true }: { id: number | null | undefined; flip?: boolean } = $props();
  const src = $derived(id === null || id === undefined ? undefined : app.portraitOf(id));
</script>

{#if src}
  <div class="art"><img {src} alt="" draggable="false" style:transform={flip ? 'scaleX(-1)' : 'none'} /></div>
{/if}

<style>
  .art { flex: 1; min-height: 0; margin-top: auto; display: flex; align-items: flex-end; justify-content: flex-start; overflow: visible; pointer-events: none; position: relative; z-index: 0;
    -webkit-mask-image: linear-gradient(180deg, #000 80%, transparent 100%); mask-image: linear-gradient(180deg, #000 80%, transparent 100%); }
  img { height: 100%; max-width: 135%; object-fit: contain; object-position: left bottom; margin-left: -1rem; }
</style>
