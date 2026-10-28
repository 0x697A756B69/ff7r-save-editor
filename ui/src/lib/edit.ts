/** Highest gil the editor writes: the value verified in game (spec Q3). */
export const GIL_MAX = 9_999_999;

/** Highest item quantity the editor writes (not verified in game). */
export const QUANTITY_MAX = 99;

/** Highest materia level the editor writes (highest observed; not verified in game). */
export const MATERIA_LEVEL_MAX = 5;

/** Highest materia AP the editor writes (highest observed; not verified in game). */
export const MATERIA_AP_MAX = 10_000;

/** Parses a materia level: a whole number 1..5, else null. */
export function parseMateriaLevel(text: string): number | null {
  const clean = text.replace(/[\s\u00a0\u202f]/g, '');
  if (!/^\d$/.test(clean)) return null;
  const n = Number(clean);
  return n >= 1 && n <= MATERIA_LEVEL_MAX ? n : null;
}

/** Parses materia AP: a whole number 0..10000, else null. Spaces are ignored. */
export function parseMateriaAp(text: string): number | null {
  const clean = text.replace(/[\s\u00a0\u202f]/g, '');
  if (!/^\d{1,5}$/.test(clean)) return null;
  const n = Number(clean);
  return n <= MATERIA_AP_MAX ? n : null;
}

/** Parses a quantity: a whole number 1..99, else null. Spaces are ignored. */
export function parseQuantity(text: string): number | null {
  const clean = text.replace(/[\s\u00a0\u202f]/g, '');
  if (!/^\d{1,3}$/.test(clean)) return null;
  const n = Number(clean);
  return n >= 1 && n <= QUANTITY_MAX ? n : null;
}

/** Parses what the user typed into a gil value: a whole number in range, else null. Spaces are ignored. */
export function parseGil(text: string): number | null {
  const clean = text.replace(/[\s\u00a0\u202f]/g, '');
  if (!/^\d{1,8}$/.test(clean)) return null;
  const n = Number(clean);
  return n <= GIL_MAX ? n : null;
}
