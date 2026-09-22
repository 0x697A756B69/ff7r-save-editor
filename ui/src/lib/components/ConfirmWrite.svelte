<script lang="ts">
  import { app } from '../state.svelte';

  let { open = $bindable(false) }: { open: boolean } = $props();
  let dlg = $state<HTMLDialogElement | null>(null);

  $effect(() => {
    if (!dlg) return;
    if (open && !dlg.open) dlg.showModal();
    else if (!open && dlg.open) dlg.close();
  });

  async function allow() {
    await app.setWrite(true);
    open = false;
  }
</script>

<dialog bind:this={dlg} aria-labelledby="write-title" onclose={() => (open = false)}>
  <h2 id="write-title">{app.t.write.confirmTitle}</h2>
  <p>{app.t.write.confirmText}</p>
  <div class="actions">
    <button type="button" class="btn" onclick={() => (open = false)}>{app.t.write.cancel}</button>
    <button type="button" class="btn go" onclick={allow}>{app.t.write.confirm}</button>
  </div>
</dialog>

<style>
  dialog { margin: auto; max-width: 34rem; padding: 1.6rem 1.8rem; color: #fff; border: 1px solid var(--accent);
    background: linear-gradient(160deg, #0e3aa8, #061a63); box-shadow: 0 0 0 100vmax rgb(0 5 30 / 0.6); }
  dialog::backdrop { background: transparent; }
  h2 { margin: 0 0 0.8rem; font-size: 2rem; font-weight: 300; }
  p { margin: 0 0 1.4rem; font-size: 1.4rem; line-height: 1.4; }
  .actions { display: flex; justify-content: flex-end; gap: 0.8rem; }
  .go { border-color: var(--warm); color: var(--warm); }
</style>
