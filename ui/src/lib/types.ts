export type Section =
  | 'overview'
  | 'items'
  | 'materia'
  | 'gear'
  | 'characters'
  | 'progress'
  | 'about';

export interface SaveFileEntry { handle: number; name: string; size: number }
export interface SaveLocation { store: string; account: string; files: SaveFileEntry[] }

export interface ProgressDto {
  chapterNumber: number;
  chapterId: number;
  controlledCharacter: number;
  playTimeSeconds: number;
  savedAt: string;
  zoneName: string | null;
}
/** Materia in a socket of the protection sheet; role unconfirmed in game. */
export interface SocketedMateriaDto { position: number; materiaUid: number; itemId: number; level: number; ap: number }
export interface CharacterDto {
  id: number; level: number; available: boolean;
  hpCurrent: number; hpMax: number; mpCurrent: number; mpMax: number;
  experience: number; limitGauge: number;
  attack: number; magicAttack: number; defense: number; magicDefense: number;
  luck: number; strength: number; magic: number; vitality: number; spirit: number;
  protectionMateria: SocketedMateriaDto[];
}
export interface InventoryDto { slot: number; itemId: number; quantity: number; category: number }
/** `upgradeNodes`: ArrayIndex of the bought nodes of the weapon's upgrade sheet; null when the save has no sheet for it. */
export interface WeaponDto { slot: number; itemId: number; equipmentUid: number; materiaSlotRefs: number[]; upgradeNodes: number[] | null }
export interface EquipmentDto { character: number; weaponRef: number; armorRef: number; accessoryRef: number }
export interface MateriaDto { slot: number; itemId: number; level: number; ap: number; owner: number }
export interface ChapterDto { isActive: boolean; chapterId: number; partyStatus: number[] }
export interface SlotDto {
  gil: number | null;
  progress: ProgressDto;
  characters: CharacterDto[];
  inventory: InventoryDto[];
  weapons: WeaponDto[];
  equipment: EquipmentDto[];
  /** Socket references of the protection sheets (materia table indices, -1 = empty). */
  protectionRefs: number[][];
  /** Summon slot of each character (materia table index, -1 = empty). */
  summonRefs: number[];
  materia: MateriaDto[];
  chapter: ChapterDto | null;
}
export interface SaveDto {
  /** Opaque handle passed back to the backend to edit this file. */
  handle: number;
  fileName: string;
  kind: 'slot' | 'settings';
  writable: boolean;
  warnings: string[];
  issues: string[];
  slot: SlotDto | null;
}
export interface AppError { code: string; detail: string }
/** Result of an edit: the file re-read from disk and the name of the backup made before writing. */
export interface EditOutcome { save: SaveDto; backup: string | null }

/** Inventory categories as stored in the save. */
export const CAT = { consumable: 0, currency: 1, keyItem: 2, armor: 8, accessory: 9, music: 10 } as const;
