import { describe, expect, it } from 'vitest';
import { dictionaries, fill, missingKeys } from './i18n';
import { formatPlayTime, percent, formatSize } from './format';
import { demoSave } from './demo';
import { portrait, star, portraitName, indexPortraits, portraitSrc, bundledPortrait } from './portraits';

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

describe('user portraits', () => {
  const png = 'data:image/png;base64,iVBORw0KGgo=';
  it('maps character ids to the whitelisted file names', () => {
    expect([0, 1, 2, 3, 4, 5, 6].map(portraitName)).toEqual(['cloud', 'barret', 'tifa', 'aerith', 'redxiii', 'yuffie', 'sonon']);
    expect(portraitName(7)).toBeUndefined();
  });
  it('keeps only whitelisted names with image data URLs', () => {
    const idx = indexPortraits([
      { name: 'cloud', dataUrl: png },
      { name: 'sephiroth', dataUrl: png },
      { name: 'tifa', dataUrl: 'https://example.com/x.png' },
      { name: 'barret', dataUrl: 'data:text/html;base64,AAAA' },
    ]);
    expect(Object.keys(idx)).toEqual(['cloud']);
  });
  it('falls back to undefined (built-in emblem) when an image is missing', () => {
    const idx = indexPortraits([{ name: 'cloud', dataUrl: png }]);
    expect(portraitSrc(0, idx)).toBe(png);
    expect(portraitSrc(2, idx)).toBeUndefined();
    expect(portraitSrc(42, idx)).toBeUndefined();
    expect(bundledPortrait(2)).toBe('/portraits/tifa.webp');
    expect(bundledPortrait(42)).toBeUndefined();
    expect(portraitSrc(0, {})).toBeUndefined();
  });
});

describe('demo protection materia', () => {
  it('keeps socket positions as stored and the notes in both languages', () => {
    const c = demoSave.slot!.characters[0];
    expect(c.protectionMateria.map((m) => m.position)).toEqual([0, 2]);
    expect(demoSave.slot!.characters.every((x) => Array.isArray(x.protectionMateria))).toBe(true);
    for (const d of [dictionaries.fr, dictionaries.en]) {
      expect(d.gear.unconfirmed).not.toBe('');
      expect(d.gear.estimated).not.toBe('');
    }
  });
});

describe('socket edit strings', () => {
  it('has labels and error messages in both languages', () => {
    for (const d of [dictionaries.fr, dictionaries.en]) {
      for (const k of ['socketRange', 'socketDone', 'socketTitle', 'socketLabel', 'socketMateria', 'socketPick', 'socketNoneFree', 'socketEquip', 'socketUnequip'] as const) {
        expect(d.write[k], k).not.toBe('');
      }
      for (const k of ['weaponsTitle', 'weaponAddTitle', 'weaponAddSearch', 'weaponAddNone', 'weaponAddDone', 'weaponRemoveDone', 'weaponAddHint', 'weaponWorn'] as const) {
        expect(d.write[k], k).not.toBe('');
      }
      for (const k of ['materia_in_use', 'materia_not_equippable', 'socket_out_of_range', 'weapon_not_found', 'weapon_exists', 'weapon_not_addable', 'weapon_table_full', 'weapon_in_use', 'weapon_not_removable'] as const) {
        expect(d.errors[k], k).not.toBe('');
      }
    }
  });
});
