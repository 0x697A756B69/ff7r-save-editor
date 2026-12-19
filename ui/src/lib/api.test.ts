import { describe, expect, it } from 'vitest';
import { addMateria, removeMateria, editMateria, addItem, removeItem, editWeaponSocket, editCharacter, editGil, editItemQuantity, openFolder, setWriteMode, isDemo } from './api';
import { demoSave } from './demo';
import { GIL_MAX } from './edit';

describe('demo backend', () => {
  it('runs in demo mode outside the desktop app', () => {
    expect(isDemo).toBe(true);
  });
  it('simulates write mode', async () => {
    expect(await setWriteMode(true, 'en')).toBe(true);
    expect(await setWriteMode(false, 'en')).toBe(false);
  });
  it('simulates a gil edit without touching the source object', async () => {
    const before = demoSave.slot?.gil;
    const out = await editGil(demoSave, GIL_MAX);
    expect(out.save.slot?.gil).toBe(GIL_MAX);
    expect(out.save.handle).toBe(demoSave.handle);
    expect(out.backup).toBeTruthy();
    expect(demoSave.slot?.gil).toBe(before);
  });
  it('refuses values outside the range with the backend error code', async () => {
    for (const v of [-1, GIL_MAX + 1, 1.5]) {
      await expect(editGil(demoSave, v)).rejects.toMatchObject({ code: 'out_of_range' });
    }
  });
  it('simulates a quantity edit', async () => {
    const it0 = demoSave.slot!.inventory.find((i) => i.itemId > 0)!;
    const out = await editItemQuantity(demoSave, it0.itemId, 42);
    expect(out.save.slot!.inventory.find((i) => i.itemId === it0.itemId)!.quantity).toBe(42);
    expect(demoSave.slot!.inventory.find((i) => i.itemId === it0.itemId)!.quantity).toBe(it0.quantity);
    expect(out.backup).toBe('demo.bak');
  });
  it('refuses bad quantities and unknown items', async () => {
    const id = demoSave.slot!.inventory[0].itemId;
    for (const v of [0, 100, 1.5]) await expect(editItemQuantity(demoSave, id, v)).rejects.toMatchObject({ code: 'out_of_range' });
    await expect(editItemQuantity(demoSave, -12345, 5)).rejects.toMatchObject({ code: 'item_not_found' });
  });
  it('simulates adding and removing an item', async () => {
    const added = await addItem(demoSave, 100, 1);
    expect(added.save.slot!.inventory.some((i) => i.itemId === 100)).toBe(true);
    expect(demoSave.slot!.inventory.some((i) => i.itemId === 100)).toBe(false);
    const slot = added.save.slot!.inventory.find((i) => i.itemId === 100)!.slot;
    const removed = await removeItem(added.save, slot);
    expect(removed.save.slot!.inventory).toEqual(demoSave.slot!.inventory);
    await expect(addItem(demoSave, 1, 5)).rejects.toMatchObject({ code: 'item_exists' });
    await expect(removeItem(demoSave, 0)).rejects.toMatchObject({ code: 'use_set_gil' });
  });
  it('simulates adding and removing a materia', async () => {
    const added = await addMateria(demoSave, 10004);
    expect(added.save.slot!.materia.some((m) => m.itemId === 10004)).toBe(true);
    expect(demoSave.slot!.materia.some((m) => m.itemId === 10004)).toBe(false);
    const removed = await removeMateria(added.save, 5);
    expect(removed.save.slot!.materia).toEqual(demoSave.slot!.materia);
    await expect(addMateria(demoSave, 14005)).rejects.toMatchObject({ code: 'materia_exists' });
    await expect(removeMateria(demoSave, 0)).rejects.toMatchObject({ code: 'materia_in_use' });
  });
  it('limits materia level and AP with the per-materia table', async () => {
    // Slot 0 is 10001 (max level 4; 300 / 750 / 1200 AP per level).
    const ok = await editMateria(demoSave, 0, 4, 1200);
    expect(ok.save.slot!.materia[0]).toMatchObject({ level: 4, ap: 1200 });
    for (const [l, a] of [[5, 0], [0, 0], [2, 751], [4, 1201], [1, 301]]) {
      await expect(editMateria(demoSave, 0, l, a), `${l} ${a}`).rejects.toMatchObject({ code: 'out_of_range' });
    }
    await expect(editMateria(demoSave, 99, 1, 0)).rejects.toMatchObject({ code: 'materia_not_found' });
  });
  it('simulates a character edit', async () => {
    const v = { level: 40, hpCurrent: 100, hpMax: 2000, mpCurrent: 10, mpMax: 120, experience: 5000 };
    const out = await editCharacter(demoSave, 0, v);
    expect(out.save.slot!.characters[0]).toMatchObject(v);
    expect(demoSave.slot!.characters[0].level).not.toBe(40);
    expect(out.backup).toBe('demo.bak');
  });
  it('refuses bad character edits like the backend', async () => {
    const v = { level: 40, hpCurrent: 100, hpMax: 2000, mpCurrent: 10, mpMax: 120, experience: 5000 };
    for (const bad of [{ level: 51 }, { hpCurrent: 3000 }, { mpMax: 153 }, { experience: -1 }]) {
      await expect(editCharacter(demoSave, 0, { ...v, ...bad })).rejects.toMatchObject({ code: 'out_of_range' });
    }
    await expect(editCharacter(demoSave, 4, v)).rejects.toMatchObject({ code: 'character_unavailable' });
    await expect(editCharacter(demoSave, 7, v)).rejects.toMatchObject({ code: 'character_not_found' });
  });
  it('simulates a weapon socket edit and refuses unsafe ones like the backend', async () => {
    const out = await editWeaponSocket(demoSave, 0, 1, 2);
    expect(out.save.slot!.weapons[0].materiaSlotRefs[1]).toBe(2);
    expect(out.backup).toBe('demo.bak');
    expect(demoSave.slot!.weapons[0].materiaSlotRefs[1]).toBe(1);
    await expect(editWeaponSocket(demoSave, 0, 1, 0)).rejects.toMatchObject({ code: 'materia_in_use' });
    await expect(editWeaponSocket(demoSave, 0, 5, 2)).rejects.toMatchObject({ code: 'socket_out_of_range' });
  });
  it('open folder is a no-op in demo', async () => {
    await expect(openFolder('backups')).resolves.toBeUndefined();
  });
});
