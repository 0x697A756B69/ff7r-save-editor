<script lang="ts">
  import { portrait, star } from '../portraits';

  import { app } from '../state.svelte';

  /** `w` and `h` are CSS lengths; `size` is a shortcut for a square in px. */
  let { id, size, w, h, dim = false, label = '' }: { id: number; size?: number; w?: string; h?: string; dim?: boolean; label?: string } = $props();
  const width = $derived(w ?? `${size ?? 96}px`);
  const height = $derived(h ?? `${size ?? 96}px`);
  const src = $derived(app.portraitOf(id));

  const gid = $props.id();
  const p = $derived(portrait(id));
</script>

<div class="portrait" style:width style:height style:opacity={dim ? 0.4 : 1} style:filter={dim ? 'grayscale(0.8)' : 'none'}>
{#if src}
  <img {src} alt={label} class="h-full w-full object-cover object-top" draggable="false" />
{:else}
<svg
  width="100%"
  height="100%"
  viewBox="0 0 120 120"
  preserveAspectRatio="xMidYMid slice"
  role="img"
  aria-label={label}
>
  <defs>
    <linearGradient id="bg-{gid}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color={p.color} stop-opacity="0.9" />
      <stop offset="1" stop-color="#091015" />
    </linearGradient>
  </defs>
  <rect x="0" y="0" width="120" height="120" fill="url(#bg-{gid})" />
  <g fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" opacity="0.92">
    {#if p.emblem === 'spikes'}
      <polygon points={star(8, 40, 17)} fill="#fff" fill-opacity="0.18" />
      <circle cx="60" cy="60" r="8" fill="#fff" />
    {:else if p.emblem === 'ring'}
      <circle cx="60" cy="60" r="34" />
      <circle cx="60" cy="60" r="14" fill="#fff" fill-opacity="0.9" />
      <path d="M60 14v18M60 88v18M14 60h18M88 60h18" />
    {:else if p.emblem === 'chevrons'}
      <path d="M28 54 60 30l32 24M28 84 60 60l32 24" />
    {:else if p.emblem === 'petals'}
      {#each [0, 60, 120, 180, 240, 300] as a (a)}
        <ellipse cx="60" cy="38" rx="10" ry="18" transform="rotate({a} 60 60)" fill="#fff" fill-opacity="0.22" />
      {/each}
      <circle cx="60" cy="60" r="7" fill="#fff" />
    {:else if p.emblem === 'flame'}
      <path d="M60 20C84 48 90 64 60 98 30 64 36 48 60 20Z" fill="#fff" fill-opacity="0.2" />
      <circle cx="60" cy="70" r="6" fill="#fff" />
    {:else if p.emblem === 'shuriken'}
      <polygon points={star(4, 42, 11)} fill="#fff" fill-opacity="0.2" />
      <circle cx="60" cy="60" r="6" fill="#fff" />
    {:else if p.emblem === 'blades'}
      <path d="M30 30 90 90M90 30 30 90" />
      <circle cx="60" cy="60" r="30" stroke-opacity="0.5" />
    {:else}
      <circle cx="60" cy="60" r="26" stroke-opacity="0.6" />
    {/if}
  </g>
</svg>
{/if}
</div>

<style>
  .portrait {
    position: relative;
    flex: none;
    overflow: hidden;
    border: 1px solid var(--line-hi);
    background: var(--bg);
  }
</style>
