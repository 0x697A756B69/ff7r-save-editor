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

<ul class="pairs" aria-label={label}>
  {#each pairs as pair, pi (pi)}
    <!-- One grid per pair: orbs and link share row 1 (centred on the same axis), labels sit in row 2. -->
    <li class={["pair", pair.length === 1 && "single"]}>
      {#each pair as m, mi (mi)}
        <span class="orb" style:grid-column={mi === 0 ? 1 : 3} title={m ? app.name('materia', m.itemId) : app.t.gear.noMateria}>
          {#if m}<GameIcon name={materiaIcon(m.itemId)} size="2.5rem" />{:else}<i class="empty" aria-hidden="true"></i>{/if}
        </span>
        <span class="txt" style:grid-column={mi === 0 ? 1 : 3}>
          <span class="name">{m ? app.name('materia', m.itemId) : ''}</span>
          {#if m}<span class="lv num">{app.t.common.level} {m.level}</span>{/if}
        </span>
      {/each}
      {#if pair.length === 2}<i class="link" aria-hidden="true"></i>{/if}
    </li>
  {/each}
</ul>

<style>
  .pairs { list-style: none; margin: 0; padding: 0; display: flex; flex-wrap: wrap; gap: 0.6rem 1.6rem; }
  .pair { display: grid; grid-template-columns: 5.4rem 2.2rem 5.4rem; grid-template-rows: 2.6rem auto; column-gap: 0; }
  .pair.single { grid-template-columns: 5.4rem; }
  .orb { grid-row: 1; display: grid; place-items: center; height: 2.6rem; }
  .txt { grid-row: 2; display: flex; flex-direction: column; align-items: center; text-align: center; gap: 0.15rem; padding-top: 0.2rem; }
  .name { font-size: 1.15rem; line-height: 1.15; }
  .lv { font-size: 1.1rem; color: var(--muted); }
  /* Link: a plain game-blue rule on the orbs' axis, ending in two small diamonds. */
  .link { grid-column: 2; grid-row: 1; align-self: center; justify-self: center; width: 1.7rem; height: 0; border-top: 1px solid var(--accent); position: relative; opacity: 0.85; }
  .link::before, .link::after { content: ''; position: absolute; top: -0.2rem; width: 0.3rem; height: 0.3rem; background: var(--accent); transform: rotate(45deg); }
  .link::before { left: -0.15rem; }
  .link::after { right: -0.15rem; }
  /* Empty socket: a small hollow diamond, like the game's slot markers, instead of a ring. */
  .empty { display: block; width: 0.9rem; height: 0.9rem; border: 1px solid var(--accent); opacity: 0.55; transform: rotate(45deg); }
</style>
