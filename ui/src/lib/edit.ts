/** Highest gil the editor writes: the value verified in game (spec Q3). */
export const GIL_MAX = 9_999_999;

/** Highest item quantity the editor writes (not verified in game). */
export const QUANTITY_MAX = 99;

/** Highest materia level the editor writes (highest observed; not verified in game). */
export const MATERIA_LEVEL_MAX = 5;

/** Highest materia AP the editor writes (highest observed; not verified in game). */
export const MATERIA_AP_MAX = 10_000;

/** Character edit limits (observed maxima, not verified in game; spec 05 Q31). Keep in sync with `character_edit.rs`. */
export const CHAR_LEVEL_MAX = 50;
export const CHAR_HP_MAX = 9_999;
export const CHAR_MP_MAX = 152;
export const CHAR_EXP_MAX = 1_503_489;

/** Values of the character edit form (all six are always written together). */
export interface CharacterValues {
  level: number; hpCurrent: number; hpMax: number; mpCurrent: number; mpMax: number; experience: number;
}

function parseBounded(text: string, min: number, max: number): number | null {
  const clean = text.replace(/[\s\u00a0\u202f]/g, '');
  if (!/^\d{1,7}$/.test(clean)) return null;
  const n = Number(clean);
  return n >= min && n <= max ? n : null;
}

/** Checks the rules the backend enforces: ranges, current <= max. Returns null if any field is invalid. */
export function validateCharacter(v: CharacterValues): CharacterValues | null {
  const ok = Number.isInteger(v.level) && v.level >= 1 && v.level <= CHAR_LEVEL_MAX
    && Number.isInteger(v.hpMax) && v.hpMax >= 1 && v.hpMax <= CHAR_HP_MAX
    && Number.isInteger(v.hpCurrent) && v.hpCurrent >= 0 && v.hpCurrent <= v.hpMax
    && Number.isInteger(v.mpMax) && v.mpMax >= 0 && v.mpMax <= CHAR_MP_MAX
    && Number.isInteger(v.mpCurrent) && v.mpCurrent >= 0 && v.mpCurrent <= v.mpMax
    && Number.isInteger(v.experience) && v.experience >= 0 && v.experience <= CHAR_EXP_MAX;
  return ok ? v : null;
}

/** Parses the character form (texts as typed); null if a field is not a valid whole number or the set is inconsistent. */
export function parseCharacter(t: Record<keyof CharacterValues, string>): CharacterValues | null {
  const level = parseBounded(t.level, 1, CHAR_LEVEL_MAX);
  const hpCurrent = parseBounded(t.hpCurrent, 0, CHAR_HP_MAX);
  const hpMax = parseBounded(t.hpMax, 1, CHAR_HP_MAX);
  const mpCurrent = parseBounded(t.mpCurrent, 0, CHAR_MP_MAX);
  const mpMax = parseBounded(t.mpMax, 0, CHAR_MP_MAX);
  const experience = parseBounded(t.experience, 0, CHAR_EXP_MAX);
  if ([level, hpCurrent, hpMax, mpCurrent, mpMax, experience].some((x) => x === null)) return null;
  return validateCharacter({ level, hpCurrent, hpMax, mpCurrent, mpMax, experience } as CharacterValues);
}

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
