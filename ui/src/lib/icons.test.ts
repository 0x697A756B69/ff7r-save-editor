import { describe, expect, it } from 'vitest';
import { gearIcon, iconFor, inventoryIcon, materiaIcon, statIcon, iconUrl } from './icons';
import { CAT } from './types';

describe('icons', () => {
  it('finds the icon of known objects', () => {
    expect(iconFor('weapon', 1001)).toBe('U_Com_Billboard_W_TSW_0001');
    expect(iconFor('accessory', 9017)).toBe('U_Com_Billboard_E_ACC_0001');
  });
  it('colours materia by category', () => {
    expect(materiaIcon(10001)).toBe('U_Icon_Materia_Green');
  });
  it('falls back to the type icon when an object has none', () => {
    expect(gearIcon('weapon', 5001)).toBe('U_Com_Billboard_ItemCover_Weapon');
    expect(gearIcon('accessory', 9069)).toBe('U_Com_Billboard_ItemCover_Accessory');
    expect(materiaIcon(-1)).toBe('U_Com_Billboard_ItemCover_Materia');
  });
  it('picks inventory icons by category', () => {
    expect(inventoryIcon(CAT.consumable, 1)).toBe('U_Icon_Item_00');
    expect(inventoryIcon(CAT.currency, 20)).toBe('U_Icon_Gil');
    expect(inventoryIcon(CAT.keyItem, -5)).toBe('U_Icon_Item_01');
  });
  it('knows every stat icon file', () => {
    for (const k of ['attack', 'magicAttack', 'defense', 'magicDefense', 'strength', 'magic', 'vitality', 'spirit', 'luck']) {
      expect(statIcon(k), k).toBeTruthy();
    }
    expect(statIcon('nope')).toBeUndefined();
  });
  it('builds a served path', () => {
    expect(iconUrl('U_Icon_Gil')).toBe('/icons/U_Icon_Gil.webp');
  });
});
