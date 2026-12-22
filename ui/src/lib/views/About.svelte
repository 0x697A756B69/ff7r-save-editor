<script lang="ts">
  import { app } from '../state.svelte';
  import { fill } from '../i18n';
  import MenuList from '../components/MenuList.svelte';

  let tab = $state<string | number | null>('app');
  const items = $derived([
    { id: 'app', label: app.t.about.title },
    { id: 'readonly', label: app.t.about.readOnlyTitle },
    { id: 'portraits', label: app.t.about.portraitsTitle },
    { id: 'privacy', label: app.t.about.privacy },
  ]);
  const body = $derived(
    tab === 'readonly' ? [app.t.about.readOnlyText]
    : tab === 'portraits' ? [app.t.about.portraitsText, app.t.about.portraitsDev, app.t.about.portraitsProd]
    : tab === 'privacy' ? [fill(app.t.about.privacyText, { id: '<SteamID64>' })]
    : [app.t.about.unofficial, app.t.about.trademarks],
  );
  const current = $derived(items.find((i) => i.id === tab)?.label ?? '');
</script>

<div class="col-left"><MenuList {items} bind:value={tab} /></div>
<div class="col-main">
  <h2 class="pane-title">{current}</h2>
  <ul class="rows mt-6 !max-w-[44rem]">
    {#each body as p, i (i)}
      <li class="row !h-auto py-3 !text-[1.3rem] leading-snug">{p}</li>
    {/each}
    {#if tab === 'app'}
      <li class="row"><span>{app.t.about.license}</span><span class="val">Apache-2.0</span></li>
      <li class="row"><span>{app.t.about.version}</span><span class="val num">0.0.3</span></li>
    {/if}
  </ul>
</div>
