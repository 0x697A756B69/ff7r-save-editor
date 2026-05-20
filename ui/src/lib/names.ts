import type { Lang } from './i18n';

export interface CatalogEntry {
  id: number;
  name: { en?: string; fr?: string };
  category?: string;
  character_id?: number;
  slot?: number;
}
export interface Catalog { schema_version: number; kind: string; entries: CatalogEntry[] }

export type CatalogKind =
  | 'items' | 'materia' | 'weapons' | 'armor' | 'accessories'
  | 'characters' | 'chapters' | 'party_status' | 'item_categories';

export type Catalogs = Partial<Record<CatalogKind, Map<number, CatalogEntry>>>;

/** Builds the id lookup of a catalog envelope; unreadable input gives an empty map. */
export function indexCatalog(raw: unknown): Map<number, CatalogEntry> {
  const map = new Map<number, CatalogEntry>();
  const entries = (raw as Catalog | undefined)?.entries;
  if (!Array.isArray(entries)) return map;
  for (const e of entries) {
    if (e && typeof e.id === 'number' && e.name) map.set(e.id, e);
  }
  return map;
}

/** Builds all catalogs from the `import.meta.glob` result (file path to parsed JSON). */
export function buildCatalogs(files: Record<string, unknown>): Catalogs {
  const out: Catalogs = {};
  for (const [path, raw] of Object.entries(files)) {
    const kind = path.split('/').pop()?.replace(/\.json$/, '') as CatalogKind | undefined;
    if (kind) out[kind] = indexCatalog(raw);
  }
  return out;
}

/** Name for the language, falling back to English, then to the raw id (`#123`). */
export function nameOf(cat: Map<number, CatalogEntry> | undefined, id: number, lang: Lang): string {
  const e = cat?.get(id);
  return e?.name[lang] ?? e?.name.en ?? `#${id}`;
}

/** Every known name of an entry (all languages), used by search. */
export function allNames(cat: Map<number, CatalogEntry> | undefined, id: number): string[] {
  const e = cat?.get(id);
  return e ? Object.values(e.name).filter((n): n is string => !!n) : [`#${id}`];
}

const files = import.meta.glob('@data/*.json', { eager: true, import: 'default' });
export const catalogs: Catalogs = buildCatalogs(files);
