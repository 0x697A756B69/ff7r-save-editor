import type { SaveDto, SaveLocation, CharacterDto, SocketedMateriaDto } from './types';

export const demoLocations: SaveLocation[] = [
  {
    store: 'steam',
    account: '<SteamID64>',
    files: [
      { handle: 1, name: 'ff7remake000.sav', size: 262144 },
      { handle: 2, name: 'ff7remakecommon.sav', size: 8192 },
    ],
  },
];

const base = { attack: 120, magicAttack: 90, defense: 80, magicDefense: 70, luck: 12, strength: 30, magic: 24, vitality: 28, spirit: 22, experience: 48210, limitGauge: 100 };
const none: SocketedMateriaDto[] = [];
const chars: CharacterDto[] = [
  { id: 0, level: 31, available: true, hpCurrent: 1210, hpMax: 1320, mpCurrent: 90, mpMax: 110, ...base, protectionMateria: [{ position: 0, materiaUid: 3, itemId: 10001, level: 1, ap: 300 }, { position: 2, materiaUid: 4, itemId: 10002, level: 2, ap: 900 }] },
  { id: 1, level: 30, available: true, hpCurrent: 1500, hpMax: 1500, mpCurrent: 60, mpMax: 70, ...base, protectionMateria: none },
  { id: 2, level: 30, available: true, hpCurrent: 980, hpMax: 1100, mpCurrent: 75, mpMax: 80, ...base, protectionMateria: none },
  { id: 3, level: 29, available: true, hpCurrent: 800, hpMax: 900, mpCurrent: 160, mpMax: 170, ...base, protectionMateria: none },
  { id: 4, level: 1, available: false, hpCurrent: 0, hpMax: 0, mpCurrent: 0, mpMax: 0, ...base, protectionMateria: none },
];

/** Synthetic save used only in the browser preview. */
export const demoSave: SaveDto = {
  handle: 1,
  fileName: 'ff7remake000.sav',
  kind: 'slot',
  writable: true,
  warnings: [],
  issues: [],
  slot: {
    gil: 123456,
    progress: { chapterNumber: 8, chapterId: 8, controlledCharacter: 0, playTimeSeconds: 41520, savedAt: '2026-01-15 20:41:09', zoneName: null },
    characters: chars,
    inventory: [
      { slot: 0, itemId: 20, quantity: 123456, category: 1 },
      { slot: 1, itemId: 1, quantity: 12, category: 0 },
      { slot: 2, itemId: 2, quantity: 5, category: 0 },
      { slot: 3, itemId: 99999, quantity: 1, category: 2 },
    ],
    weapons: [{ slot: 0, itemId: 1001, equipmentUid: 1, materiaSlotRefs: [0, 1, -1, -1, -1, -1, -1, -1], upgradeNodes: [] }],
    equipment: [{ character: 0, weaponRef: 0, armorRef: -1, accessoryRef: -1 }],
    protectionRefs: [],
    summonRefs: [],
    materia: [
      { slot: 0, itemId: 10001, level: 2, ap: 500, owner: 0 },
      { slot: 1, itemId: 10002, level: 1, ap: 200, owner: 0 },
      { slot: 2, itemId: 10003, level: 1, ap: 0, owner: 9 },
      { slot: 3, itemId: 11001, level: 1, ap: 40, owner: 9 },
      { slot: 4, itemId: 14005, level: 1, ap: 0, owner: 9 },
    ],
    chapter: { isActive: true, chapterId: 8, partyStatus: [1, 1, 1, 2, 0, 0, 0, 0] },
  },
};
