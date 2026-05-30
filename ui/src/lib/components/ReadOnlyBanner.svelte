<script lang="ts">
  import Lock from '@lucide/svelte/icons/lock';
  import { app } from '../state.svelte';
</script>

<div role="status" class="flex items-center gap-2 border-b border-line bg-raised px-6 py-1 text-sm">
  <Lock size={14} class="text-warm" aria-hidden="true" />
  <strong class="font-display text-base font-semibold text-warm">{app.t.readOnly}</strong>
  <span class="text-muted">{app.t.readOnlyHint}</span>
  <span class="ml-auto hidden text-xs text-muted md:inline">{app.t.about.unofficialShort}</span>
</div>
