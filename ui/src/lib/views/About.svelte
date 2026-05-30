<script lang="ts">
  import { app } from '../state.svelte';
  import { fill } from '../i18n';
  import PageHeader from '../components/PageHeader.svelte';
</script>

<PageHeader title={app.t.about.title} />

<div class="max-w-2xl space-y-5">
  <p class="font-display text-3xl leading-tight font-semibold">{app.t.about.unofficial}</p>
  <p class="text-muted">{app.t.about.trademarks}</p>

  <section class="panel p-4">
    <p class="rule-title">{app.t.about.readOnlyTitle}</p>
    <p class="text-muted">{app.t.about.readOnlyText}</p>
  </section>
  <section class="panel p-4">
    <p class="rule-title">{app.t.about.portraitsTitle}</p>
    <p class="mb-2 text-muted">{app.t.about.portraitsText}</p>
    <ul class="space-y-1 text-sm">
      <li>{app.t.about.portraitsDev}</li>
      <li>{app.t.about.portraitsProd}</li>
    </ul>
  </section>
  <section class="panel p-4">
    <p class="rule-title">{app.t.about.privacy}</p>
    <p class="text-muted">{fill(app.t.about.privacyText, { id: '<SteamID64>' })}</p>
  </section>
  <dl class="grid grid-cols-[auto_1fr] gap-x-6 gap-y-1 border-t border-line pt-3 font-display text-lg">
    <dt class="text-muted">{app.t.about.license}</dt><dd>Apache-2.0</dd>
    <dt class="text-muted">{app.t.about.version}</dt><dd class="num">0.0.1</dd>
  </dl>
</div>
