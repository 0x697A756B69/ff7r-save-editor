import { describe, expect, it } from 'vitest';
import { GIL_MAX, parseGil, parseMateriaAp, parseMateriaLevel, parseQuantity } from './edit';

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

describe('parseMateriaLevel', () => {
  it('accepts 1..5', () => {
    expect(parseMateriaLevel('1')).toBe(1);
    expect(parseMateriaLevel(' 5 ')).toBe(5);
  });
  it('rejects the rest', () => {
    for (const bad of ['', '0', '6', '-1', '1.5', '10', 'x']) expect(parseMateriaLevel(bad), bad).toBeNull();
  });
});

describe('parseMateriaAp', () => {
  it('accepts 0..10000', () => {
    expect(parseMateriaAp('0')).toBe(0);
    expect(parseMateriaAp('10 000')).toBe(10000);
  });
  it('rejects the rest', () => {
    for (const bad of ['', '-1', '10001', '99999', '1.5', '1e3', 'abc']) expect(parseMateriaAp(bad), bad).toBeNull();
  });
});
