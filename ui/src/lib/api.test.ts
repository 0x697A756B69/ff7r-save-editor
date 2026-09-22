import { describe, expect, it } from 'vitest';
import { editGil, setWriteMode, isDemo } from './api';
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
});
