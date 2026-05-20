import { describe, expect, it } from 'vitest';
import { buildCatalogs, nameOf, indexCatalog, catalogs } from './names';

const raw = {
  schema_version: 1,
  kind: 'items',
  entries: [
    { id: 1, name: { en: 'Potion', fr: 'Potion FR' } },
    { id: 2, name: { en: 'Ether' } },
  ],
};

describe('names', () => {
  it('uses the requested language', () => {
    expect(nameOf(indexCatalog(raw), 1, 'fr')).toBe('Potion FR');
  });
  it('falls back to English when the French name is missing', () => {
    expect(nameOf(indexCatalog(raw), 2, 'fr')).toBe('Ether');
  });
  it('shows the raw id for unknown entries or missing files', () => {
    expect(nameOf(indexCatalog(raw), 999, 'en')).toBe('#999');
    expect(nameOf(undefined, 123, 'fr')).toBe('#123');
  });
  it('survives malformed input', () => {
    expect(indexCatalog(null).size).toBe(0);
    expect(indexCatalog({ entries: 'nope' }).size).toBe(0);
  });
  it('keys catalogs by file name', () => {
    expect(buildCatalogs({ '/x/data/items.json': raw }).items?.size).toBe(2);
  });
  it('loads the real data files through the alias', () => {
    expect(catalogs.characters?.get(0)?.name.en).toBe('Cloud');
    expect(catalogs.items?.size).toBeGreaterThan(10);
  });
});
