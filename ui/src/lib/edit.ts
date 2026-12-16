import type { EquipmentDto, MateriaDto, SlotDto } from './types';
import levelTable from './materia-levels.json';
import socketTable from './weapon-sockets.json';

/** Highest gil the editor writes: the value verified in game (spec Q3). */
export const GIL_MAX = 9_999_999;

/** Highest item quantity the editor writes (not verified in game). */
export const QUANTITY_MAX = 99;

/** Maximum level and AP thresholds of a materia (`materia-levels.json`, shared with `materia_edit.rs`; not verified in game). */
export interface MateriaLimits { max: number; ap: number[] }

const LEVEL_LIMITS = levelTable as Record<string, MateriaLimits>;

/** Limits of a materia by its save id; undefined for an id the table does not know. */
export function materiaLimits(id: number): MateriaLimits | undefined {
  return LEVEL_LIMITS[String(id)];
}

/**
 * Highest AP allowed at `level`: AP is the progress inside the current level, so the threshold of that level;
 * at the maximum level the last threshold (0 when the maximum is 1). Null for an unknown id or a level out of range.
 */
export function materiaApCap(id: number, level: number): number | null {
  const l = materiaLimits(id);
  if (!l || !Number.isInteger(level) || level < 1 || level > l.max) return null;
  return (level < l.max ? l.ap[level - 1] : l.ap[l.ap.length - 1]) ?? 0;
}

/** True when `(level, ap)` satisfies the table for materia `id` (same rule as the backend). */
export function validateMateria(id: number, level: number, ap: number): boolean {
  const cap = materiaApCap(id, level);
  return cap !== null && Number.isInteger(ap) && ap >= 0 && ap <= cap;
}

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

/** Parses a materia level: a whole number 1..(maximum of materia `id`), else null. */
export function parseMateriaLevel(text: string, id: number): number | null {
  const clean = text.replace(/[\s\u00a0\u202f]/g, '');
  if (!/^\d$/.test(clean)) return null;
  const n = Number(clean);
  return n >= 1 && n <= (materiaLimits(id)?.max ?? 0) ? n : null;
}

/** Parses materia AP: a whole number 0..(threshold of `level` for materia `id`), else null. Spaces are ignored. */
export function parseMateriaAp(text: string, id: number, level: number): number | null {
  const clean = text.replace(/[\s\u00a0\u202f]/g, '');
  if (!/^\d{1,5}$/.test(clean)) return null;
  const n = Number(clean);
  const cap = materiaApCap(id, level);
  return cap !== null && n <= cap ? n : null;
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

/** Base sockets and, per upgrade-sheet ArrayIndex, the sockets that MATERIA_UP node adds (`weapon-sockets.json`, shared with `socket_edit.rs`). */
interface SocketRow { base: number; nodes: Record<string, number> }
const SOCKET_ROWS = socketTable as Record<string, SocketRow>;

/**
 * Real socket count of a weapon: min(8, base + coefficients of the bought MATERIA_UP nodes) when the weapon is in
 * `weapon-sockets.json` and the save has its upgrade sheet (`nodes` not null). Otherwise (6001, 3934, 6608, 1871, 3431, 9579:
 * node indexes unknown; or no sheet) the old prudent rule: the larger of `gameBase` (gear-stats.json) and the highest used
 * position + 1, never beyond 8 (spec 05 Q21, Q29, Q35). Keep in sync with `socket_capacity` in `socket_edit.rs`.
 */
export function editableSockets(
  itemId: number, gameBase: number, nodes: readonly number[] | null | undefined, refs: readonly number[],
): number {
  const row = SOCKET_ROWS[String(itemId)];
  if (row && nodes) {
    return Math.min(8, nodes.reduce((n, a) => n + (row.nodes[String(a)] ?? 0), row.base));
  }
  const used = refs.reduce((n, r, i) => (r !== -1 ? i + 1 : n), 0);
  return Math.min(8, Math.max(gameBase, used));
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
  if (!Number.isInteger(position) || position < 0 || position >= editableSockets(w.itemId, base(w.itemId), w.upgradeNodes, w.materiaSlotRefs)) {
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

/** Inventory categories the editor may add to and remove from. */
export type AddCategory = 'consumable' | 'keyItem' | 'music';

/**
 * Ids offered by the "add" control, per category: the ids observed in the samples (spec 03 sections 5 and 6, spec 02 A.11).
 * Gil (20), the Moogle Medal (118) and Intermission-only ids are left out. Keep in sync with `category_of` in `inventory_edit.rs`.
 */
const ADDABLE: Record<AddCategory, Array<number | [number, number]>> = {
  consumable: [[1, 19], 21, 22, 32, 33],
  keyItem: [100, [102, 104], 111, [115, 117], [119, 124], 126, 127, 132, [139, 144], [148, 173], [316, 383]],
  music: [257, 258, [260, 262], [264, 268], 270, [272, 276], 278, [282, 289], 292, 295, [300, 303]],
};

/** Every id of a category that can be added. */
export function addableIds(cat: AddCategory): number[] {
  return ADDABLE[cat].flatMap((r) => (typeof r === 'number' ? [r] : Array.from({ length: r[1] - r[0] + 1 }, (_, i) => r[0] + i)));
}

/** Raw category value of an addable category. */
const RAW: Record<AddCategory, number> = { consumable: 0, keyItem: 2, music: 10 };

/** Quantity written for a new entry: 1..99 for a consumable, always 1 for key items and music tracks. */
export function addQuantityRange(cat: AddCategory): [number, number] {
  return cat === 'consumable' ? [1, QUANTITY_MAX] : [1, 1];
}

/** True for an entry that can be removed (consumable, key item or music track; not gil, not the Moogle Medal). */
export function isRemovable(category: number, itemId: number): boolean {
  return (category === 0 || category === 2 || category === 10) && itemId !== 20 && itemId !== 118;
}

/** Same rules as the backend `add_item`, on a copy of the decoded save (browser preview only). Throws `{ code, detail }`. */
export function simulateAddItem(slot: SlotDto, itemId: number, quantity: number): SlotDto {
  const err = (code: string, detail: string) => ({ code, detail });
  if (itemId === 20) throw err('use_set_gil', '20');
  const cat = (Object.keys(ADDABLE) as AddCategory[]).find((c) => addableIds(c).includes(itemId));
  if (!cat) throw err('item_not_addable', String(itemId));
  const [lo, hi] = addQuantityRange(cat);
  if (!Number.isInteger(quantity) || quantity < lo || quantity > hi) throw err('out_of_range', `${lo}..=${hi}`);
  if (slot.inventory.some((i) => i.itemId === itemId)) throw err('item_exists', String(itemId));
  const used = new Set(slot.inventory.map((i) => i.slot));
  let free = 0;
  while (used.has(free)) free += 1;
  if (free >= 0x800) throw err('inventory_full', '2048');
  const inventory = [...slot.inventory, { slot: free, itemId, quantity, category: RAW[cat] }].sort((a, b) => a.slot - b.slot);
  return { ...slot, inventory };
}

/** Same rules as the backend `remove_item` (last used entry moves into the hole when it is not a protection or accessory). */
export function simulateRemoveItem(slot: SlotDto, index: number): SlotDto {
  const err = (code: string, detail: string) => ({ code, detail });
  const entry = slot.inventory.find((i) => i.slot === index);
  if (!entry) throw err('item_not_found', String(index));
  if (entry.itemId === 20) throw err('use_set_gil', '20');
  if (!isRemovable(entry.category, entry.itemId)) throw err('not_removable', String(entry.itemId));
  const rest = slot.inventory.filter((i) => i.slot !== index);
  const last = rest.reduce<typeof entry | null>((m, i) => (m === null || i.slot > m.slot ? i : m), null);
  const movable = last !== null && last.slot > index && last.category !== 8 && last.category !== 9 && last.category !== 1;
  const inventory = rest.map((i) => (movable && i === last ? { ...i, slot: index } : i)).sort((a, b) => a.slot - b.slot);
  return { ...slot, inventory };
}

/**
 * Materia ids offered by the "add" panel: the ids observed in the samples (spec 03 section 7; 13017 was never seen).
 * Keep in sync with `is_addable` in `materia_edit.rs`.
 */
const MATERIA_ADDABLE: Array<number | [number, number]> = [[10001, 10012], [11001, 11008], [12001, 12006], [13001, 13016], 13018, [14001, 14010]];

/** Every materia id that can be added. */
export function addableMateriaIds(): number[] {
  return MATERIA_ADDABLE.flatMap((r) => (typeof r === 'number' ? [r] : Array.from({ length: r[1] - r[0] + 1 }, (_, i) => r[0] + i)));
}

/** Number of entries of the materia table. */
const MATERIA_TABLE = 1000;

/** Ids the panel may offer now: every addable id, minus the summon materia already owned (one per id). */
export function offerableMateria(slot: SlotDto): number[] {
  const ownedSummons = new Set(slot.materia.filter((m) => isSummon(m.itemId)).map((m) => m.itemId));
  return addableMateriaIds().filter((id) => !ownedSummons.has(id));
}

/** True for a materia that can be removed: nobody owns it and no weapon sheet, protection sheet or summon slot uses it. */
export function isMateriaRemovable(slot: SlotDto, m: MateriaDto): boolean {
  return m.owner === 9 && !referencedMateria(slot).has(m.slot);
}

/** Same rules as the backend `add_materia` (level 1, 0 AP, owner 9, first unused table entry), browser preview only. Throws `{ code, detail }`. */
export function simulateAddMateria(slot: SlotDto, itemId: number): SlotDto {
  const err = (code: string, detail: string) => ({ code, detail });
  if (!addableMateriaIds().includes(itemId)) throw err('materia_not_addable', String(itemId));
  if (isSummon(itemId) && slot.materia.some((m) => m.itemId === itemId)) throw err('materia_exists', String(itemId));
  const used = new Set(slot.materia.map((m) => m.slot));
  let free = 0;
  while (used.has(free)) free += 1;
  if (free >= MATERIA_TABLE) throw err('materia_table_full', String(MATERIA_TABLE));
  const materia = [...slot.materia, { slot: free, itemId, level: 1, ap: 0, owner: 9 }].sort((a, b) => a.slot - b.slot);
  return { ...slot, materia };
}

/** Same rules as the backend `remove_materia` (the table is not compacted), browser preview only. Throws `{ code, detail }`. */
export function simulateRemoveMateria(slot: SlotDto, index: number): SlotDto {
  const err = (code: string, detail: string) => ({ code, detail });
  const m = slot.materia.find((x) => x.slot === index);
  if (!m) throw err('materia_not_found', String(index));
  if (!isMateriaRemovable(slot, m)) throw err('materia_in_use', String(index));
  return { ...slot, materia: slot.materia.filter((x) => x.slot !== index) };
}

/**
 * Weapon ids offered by the "add" panel: the weapons of `data/weapons.json` (names, character, game table entry).
 * Keep in sync with `is_addable` in `weapon_edit.rs`. Adding a weapon is NOT verified in game (spec 05 Q35).
 */
const WEAPON_ADDABLE: Array<number | [number, number]> = [[1001, 1006], [2001, 2006], [3001, 3006], [4001, 4006], 5001, 3423, 8181];

/** Every weapon id that can be added. */
export function addableWeaponIds(): number[] {
  return WEAPON_ADDABLE.flatMap((r) => (typeof r === 'number' ? [r] : Array.from({ length: r[1] - r[0] + 1 }, (_, i) => r[0] + i)));
}

/** Weapon table entries that have a socket sheet (the table has 128 entries, 120 sheets). */
const WEAPON_SHEETS = 120;

/** Ids the panel may offer now: every addable id the save does not own. */
export function offerableWeapons(slot: SlotDto): number[] {
  const owned = new Set(slot.weapons.map((w) => w.itemId));
  return addableWeaponIds().filter((id) => !owned.has(id));
}

/** True for a weapon that can be removed: the last owned table entry, worn by nobody, no materia in its sockets (the backend also refuses an upgraded one). */
export function isWeaponRemovable(slot: SlotDto, w: { slot: number; itemId: number; materiaSlotRefs: readonly number[] }): boolean {
  return w.itemId > 0
    && !slot.weapons.some((x) => x.itemId > 0 && x.slot > w.slot)
    && !slot.equipment.some((e) => e.weaponRef === w.slot)
    && w.materiaSlotRefs.every((r) => r === -1);
}

/** Same rules as the backend `add_weapon` (first free table entry, uid 8 + index, empty sockets), browser preview only. Throws `{ code, detail }`. */
export function simulateAddWeapon(slot: SlotDto, itemId: number): SlotDto {
  const err = (code: string, detail: string) => ({ code, detail });
  if (!addableWeaponIds().includes(itemId)) throw err('weapon_not_addable', String(itemId));
  if (slot.weapons.some((w) => w.itemId === itemId)) throw err('weapon_exists', String(itemId));
  const used = new Set(slot.weapons.map((w) => w.slot));
  let free = 0;
  while (used.has(free)) free += 1;
  if (free >= WEAPON_SHEETS) throw err('weapon_table_full', String(WEAPON_SHEETS));
  const weapons = [...slot.weapons, { slot: free, itemId, equipmentUid: 8 + free, materiaSlotRefs: Array<number>(8).fill(-1), upgradeNodes: [] }].sort((a, b) => a.slot - b.slot);
  return { ...slot, weapons };
}

/** Same rules as the backend `remove_weapon` (last entry only, worn by nobody, empty sockets), browser preview only. Throws `{ code, detail }`. */
export function simulateRemoveWeapon(slot: SlotDto, index: number): SlotDto {
  const err = (code: string, detail: string) => ({ code, detail });
  const w = slot.weapons.find((x) => x.slot === index && x.itemId > 0);
  if (!w) throw err('weapon_not_found', String(index));
  if (slot.weapons.some((x) => x.itemId > 0 && x.slot > index)) throw err('weapon_not_removable', 'not the last weapon');
  if (slot.equipment.some((e) => e.weaponRef === index) || w.materiaSlotRefs.some((r) => r !== -1)) throw err('weapon_in_use', String(index));
  return { ...slot, weapons: slot.weapons.filter((x) => x.slot !== index) };
}
