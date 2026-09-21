import { describe, expect, it } from 'vitest';
import { GIL_MAX, parseGil } from './edit';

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
