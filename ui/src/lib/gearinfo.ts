import raw from './gear-stats.json';
import type { Lang } from './i18n';

interface Raw {
  a?: number; ma?: number; d?: number; md?: number; sd?: number; ss?: number;
  desc?: Partial<Record<Lang, string>>;
  fx?: Partial<Record<Lang, string[]>>;
}

export interface GearInfo {
  attack: number; magicAttack: number; defense: number; magicDefense: number;
  /** Materia sockets the item has before any upgrade (linked pairs count for two). */
  baseSockets: number;
  description: string | undefined;
  effects: string[];
}

const table = raw as Record<string, Raw>;

/** Stats and texts of a weapon, protection or accessory by its save id; undefined when the game table has none. */
export function gearInfo(id: number | undefined, lang: Lang): GearInfo | undefined {
  const r = id === undefined ? undefined : table[String(id)];
  if (!r) return undefined;
  return {
    attack: r.a ?? 0, magicAttack: r.ma ?? 0, defense: r.d ?? 0, magicDefense: r.md ?? 0,
    baseSockets: (r.sd ?? 0) * 2 + (r.ss ?? 0),
    description: r.desc?.[lang] ?? r.desc?.en,
    effects: r.fx?.[lang] ?? r.fx?.en ?? [],
  };
}

/** Even socket count to draw: the larger of the base count and the highest used position, rounded up to a pair. */
export function socketCount(base: number, usedMax: number): number {
  const n = Math.max(base, usedMax + 1, 0);
  return n === 0 ? 0 : n + (n % 2);
}
