import type { EquipmentDto, MateriaDto, SlotDto } from './types';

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

/** Summon materia (14xxx) live in the summon slot and are never offered for weapon sockets. */
const isSummon = (itemId: number) => itemId >= 14_000 && itemId < 15_000;

/**
 * Sockets of a weapon that may be edited: the larger of its base count (game table) and the highest used position + 1,
 * never beyond 8. The real count is not stored in the save (spec 05 Q21, Q29). Keep in sync with `socket_edit.rs`.
 */
export function editableSockets(base: number, refs: readonly number[]): number {
  const used = refs.reduce((n, r, i) => (r !== -1 ? i + 1 : n), 0);
  return Math.min(8, Math.max(base, used));
}

/** Character who uses a weapon: the 1000 x (p + 1) + n id pattern of the four original characters, else its wearer. */
export function weaponUser(itemId: number, weaponSlot: number, equipment: readonly EquipmentDto[]): number | null {
  if (itemId >= 1001 && itemId <= 4099 && itemId % 1000 >= 1 && itemId % 1000 <= 99) return Math.floor(itemId / 1000) - 1;
  return equipment.find((e) => e.weaponRef === weaponSlot)?.character ?? null;
}

/** Materia table indices referenced by any weapon sheet, protection sheet or summon slot. */
export function referencedMateria(slot: SlotDto): Set<number> {
  const out = new Set<number>();
  for (const w of slot.weapons) for (const r of w.materiaSlotRefs) if (r >= 0) out.add(r);
  for (const sheet of slot.protectionRefs) for (const r of sheet) if (r >= 0) out.add(r);
  for (const r of slot.summonRefs) if (r >= 0) out.add(r);
  return out;
}

/** Materia that can be placed in a weapon socket: present, owned by nobody, referenced nowhere, not a summon. */
export function freeMateria(slot: SlotDto): MateriaDto[] {
  const used = referencedMateria(slot);
  return slot.materia.filter((m) => m.itemId > 0 && m.owner === 9 && !used.has(m.slot) && !isSummon(m.itemId));
}

/**
 * Same rules as the backend, on a copy of the decoded save (browser preview only).
 * Throws `{ code, detail }` with the backend's error codes.
 */
export function simulateWeaponSocket(
  slot: SlotDto, weaponSlot: number, position: number, materia: number | null, base: (itemId: number) => number,
): SlotDto {
  const err = (code: string, detail: string) => ({ code, detail });
  const w = slot.weapons.find((x) => x.slot === weaponSlot && x.itemId > 0);
  if (!w) throw err('weapon_not_found', String(weaponSlot));
  const user = weaponUser(w.itemId, w.slot, slot.equipment);
  if (user === null) throw err('weapon_not_found', String(weaponSlot));
  if (!slot.characters.find((c) => c.id === user)?.available) throw err('character_unavailable', String(user));
  if (!Number.isInteger(position) || position < 0 || position >= editableSockets(base(w.itemId), w.materiaSlotRefs)) {
    throw err('socket_out_of_range', String(position));
  }
  const old = w.materiaSlotRefs[position] ?? -1;
  const next = materia ?? -1;
  if (next === old) throw err('edit_failed', 'nothing to change');
  const owners = new Map<number, number>();
  if (materia !== null) {
    const m = slot.materia.find((x) => x.slot === materia && x.itemId > 0);
    if (!m) throw err('materia_not_found', String(materia));
    if (isSummon(m.itemId)) throw err('materia_not_equippable', String(materia));
    if (referencedMateria(slot).has(materia) || m.owner !== 9) throw err('materia_in_use', String(materia));
    owners.set(materia, user);
  }
  const oldEntry = slot.materia.find((x) => x.slot === old);
  const stillUsed = slot.weapons.some((x) => x.materiaSlotRefs.some((r, i) => r === old && !(x.slot === weaponSlot && i === position)))
    || slot.protectionRefs.some((s) => s.includes(old)) || slot.summonRefs.includes(old);
  if (old >= 0 && oldEntry && oldEntry.owner === user && !stillUsed) owners.set(old, 9);
  return {
    ...slot,
    weapons: slot.weapons.map((x) => (x.slot === weaponSlot ? { ...x, materiaSlotRefs: x.materiaSlotRefs.map((r, i) => (i === position ? next : r)) } : x)),
    materia: slot.materia.map((m) => (owners.has(m.slot) ? { ...m, owner: owners.get(m.slot)! } : m)),
  };
}
