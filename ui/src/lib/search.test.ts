import { describe, expect, it } from 'vitest';
import { buildIndex, matches, normalize, search } from './search';
import { buildCatalogs } from './names';
import { demoSave } from './demo';

const cats = buildCatalogs({
  '/d/items.json': { entries: [{ id: 1, name: { en: 'Potion', fr: 'Potion' } }, { id: 2, name: { en: 'Elixir', fr: 'Elixir' } }] },
  '/d/materia.json': { entries: [{ id: 10001, name: { en: 'Healing', fr: 'Soin' } }] },
  '/d/weapons.json': { entries: [{ id: 1001, name: { en: 'Buster Sword', fr: 'Epee Briseuse' } }] },
  '/d/characters.json': { entries: [{ id: 0, name: { en: 'Cloud' } }] },
});
const name = (k: string, id: number) => (cats as Record<string, Map<number, { name: { en?: string } }>>)[k]?.get(id)?.name.en ?? `#${id}`;
const labels = { chapter: 'Chapter', character: 'Character', quantity: 'Qty', level: 'Lv' };

describe('search', () => {
  it('normalizes accents and case', () => {
    expect(normalize('  \u00c9p\u00e9e ')).toBe('epee');
  });
  it('requires every word to match', () => {
    expect(matches(['Buster Sword'], 'buster sw')).toBe(true);
    expect(matches(['Buster Sword'], 'buster axe')).toBe(false);
    expect(matches(['x'], '   ')).toBe(false);
  });
  const index = buildIndex(demoSave, cats, name as never, labels);
  it('finds items, materia, weapons by any language', () => {
    expect(search(index, 'potion').map((h) => h.group)).toContain('items');
    expect(search(index, 'soin').map((h) => h.group)).toEqual(['materia']);
    expect(search(index, 'epee').map((h) => h.group)).toEqual(['weapons']);
  });
  it('finds progress entries', () => {
    expect(search(index, 'cloud').some((h) => h.group === 'progress')).toBe(true);
  });
  it('returns nothing without a slot', () => {
    expect(buildIndex(null, cats, name as never, labels)).toEqual([]);
  });
});
