import index from './icons.json';
import { CAT } from './types';

/** Kinds of the per-id icon index built by scripts/build_icons.py. */
export type IconKind = 'weapon' | 'armor' | 'accessory' | 'keyItem' | 'other' | 'materia';

const byId = index.byId as Record<IconKind, Record<string, string>>;
const known = new Set<string>(index.generic as string[]);

/** Served path of an icon file (the WebP files live in ui/public/icons). */
export function iconUrl(name: string): string {
  return `/icons/${name}.${index.ext}`;
}

/** Icon of one game object by its save id, or undefined when the game has none. */
export function iconFor(kind: IconKind, id: number): string | undefined {
  return byId[kind]?.[String(id)];
}

/** Type icon used when an object has no icon of its own. */
const COVER: Record<'weapon' | 'armor' | 'accessory' | 'item' | 'keyItem' | 'materia' | 'music', string> = {
  weapon: 'U_Com_Billboard_ItemCover_Weapon',
  armor: 'U_Com_Billboard_ItemCover_Protector',
  accessory: 'U_Com_Billboard_ItemCover_Accessory',
  item: 'U_Icon_Item_00',
  keyItem: 'U_Icon_Item_01',
  materia: 'U_Com_Billboard_ItemCover_Materia',
  music: 'U_Com_Billboard_ItemCover_Record',
};

/** Weapon, armor or accessory icon with the type icon as fallback. */
export function gearIcon(kind: 'weapon' | 'armor' | 'accessory', id: number): string {
  return iconFor(kind, id) ?? COVER[kind];
}

/** Inventory entry icon: key items and jukebox discs have their own, consumables share one flask. */
export function inventoryIcon(category: number, id: number): string {
  if (category === CAT.currency) return 'U_Icon_Gil';
  if (category === CAT.keyItem) return iconFor('keyItem', id) ?? COVER.keyItem;
  if (category === CAT.music) return iconFor('other', id) ?? COVER.music;
  if (category === CAT.armor) return gearIcon('armor', id);
  if (category === CAT.accessory) return gearIcon('accessory', id);
  return COVER.item;
}

/** Orb of a materia (colour from its category, as the game does). */
export function materiaIcon(id: number): string {
  return iconFor('materia', id) ?? COVER.materia;
}

const STATS: Record<string, string> = {
  attack: 'U_Icon_PhysicalAttack', magicAttack: 'U_Icon_MagicalAttack',
  defense: 'U_Icon_PhysicalDefense', magicDefense: 'U_Icon_MagicalDefense',
  strength: 'U_Icon_Strength', magic: 'U_Icon_MagicalPower', vitality: 'U_Icon_Vitality',
  spirit: 'U_Icon_Mind', luck: 'U_Icon_Luck',
};

/** Icon of a character stat, or undefined for an unknown key. */
export function statIcon(key: string): string | undefined {
  const name = STATS[key];
  return name && known.has(name) ? name : undefined;
}
