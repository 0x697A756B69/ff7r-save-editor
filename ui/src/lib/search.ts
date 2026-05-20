import type { Catalogs } from './names';
import { allNames } from './names';
import { CAT, type SaveDto, type Section } from './types';
import type { Lang } from './i18n';

export interface SearchHit {
  group: 'items' | 'weapons' | 'materia' | 'gear' | 'progress';
  section: Section;
  /** Names in every language, for matching. */
  haystack: string[];
  /** Display name in the current language. */
  label: string;
  detail: string;
}

/** Lowercases and strips accents so "epee" matches "Épée". */
export function normalize(s: string): string {
  return s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().trim();
}

/** True when every word of the query appears in at least one of the names. */
export function matches(haystack: string[], query: string): boolean {
  const words = normalize(query).split(/\s+/).filter(Boolean);
  if (words.length === 0) return false;
  const hay = haystack.map(normalize);
  return words.every((w) => hay.some((h) => h.includes(w)));
}

export interface Labels {
  chapter: string;
  character: string;
  quantity: string;
  level: string;
  [k: string]: string;
}

/** Builds the search index of the open save. */
export function buildIndex(
  save: SaveDto | null,
  cats: Catalogs,
  name: (kind: keyof Catalogs, id: number) => string,
  t: Labels,
): SearchHit[] {
  const slot = save?.slot;
  if (!slot) return [];
  const hits: SearchHit[] = [];
  for (const i of slot.inventory) {
    if (i.itemId <= 0) continue;
    const kind = i.category === CAT.armor ? 'armor' : i.category === CAT.accessory ? 'accessories' : 'items';
    const group = kind === 'items' ? 'items' : 'gear';
    hits.push({
      group,
      section: group === 'items' ? 'items' : 'gear',
      haystack: allNames(cats[kind], i.itemId),
      label: name(kind, i.itemId),
      detail: `${t.quantity} ${i.quantity}`,
    });
  }
  for (const w of slot.weapons) {
    if (w.itemId <= 0) continue;
    hits.push({ group: 'weapons', section: 'gear', haystack: allNames(cats.weapons, w.itemId), label: name('weapons', w.itemId), detail: '' });
  }
  for (const m of slot.materia) {
    if (m.itemId <= 0) continue;
    hits.push({ group: 'materia', section: 'materia', haystack: allNames(cats.materia, m.itemId), label: name('materia', m.itemId), detail: `${t.level} ${m.level}` });
  }
  for (const c of slot.characters) {
    if (!c.available) continue;
    hits.push({ group: 'progress', section: 'characters', haystack: allNames(cats.characters, c.id), label: name('characters', c.id), detail: `${t.level} ${c.level}` });
  }
  const ch = slot.progress.chapterNumber;
  hits.push({
    group: 'progress',
    section: 'progress',
    haystack: [...allNames(cats.chapters, ch), ...(slot.progress.zoneName ? [slot.progress.zoneName] : [])],
    label: name('chapters', ch),
    detail: slot.progress.zoneName ?? '',
  });
  return hits;
}

export function search(index: SearchHit[], query: string): SearchHit[] {
  return index.filter((h) => matches(h.haystack, query));
}
