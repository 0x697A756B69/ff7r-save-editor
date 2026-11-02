<script lang="ts">
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Archive from '@lucide/svelte/icons/archive';
  import FileSearch from '@lucide/svelte/icons/file-search';
  import { app } from '../state.svelte';

  /** `another` labels the file button for an already open save. */
  let { another = false }: { another?: boolean } = $props();
</script>

<ul class="actions" aria-label={app.t.open.actions}>
  <li>
    <button type="button" class="action primary" disabled={app.busy} onclick={() => app.pick()}>
      <FileSearch size={20} /> <span>{another ? app.t.open.another : app.t.open.button}</span>
    </button>
  </li>
  <li>
    <button type="button" class="action" onclick={() => app.openFolder('saves')}>
      <FolderOpen size={20} /> <span>{app.t.open.openSaves}</span>
    </button>
  </li>
  <li>
    <button type="button" class="action" onclick={() => app.openFolder('backups')}>
      <Archive size={20} /> <span>{app.t.open.openBackups}</span>
    </button>
  </li>
</ul>

<style>
  .actions { list-style: none; padding: 0; margin: 1rem 0 0; display: flex; flex-direction: column; gap: 0.2rem; max-width: 32rem; }
  .action {
    display: flex; align-items: center; gap: 0.9rem; width: 100%; min-height: 2.9rem; padding: 0 1rem;
    font-size: 1.3rem; color: #fff; text-align: left;
    background: var(--row); border: 0; border-bottom: 1px solid rgb(70 150 255 / 0.5);
  }
  .action :global(svg) { flex: none; color: #dfe9ff; }
  .action:hover:not(:disabled) { background: linear-gradient(90deg, rgb(10 40 110 / 0.9), var(--row)); }
  .action.primary {
    background: linear-gradient(90deg, #1c8dff 0%, rgb(28 130 255 / 0.75) 55%, rgb(28 130 255 / 0.25) 100%);
    box-shadow: inset 2px 0 0 var(--accent);
  }
  .action:focus-visible { outline: 2px solid #fff; outline-offset: -2px; }
  .action:disabled { opacity: 0.55; }
</style>
