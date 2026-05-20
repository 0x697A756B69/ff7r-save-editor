<script lang="ts">
  import { portrait, star } from '../portraits';

  let { id, size = 96, dim = false, label = '' }: { id: number; size?: number; dim?: boolean; label?: string } = $props();

  const gid = $props.id();
  const p = $derived(portrait(id));
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 120 120"
  role="img"
  aria-label={label}
  style:opacity={dim ? 0.4 : 1}
  style:filter={dim ? 'grayscale(0.8)' : 'none'}
>
  <defs>
    <linearGradient id="bg-{gid}" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color={p.color} stop-opacity="0.9" />
      <stop offset="1" stop-color="#0d1020" />
    </linearGradient>
  </defs>
  <rect x="2" y="2" width="116" height="116" rx="26" fill="url(#bg-{gid})" />
  <rect x="2" y="2" width="116" height="116" rx="26" fill="none" stroke={p.color} stroke-opacity="0.7" stroke-width="2" />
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
