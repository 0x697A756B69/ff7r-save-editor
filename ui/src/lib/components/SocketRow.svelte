<script lang="ts">
  import { app } from '../state.svelte';
  import GameIcon from './GameIcon.svelte';
  import { materiaIcon } from '../icons';

  interface Cell { itemId: number; level: number }
  interface Props { cells: (Cell | null)[]; label: string }
  let { cells, label }: Props = $props();

  /** Sockets are drawn as linked pairs. */
  const pairs = $derived(Array.from({ length: Math.ceil(cells.length / 2) }, (_, i) => cells.slice(i * 2, i * 2 + 2)));
</script>

<ul class="flex flex-wrap items-start gap-x-5 gap-y-3" aria-label={label}>
  {#each pairs as pair, pi (pi)}
    <li class="flex items-start">
      {#each pair as m, mi (mi)}
        {#if mi > 0}<span class="mt-4 h-0.5 w-4 bg-line-hi" aria-hidden="true"></span>{/if}
        <span class="flex w-[4.75rem] flex-col items-center gap-1 text-center" title={m ? app.name('materia', m.itemId) : app.t.gear.noMateria}>
          <span class="socket">
            {#if m}<GameIcon name={materiaIcon(m.itemId)} size="1.6rem" />{/if}
          </span>
          <span class="line-clamp-2 text-xs leading-tight {m ? '' : 'text-muted'}">{m ? app.name('materia', m.itemId) : ''}</span>
          {#if m}<span class="num text-xs text-muted">{app.t.common.level} {m.level}</span>{/if}
        </span>
      {/each}
    </li>
  {/each}
</ul>
