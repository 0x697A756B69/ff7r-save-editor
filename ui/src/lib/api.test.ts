import { describe, expect, it } from 'vitest';
import { editGil, editItemQuantity, openFolder, setWriteMode, isDemo } from './api';
import { demoSave } from './demo';
import { GIL_MAX } from './edit';

describe('demo backend', () => {
  it('runs in demo mode outside the desktop app', () => {
    expect(isDemo).toBe(true);
  });
  it('simulates write mode', async () => {
    expect(await setWriteMode(true)).toBe(true);
    expect(await setWriteMode(false)).toBe(false);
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
  it('open folder is a no-op in demo', async () => {
    await expect(openFolder('backups')).resolves.toBeUndefined();
  });
});
