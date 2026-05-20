<script lang="ts">
  import { app } from '../state.svelte';
  import { fill } from '../i18n';
  import PageHeader from '../components/PageHeader.svelte';
</script>

<PageHeader title={app.t.about.title} />

<div class="max-w-2xl space-y-6">
  <p class="font-display text-xl font-semibold">{app.t.about.unofficial}</p>
  <p class="text-muted">{app.t.about.trademarks}</p>

  <section>
    <h2 class="mb-1 text-lg font-semibold">{app.t.about.readOnlyTitle}</h2>
    <p class="text-muted">{app.t.about.readOnlyText}</p>
  </section>
  <section>
    <h2 class="mb-1 text-lg font-semibold">{app.t.about.privacy}</h2>
    <p class="text-muted">{fill(app.t.about.privacyText, { id: '<SteamID64>' })}</p>
  </section>
  <dl class="card grid grid-cols-[auto_1fr] gap-x-6 gap-y-1 p-4 text-sm">
    <dt class="text-muted">{app.t.about.license}</dt><dd>Apache-2.0</dd>
    <dt class="text-muted">{app.t.about.version}</dt><dd class="num">0.0.1</dd>
  </dl>
</div>
