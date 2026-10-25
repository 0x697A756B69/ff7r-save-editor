<script lang="ts">
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Archive from '@lucide/svelte/icons/archive';
  import FileText from '@lucide/svelte/icons/file';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import { app } from '../state.svelte';
  import { fill } from '../i18n';
  import { formatSize } from '../format';
  import MenuList from '../components/MenuList.svelte';

  function fileLabel(name: string): string {
    const m = /^ff7remake(\d{3})\.sav$/i.exec(name);
    if (m) return fill(app.t.open.slot, { n: Number(m[1]) });
    if (/common/i.test(name)) return app.t.open.common;
    if (/device/i.test(name)) return app.t.open.device;
    return app.t.open.unknownFile;
  }
  const storeName = (s: string) => (app.t.open.store as Record<string, string>)[s] ?? app.t.open.store.other;
  const errorText = (code: string) => (app.t.errors as Record<string, string>)[code] ?? app.t.errors.unknown;
  const files = $derived(app.locations.flatMap((l) => l.files.map((f) => ({ ...f, loc: l }))));
  const items = $derived(files.map((f) => ({ id: f.handle, label: fileLabel(f.name), sub: formatSize(f.size), Icon: FileText })));
  let sel = $state<string | number | null>(null);
  $effect(() => { if (typeof sel === 'number' && !app.busy) void app.open(sel); });
</script>

<div class="col-left"><MenuList {items} bind:value={sel} /></div>
<div class="col-main">
  <h2 class="pane-title">{app.t.open.detected}</h2>
  <p class="pane-label max-w-[32rem]">{app.t.open.account}</p>
  {#if app.error}
    <div role="alert" class="row !max-w-[32rem] text-[var(--warm)]"><TriangleAlert size={20} /> <span class="text-[1.2rem]">{errorText(app.error.code)}</span></div>
  {/if}
  <ul class="rows">
    {#each app.locations as loc (loc.store + loc.account)}
      <li class="row"><span>{storeName(loc.store)}</span><span class="val !text-[1.2rem]"><code>{loc.account}</code></span></li>
    {/each}
    {#if app.locations.length === 0}<li class="row text-[var(--muted)]">{app.t.open.none}</li>{/if}
  </ul>
  <p class="mt-3 max-w-[32rem] px-1 text-[1.15rem] text-[var(--muted)]">{app.t.open.intro}</p>
  <div class="mt-4 flex flex-wrap gap-3">
    <button type="button" disabled={app.busy} onclick={() => app.pick()} class="btn btn-primary"><FolderOpen size={18} /> {app.t.open.button}</button>
    <button type="button" onclick={() => app.openFolder('saves')} class="btn"><FolderOpen size={18} /> {app.t.open.openSaves}</button>
    <button type="button" onclick={() => app.openFolder('backups')} class="btn"><Archive size={18} /> {app.t.open.openBackups}</button>
  </div>
  {#if app.editError}<p role="alert" class="mt-2 px-1 text-[1.15rem] text-[var(--warm)]">{errorText(app.editError.code)}</p>{/if}
  {#if app.demo}<p class="mt-3 px-1 text-[1.05rem] text-[var(--muted)]">{app.t.open.demo}</p>{/if}
</div>
