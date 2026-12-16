import { describe, expect, it } from 'vitest';
import { demoSave } from './demo';
import weaponsData from '@data/weapons.json';
import { addableMateriaIds, offerableMateria, simulateAddMateria, simulateRemoveMateria, isMateriaRemovable, addableIds, addQuantityRange, isRemovable, simulateAddItem, simulateRemoveItem, editableSockets, freeMateria, simulateWeaponSocket, weaponUser, parseCharacter, validateCharacter, GIL_MAX, parseGil, parseMateriaAp, parseMateriaLevel, parseQuantity, materiaLimits, materiaApCap, validateMateria, addableWeaponIds, offerableWeapons, isWeaponRemovable, simulateAddWeapon, simulateRemoveWeapon } from './edit';

describe('parseGil', () => {
  it('accepts whole numbers in range, with or without spaces', () => {
    expect(parseGil('0')).toBe(0);
    expect(parseGil('350')).toBe(350);
    expect(parseGil('9 999 999')).toBe(GIL_MAX);
    expect(parseGil('1\u202f234')).toBe(1234);
  });
  it('rejects everything else', () => {
    for (const bad of ['', ' ', '-1', '1.5', '1e3', '10000000', '99999999', 'abc', '12a']) {
      expect(parseGil(bad), bad).toBeNull();
    }
  });
});

describe('parseQuantity', () => {
  it('accepts 1..99', () => {
    expect(parseQuantity('1')).toBe(1);
    expect(parseQuantity(' 9 9 ')).toBe(99);
  });
  it('rejects the rest', () => {
    for (const bad of ['', '0', '100', '-1', '1.5', 'abc', '007x']) expect(parseQuantity(bad), bad).toBeNull();
  });
});

describe('materia limits table', () => {
  it('has max - 1 increasing thresholds per materia and knows the addable ids', () => {
    for (const id of [...addableMateriaIds(), 13017]) {
      const l = materiaLimits(id)!;
      expect(l, String(id)).toBeDefined();
      expect(l.max).toBeGreaterThanOrEqual(1);
      expect(l.max).toBeLessThanOrEqual(5);
      expect(l.ap).toHaveLength(l.max - 1);
      expect(l.ap.every((v, i) => v > 0 && (i === 0 || v > l.ap[i - 1]))).toBe(true);
    }
    expect(materiaLimits(10000)).toBeUndefined();
  });
  it('gives the AP cap of a level: threshold of the level, last threshold at the maximum, 0 at maximum 1', () => {
    expect(materiaApCap(10001, 1)).toBe(300);
    expect(materiaApCap(10001, 3)).toBe(1200);
    expect(materiaApCap(10001, 4)).toBe(1200);
    expect(materiaApCap(12004, 5)).toBe(1350);
    expect(materiaApCap(14003, 1)).toBe(0);
    expect(materiaApCap(10012, 2)).toBe(1200);
    expect(materiaApCap(10001, 5)).toBeNull();
    expect(materiaApCap(10001, 0)).toBeNull();
    expect(materiaApCap(1, 1)).toBeNull();
  });
  it('validates pairs', () => {
    expect(validateMateria(10001, 2, 750)).toBe(true);
    expect(validateMateria(10001, 2, 751)).toBe(false);
    expect(validateMateria(14003, 1, 1)).toBe(false);
    expect(validateMateria(14003, 1, 0)).toBe(true);
  });
});

describe('parseMateriaLevel', () => {
  it('accepts 1..max of the materia', () => {
    expect(parseMateriaLevel('1', 10001)).toBe(1);
    expect(parseMateriaLevel(' 4 ', 10001)).toBe(4);
    expect(parseMateriaLevel('5', 12004)).toBe(5);
  });
  it('rejects the rest', () => {
    for (const bad of ['', '0', '5', '-1', '1.5', '10', 'x']) expect(parseMateriaLevel(bad, 10001), bad).toBeNull();
    expect(parseMateriaLevel('2', 14003)).toBeNull();
    expect(parseMateriaLevel('1', 99)).toBeNull();
  });
});

describe('parseMateriaAp', () => {
  it('accepts 0..threshold of the level', () => {
    expect(parseMateriaAp('0', 10001, 1)).toBe(0);
    expect(parseMateriaAp('3 00', 10001, 1)).toBe(300);
    expect(parseMateriaAp('1 200', 10001, 4)).toBe(1200);
    expect(parseMateriaAp('0', 14003, 1)).toBe(0);
  });
  it('rejects the rest', () => {
    for (const bad of ['', '-1', '1.5', '1e3', 'abc']) expect(parseMateriaAp(bad, 10001, 1), bad).toBeNull();
    expect(parseMateriaAp('301', 10001, 1)).toBeNull();
    expect(parseMateriaAp('1201', 10001, 4)).toBeNull();
    expect(parseMateriaAp('1', 14003, 1)).toBeNull();
    expect(parseMateriaAp('0', 10001, 9)).toBeNull();
  });
});

describe('weapons add / remove', () => {
  const slot = demoSave.slot!;
  it('offers exactly the weapons of data/weapons.json', () => {
    const data = (weaponsData as { entries: Array<{ id: number; character_id?: number }> }).entries.filter((e) => e.character_id !== undefined).map((e) => e.id);
    expect([...addableWeaponIds()].sort((a, b) => a - b)).toEqual([...data].sort((a, b) => a - b));
    expect(offerableWeapons(slot)).not.toContain(1001);
    expect(offerableWeapons(slot)).toContain(1002);
  });
  it('adds in the first free entry with uid 8 + index and empty sockets, then removes it', () => {
    const added = simulateAddWeapon(slot, 1002);
    const w = added.weapons.find((x) => x.itemId === 1002)!;
    expect(w).toEqual({ slot: 1, itemId: 1002, equipmentUid: 9, materiaSlotRefs: Array(8).fill(-1), upgradeNodes: [] });
    expect(isWeaponRemovable(added, w)).toBe(true);
    expect(simulateRemoveWeapon(added, 1)).toEqual(slot);
  });
  it('rejects like the backend', () => {
    const code = (f: () => unknown) => { try { f(); } catch (e) { return (e as { code: string }).code; } return 'none'; };
    expect(code(() => simulateAddWeapon(slot, 1001))).toBe('weapon_exists');
    expect(code(() => simulateAddWeapon(slot, 6001))).toBe('weapon_not_addable');
    expect(code(() => simulateAddWeapon({ ...slot, weapons: Array.from({ length: 120 }, (_, i) => ({ slot: i, itemId: 9000 + i, equipmentUid: 8 + i, materiaSlotRefs: [], upgradeNodes: null })) }, 1002))).toBe('weapon_table_full');
    expect(code(() => simulateRemoveWeapon(slot, 0))).toBe('weapon_in_use');
    expect(code(() => simulateRemoveWeapon(slot, 5))).toBe('weapon_not_found');
    const two = simulateAddWeapon(slot, 1002);
    expect(code(() => simulateRemoveWeapon(two, 0))).toBe('weapon_not_removable');
  });
});

describe('parseCharacter', () => {
  const ok = { level: '50', hpCurrent: '9 999', hpMax: '9999', mpCurrent: '0', mpMax: '152', experience: '1 503 489' };
  it('accepts values at the limits', () => {
    expect(parseCharacter(ok)).toEqual({ level: 50, hpCurrent: 9999, hpMax: 9999, mpCurrent: 0, mpMax: 152, experience: 1503489 });
  });
  it('rejects out-of-range, malformed and inconsistent values', () => {
    for (const patch of [
      { level: '0' }, { level: '51' }, { hpMax: '0' }, { hpMax: '10000' }, { mpMax: '153' }, { experience: '1503490' },
      { hpCurrent: '-1' }, { mpCurrent: '1.5' }, { level: '' }, { experience: '1e3' },
      { hpMax: '100', hpCurrent: '101' }, { mpMax: '10', mpCurrent: '11' },
    ]) expect(parseCharacter({ ...ok, ...patch }), JSON.stringify(patch)).toBeNull();
  });
  it('validateCharacter rejects non-integers', () => {
    expect(validateCharacter({ level: 1.5, hpCurrent: 1, hpMax: 1, mpCurrent: 0, mpMax: 0, experience: 0 })).toBeNull();
  });
});

describe('weapon socket editing (browser preview rules)', () => {
  const slot = demoSave.slot!;
  const base = () => 2;
  const code = (f: () => unknown) => { try { f(); } catch (e) { return (e as { code: string }).code; } return 'ok'; };

  const none = [-1, -1, -1, -1, -1, -1, -1, -1];
  it('computes the real capacity: base + bought MATERIA_UP nodes, capped at 8', () => {
    // 1001: base 2; nodes 16:1 23:1 30:2 36:1 37:1 38:2 (same table as socket_edit.rs).
    expect(editableSockets(1001, 2, [], none)).toBe(2);
    expect(editableSockets(1001, 2, [16, 30], none)).toBe(5);
    expect(editableSockets(1001, 2, [16, 23, 30, 36, 37, 38], none)).toBe(8);
    expect(editableSockets(1001, 2, [99], [1, 1, 1, 1, 1, 1, -1, -1])).toBe(2);
    expect(editableSockets(5001, 3, [], none)).toBe(3);
  });
  it('keeps the old rule (base or used range, max 8) for a weapon outside the table or without upgrade sheet', () => {
    expect(editableSockets(6001, 2, [], none)).toBe(2);
    expect(editableSockets(6001, 2, [], [1, -1, -1, 4, -1, -1, -1, -1])).toBe(4);
    expect(editableSockets(6001, 0, null, none)).toBe(0);
    expect(editableSockets(6001, 12, null, [])).toBe(8);
    expect(editableSockets(1001, 2, null, [1, -1, -1, 4, -1, -1, -1, -1])).toBe(4);
  });
  it('finds the user of a weapon', () => {
    expect(weaponUser(1005, 3, [])).toBe(0);
    expect(weaponUser(3423, 7, [{ character: 5, weaponRef: 7, armorRef: -1, accessoryRef: -1 }])).toBe(5);
    expect(weaponUser(3423, 7, [])).toBeNull();
  });
  it('offers only free, non-summon materia', () => {
    expect(freeMateria(slot).map((m) => m.slot)).toEqual([2, 3]);
  });
  it('places and unequips a materia, updating the owner like the samples', () => {
    const placed = simulateWeaponSocket(slot, 0, 1, 2, base);
    expect(placed.weapons[0].materiaSlotRefs.slice(0, 3)).toEqual([0, 2, -1]);
    expect(placed.materia.find((m) => m.slot === 2)!.owner).toBe(0);
    expect(placed.materia.find((m) => m.slot === 1)!.owner).toBe(9);
    const empty = simulateWeaponSocket(slot, 0, 0, null, base);
    expect(empty.weapons[0].materiaSlotRefs[0]).toBe(-1);
    expect(empty.materia.find((m) => m.slot === 0)!.owner).toBe(9);
    expect(slot.weapons[0].materiaSlotRefs[1]).toBe(1);
  });
  it('restores the original exactly', () => {
    const a = simulateWeaponSocket(slot, 0, 0, 2, base);
    expect(simulateWeaponSocket(a, 0, 0, 0, base)).toEqual(slot);
  });
  it('refuses double references, absent or summon materia, out of range sockets, bad weapons', () => {
    expect(code(() => simulateWeaponSocket(slot, 0, 1, 0, base))).toBe('materia_in_use');
    expect(code(() => simulateWeaponSocket(slot, 0, 1, 99, base))).toBe('materia_not_found');
    expect(code(() => simulateWeaponSocket(slot, 0, 1, 4, base))).toBe('materia_not_equippable');
    expect(code(() => simulateWeaponSocket(slot, 0, 2, 2, base))).toBe('socket_out_of_range');
    expect(code(() => simulateWeaponSocket(slot, 0, 8, 2, base))).toBe('socket_out_of_range');
    expect(code(() => simulateWeaponSocket(slot, 5, 0, 2, base))).toBe('weapon_not_found');
    expect(code(() => simulateWeaponSocket(slot, 0, 0, 0, base))).toBe('edit_failed');
  });
  it('refuses a materia referenced by a protection sheet or a summon slot', () => {
    const s = { ...slot, protectionRefs: [[2, -1, -1, -1, -1, -1, -1, -1]] };
    expect(code(() => simulateWeaponSocket(s, 0, 1, 2, base))).toBe('materia_in_use');
    expect(freeMateria(s).map((m) => m.slot)).toEqual([3]);
    const t = { ...slot, summonRefs: [3] };
    expect(code(() => simulateWeaponSocket(t, 0, 1, 3, base))).toBe('materia_in_use');
  });
  it('keeps the owner when the removed materia is still referenced elsewhere', () => {
    const s = { ...slot, weapons: [...slot.weapons, { slot: 1, itemId: 1002, equipmentUid: 2, materiaSlotRefs: [0, -1, -1, -1, -1, -1, -1, -1], upgradeNodes: [] }] };
    const out = simulateWeaponSocket(s, 0, 0, null, base);
    expect(out.materia.find((m) => m.slot === 0)!.owner).toBe(0);
  });
  it('refuses an unavailable character', () => {
    const s = { ...slot, characters: slot.characters.map((c) => (c.id === 0 ? { ...c, available: false } : c)) };
    expect(code(() => simulateWeaponSocket(s, 0, 1, 2, base))).toBe('character_unavailable');
  });
});

describe('inventory add and remove (preview rules)', () => {
  const slot = demoSave.slot!;
  const code = (f: () => unknown) => { try { f(); } catch (e) { return (e as { code: string }).code; } return null; };

  it('lists addable ids per category without gil, medal or duplicates', () => {
    const all = [...addableIds('consumable'), ...addableIds('keyItem'), ...addableIds('music')];
    expect(new Set(all).size).toBe(all.length);
    expect(all).not.toContain(20);
    expect(all).not.toContain(118);
    expect(addableIds('music')[0]).toBe(257);
    expect(addQuantityRange('consumable')).toEqual([1, 99]);
    expect(addQuantityRange('keyItem')).toEqual([1, 1]);
  });
  it('adds in the first free slot with the right category', () => {
    const out = simulateAddItem(slot, 100, 1);
    expect(out.inventory.find((i) => i.itemId === 100)).toMatchObject({ slot: 4, quantity: 1, category: 2 });
    expect(simulateAddItem(slot, 257, 1).inventory.at(-1)).toMatchObject({ category: 10 });
    expect(simulateAddItem(slot, 3, 9).inventory.at(-1)).toMatchObject({ category: 0, quantity: 9 });
    expect(slot.inventory.length).toBe(4);
  });
  it('rejects like the backend', () => {
    expect(code(() => simulateAddItem(slot, 1, 5))).toBe('item_exists');
    expect(code(() => simulateAddItem(slot, 20, 5))).toBe('use_set_gil');
    expect(code(() => simulateAddItem(slot, 118, 1))).toBe('item_not_addable');
    expect(code(() => simulateAddItem(slot, 3, 0))).toBe('out_of_range');
    expect(code(() => simulateAddItem(slot, 3, 100))).toBe('out_of_range');
    expect(code(() => simulateAddItem(slot, 100, 2))).toBe('out_of_range');
    expect(code(() => simulateRemoveItem(slot, 0))).toBe('use_set_gil');
    expect(code(() => simulateRemoveItem(slot, 9))).toBe('item_not_found');
  });
  it('add then remove restores the inventory', () => {
    const added = simulateAddItem(slot, 100, 1);
    expect(simulateRemoveItem(added, 4).inventory).toEqual(slot.inventory);
  });
  it('removing in the middle moves the last entry into the hole', () => {
    const added = simulateAddItem(slot, 100, 1);
    const out = simulateRemoveItem(added, 1);
    expect(out.inventory.map((i) => i.slot)).toEqual([0, 1, 2, 3]);
    expect(out.inventory.find((i) => i.itemId === 100)!.slot).toBe(1);
  });
  it('knows what can be removed', () => {
    expect(isRemovable(0, 1)).toBe(true);
    expect(isRemovable(1, 20)).toBe(false);
    expect(isRemovable(2, 118)).toBe(false);
    expect(isRemovable(8, 9001)).toBe(false);
  });
});

describe('materia add and remove (preview rules)', () => {
  const slot = demoSave.slot!;
  const code = (f: () => unknown) => { try { f(); } catch (e) { return (e as { code: string }).code; } return 'ok'; };

  it('lists the 53 observed ids without duplicates, 13017 excluded', () => {
    const ids = addableMateriaIds();
    expect(ids).toHaveLength(53);
    expect(new Set(ids).size).toBe(53);
    expect(ids).toContain(11008);
    expect(ids).toContain(14010);
    expect(ids).not.toContain(13017);
  });
  it('does not offer a summon materia that is already owned', () => {
    expect(offerableMateria(slot)).not.toContain(14005);
    expect(offerableMateria(slot)).toContain(14006);
    expect(offerableMateria(slot)).toContain(10003);
  });
  it('adds a level 1, 0 AP, ownerless materia in the first free entry', () => {
    const out = simulateAddMateria(slot, 10004);
    expect(out.materia.at(-1)).toEqual({ slot: 5, itemId: 10004, level: 1, ap: 0, owner: 9 });
    expect(slot.materia).toHaveLength(5);
    expect(simulateAddMateria(out, 10004).materia.filter((m) => m.itemId === 10004)).toHaveLength(2);
  });
  it('refuses unknown ids and a second summon', () => {
    expect(code(() => simulateAddMateria(slot, 13017))).toBe('materia_not_addable');
    expect(code(() => simulateAddMateria(slot, 5))).toBe('materia_not_addable');
    expect(code(() => simulateAddMateria(slot, 14005))).toBe('materia_exists');
  });
  it('removes only an ownerless, unreferenced materia and restores the list', () => {
    const added = simulateAddMateria(slot, 10004);
    expect(simulateRemoveMateria(added, 5).materia).toEqual(slot.materia);
    expect(code(() => simulateRemoveMateria(slot, 0))).toBe('materia_in_use');
    expect(code(() => simulateRemoveMateria({ ...slot, summonRefs: [3] }, 3))).toBe('materia_in_use');
    expect(code(() => simulateRemoveMateria({ ...slot, protectionRefs: [[2, -1, -1, -1, -1, -1, -1, -1]] }, 2))).toBe('materia_in_use');
    expect(code(() => simulateRemoveMateria(slot, 99))).toBe('materia_not_found');
    expect(isMateriaRemovable(slot, slot.materia[2])).toBe(true);
    expect(isMateriaRemovable(slot, slot.materia[0])).toBe(false);
  });
});
