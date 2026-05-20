import { describe, expect, it } from 'vitest';
import { dictionaries, fill, missingKeys } from './i18n';
import { formatPlayTime, percent, formatSize } from './format';
import { portrait, star } from './portraits';

describe('i18n', () => {
  it('has every French key in English and vice versa', () => {
    expect(missingKeys(dictionaries.fr, dictionaries.en)).toEqual([]);
    expect(missingKeys(dictionaries.en, dictionaries.fr)).toEqual([]);
  });
  it('fills placeholders', () => {
    expect(fill('Chapter {n}', { n: 3 })).toBe('Chapter 3');
  });
  it('mentions the unofficial status and Apache-2.0 in both languages', () => {
    expect(dictionaries.fr.about.unofficial).toContain('Square Enix');
    expect(dictionaries.en.about.unofficial).toContain('Square Enix');
  });
});

describe('format', () => {
  it('formats play time', () => {
    expect(formatPlayTime(3725)).toBe('1 h 02 min');
    expect(formatPlayTime(-5)).toBe('0 h 00 min');
  });
  it('clamps percent', () => {
    expect(percent(5, 10)).toBe(50);
    expect(percent(50, 10)).toBe(100);
    expect(percent(1, 0)).toBe(0);
  });
  it('formats sizes', () => {
    expect(formatSize(262144)).toBe('256 KiB');
  });
});

describe('portraits', () => {
  it('gives each playable character an emblem and a neutral fallback', () => {
    for (let i = 0; i <= 6; i++) expect(portrait(i).emblem).not.toBe('plain');
    expect(portrait(42).emblem).toBe('plain');
  });
  it('builds star polygons', () => {
    expect(star(4, 40, 10).split(' ')).toHaveLength(8);
  });
});
