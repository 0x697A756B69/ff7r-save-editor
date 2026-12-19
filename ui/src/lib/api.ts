import { invoke } from '@tauri-apps/api/core';
import type { AppError, EditOutcome, SaveDto, SaveLocation } from './types';
import { GIL_MAX, QUANTITY_MAX, simulateAddItem, simulateRemoveItem, validateMateria, materiaApCap, materiaLimits, validateCharacter, simulateWeaponSocket, simulateAddMateria, simulateRemoveMateria, simulateAddWeapon, simulateRemoveWeapon, type CharacterValues } from './edit';
import { gearInfo } from './gearinfo';
import type { PortraitFile } from './portraits';
import { demoLocations, demoSave } from './demo';

/** True when running in a plain browser (dev preview): no backend, synthetic data. */
export const isDemo = !(typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window);

export function toAppError(e: unknown): AppError {
  if (e && typeof e === 'object' && 'code' in e) {
    const { code, detail } = e as AppError;
    return { code: String(code), detail: String(detail ?? '') };
  }
  return { code: 'unknown', detail: '' };
}

export async function detectSaves(): Promise<SaveLocation[]> {
  return isDemo ? demoLocations : invoke<SaveLocation[]>('detect_saves');
}

export async function openSave(handle: number): Promise<SaveDto> {
  return isDemo ? demoSave : invoke<SaveDto>('open_save', { handle });
}

/** Unlocks or locks writing in the backend (it refuses edits while locked).
 * Unlocking shows a native confirmation in `lang`; resolves false if the user cancels. */
export async function setWriteMode(enabled: boolean, lang: string): Promise<boolean> {
  return isDemo ? enabled : invoke<boolean>('set_write_mode', { enabled, lang });
}

/** Sets the gil of an opened save. In the browser preview it only simulates the result. */
export async function editGil(current: SaveDto, value: number): Promise<EditOutcome> {
  if (isDemo) {
    if (!Number.isInteger(value) || value < 0 || value > GIL_MAX) throw { code: 'out_of_range', detail: `0..=${GIL_MAX}` };
    const slot = current.slot ? { ...current.slot, gil: value } : null;
    return { save: { ...current, slot }, backup: 'demo.bak' };
  }
  return invoke<EditOutcome>('edit_gil', { handle: current.handle, value });
}

/** Sets the quantity of an inventory entry. In the browser preview it only simulates the result. */
export async function editItemQuantity(current: SaveDto, itemId: number, value: number): Promise<EditOutcome> {
  if (isDemo) {
    if (!Number.isInteger(value) || value < 1 || value > QUANTITY_MAX) throw { code: 'out_of_range', detail: `1..=${QUANTITY_MAX}` };
    const inv = current.slot?.inventory ?? [];
    if (!current.slot || !inv.some((i) => i.itemId === itemId)) throw { code: 'item_not_found', detail: String(itemId) };
    const slot = { ...current.slot, inventory: inv.map((i) => (i.itemId === itemId ? { ...i, quantity: value } : i)) };
    return { save: { ...current, slot }, backup: 'demo.bak' };
  }
  return invoke<EditOutcome>('edit_item_quantity', { handle: current.handle, itemId, value });
}

/** Adds a consumable, key item or music track. In the browser preview it only simulates the result. */
export async function addItem(current: SaveDto, itemId: number, quantity: number): Promise<EditOutcome> {
  if (isDemo) {
    if (!current.slot) throw { code: 'not_editable', detail: '' };
    return { save: { ...current, slot: simulateAddItem(current.slot, itemId, quantity) }, backup: 'demo.bak' };
  }
  return invoke<EditOutcome>('add_item', { handle: current.handle, itemId, quantity });
}

/** Removes the inventory entry at index `slot`. In the browser preview it only simulates the result. */
export async function removeItem(current: SaveDto, slot: number): Promise<EditOutcome> {
  if (isDemo) {
    if (!current.slot) throw { code: 'not_editable', detail: '' };
    return { save: { ...current, slot: simulateRemoveItem(current.slot, slot) }, backup: 'demo.bak' };
  }
  return invoke<EditOutcome>('remove_item', { handle: current.handle, slot });
}

/** Sets the level and AP of a materia (table index `slot`). In the browser preview it only simulates the result. */
export async function editMateria(current: SaveDto, slot: number, level: number, ap: number): Promise<EditOutcome> {
  if (isDemo) {
    const list = current.slot?.materia ?? [];
    const entry = list.find((m) => m.slot === slot);
    if (!current.slot || !entry) throw { code: 'materia_not_found', detail: String(slot) };
    const max = materiaLimits(entry.itemId)?.max ?? 0;
    if (!Number.isInteger(level) || level < 1 || level > max) throw { code: 'out_of_range', detail: `1..=${max}` };
    if (!validateMateria(entry.itemId, level, ap)) throw { code: 'out_of_range', detail: `0..=${materiaApCap(entry.itemId, level)}` };
    const materia = list.map((m) => (m.slot === slot ? { ...m, level, ap } : m));
    return { save: { ...current, slot: { ...current.slot, materia } }, backup: 'demo.bak' };
  }
  return invoke<EditOutcome>('edit_materia', { handle: current.handle, slot, level, ap });
}

/** Adds a new materia (level 1, 0 AP, no owner). In the browser preview it only simulates the result. */
export async function addMateria(current: SaveDto, itemId: number): Promise<EditOutcome> {
  if (isDemo) {
    if (!current.slot) throw { code: 'not_editable', detail: '' };
    return { save: { ...current, slot: simulateAddMateria(current.slot, itemId) }, backup: 'demo.bak' };
  }
  return invoke<EditOutcome>('add_materia', { handle: current.handle, itemId });
}

/** Removes an unused materia (table index `slot`). In the browser preview it only simulates the result. */
export async function removeMateria(current: SaveDto, slot: number): Promise<EditOutcome> {
  if (isDemo) {
    if (!current.slot) throw { code: 'not_editable', detail: '' };
    return { save: { ...current, slot: simulateRemoveMateria(current.slot, slot) }, backup: 'demo.bak' };
  }
  return invoke<EditOutcome>('remove_materia', { handle: current.handle, slot });
}

/** Sets level, HP, MP and experience of a character. In the browser preview it only simulates the result. */
export async function editCharacter(current: SaveDto, id: number, values: CharacterValues): Promise<EditOutcome> {
  if (isDemo) {
    const list = current.slot?.characters ?? [];
    const c = list.find((x) => x.id === id);
    if (!current.slot || !c) throw { code: 'character_not_found', detail: String(id) };
    if (!c.available) throw { code: 'character_unavailable', detail: String(id) };
    if (!validateCharacter(values)) throw { code: 'out_of_range', detail: 'character' };
    const characters = list.map((x) => (x.id === id ? { ...x, ...values } : x));
    return { save: { ...current, slot: { ...current.slot, characters } }, backup: 'demo.bak' };
  }
  return invoke<EditOutcome>('edit_character', { handle: current.handle, character: id, changes: values });
}

/** Places a materia (table index) in a weapon socket, or empties it when `materia` is null. In the browser preview it only simulates the result. */
export async function editWeaponSocket(current: SaveDto, weapon: number, position: number, materia: number | null): Promise<EditOutcome> {
  if (isDemo) {
    if (!current.slot) throw { code: 'not_editable', detail: '' };
    const slot = simulateWeaponSocket(current.slot, weapon, position, materia, (id) => gearInfo(id, 'en')?.baseSockets ?? 0);
    return { save: { ...current, slot }, backup: 'demo.bak' };
  }
  return invoke<EditOutcome>('edit_weapon_socket', { handle: current.handle, weapon, position, materia });
}

/** Adds a weapon (new, unupgraded, empty sockets). In the browser preview it only simulates the result. Not verified in game. */
export async function addWeapon(current: SaveDto, itemId: number): Promise<EditOutcome> {
  if (isDemo) {
    if (!current.slot) throw { code: 'not_editable', detail: '' };
    return { save: { ...current, slot: simulateAddWeapon(current.slot, itemId) }, backup: 'demo.bak' };
  }
  return invoke<EditOutcome>('add_weapon', { handle: current.handle, itemId });
}

/** Removes the last owned weapon (table index `weapon`). In the browser preview it only simulates the result. Not verified in game. */
export async function removeWeapon(current: SaveDto, weapon: number): Promise<EditOutcome> {
  if (isDemo) {
    if (!current.slot) throw { code: 'not_editable', detail: '' };
    return { save: { ...current, slot: simulateRemoveWeapon(current.slot, weapon) }, backup: 'demo.bak' };
  }
  return invoke<EditOutcome>('remove_weapon', { handle: current.handle, weapon });
}

/** Opens the save or backup folder in the file explorer. No-op in the browser preview. */
export async function openFolder(kind: 'saves' | 'backups', handle?: number): Promise<void> {
  if (isDemo) return;
  await invoke<void>('open_folder', { kind, handle });
}

/** Native file dialog (driven by the backend). Resolves to null if cancelled. */
export async function pickSave(): Promise<SaveDto | null> {
  return isDemo ? demoSave : invoke<SaveDto | null>('pick_save');
}

/** Optional user-supplied portraits, read by the backend from its fixed folder. Never fails. */
export async function loadPortraits(): Promise<PortraitFile[]> {
  if (isDemo) return loadDevPortraits();
  try {
    return await invoke<PortraitFile[]>('load_portraits');
  } catch {
    return [];
  }
}

declare const __DEV_PORTRAITS__: string;

/** Dev server only: reads the repository portraits folder through Vite so the preview shows them. */
async function loadDevPortraits(): Promise<PortraitFile[]> {
  if (!__DEV_PORTRAITS__) return [];
  const names = ['cloud', 'barret', 'tifa', 'aerith', 'redxiii', 'yuffie', 'sonon'];
  const out: PortraitFile[] = [];
  for (const name of names) {
    try {
      const r = await fetch(`/@fs/${__DEV_PORTRAITS__}/${name}.png`);
      if (!r.ok || !r.headers.get('content-type')?.startsWith('image/')) continue;
      const blob = await r.blob();
      const dataUrl = await new Promise<string>((ok, ko) => {
        const fr = new FileReader();
        fr.onload = () => ok(String(fr.result));
        fr.onerror = () => ko(fr.error);
        fr.readAsDataURL(blob);
      });
      out.push({ name, dataUrl });
    } catch { /* missing portrait: emblem fallback */ }
  }
  return out;
}
