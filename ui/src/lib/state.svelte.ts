import { loadPortraits, detectSaves, openSave, pickSave, toAppError, isDemo, setWriteMode, editGil, editItemQuantity, addItem, removeItem, editMateria, addMateria, removeMateria, editCharacter, editWeaponSocket, addWeapon, removeWeapon, openFolder } from './api';
import { catalogs, nameOf, type CatalogKind } from './names';
import { buildIndex, search, type SearchHit } from './search';
import { indexPortraits, portraitSrc } from './portraits';
import { dictionaries, fill, type Lang } from './i18n';
import type { CharacterValues } from './edit';
import type { AppError, SaveDto, SaveLocation, Section } from './types';

type Theme = 'dark' | 'light';

function stored<T extends string>(key: string, allowed: readonly T[], fallback: T): T {
  try {
    const v = localStorage.getItem(key);
    return allowed.includes(v as T) ? (v as T) : fallback;
  } catch {
    return fallback;
  }
}

function persist(key: string, value: string): void {
  try { localStorage.setItem(key, value); } catch { /* storage unavailable: keep the choice in memory */ }
}

class AppState {
  lang = $state<Lang>(stored('lang', ['fr', 'en'], navigator.language.startsWith('fr') ? 'fr' : 'en'));
  theme = $state<Theme>(stored('theme', ['dark', 'light'], 'dark'));
  section = $state<Section>('overview');
  query = $state('');
  save = $state<SaveDto | null>(null);
  locations = $state<SaveLocation[]>([]);
  error = $state<AppError | null>(null);
  busy = $state(false);
  /** Writing is off at every launch; the user must turn it on (the backend refuses edits until then). */
  writeEnabled = $state(false);
  /** The write-mode confirmation dialog is open. */
  confirmingWrite = $state(false);
  /** Message of the last successful edit, shown next to the edited value. */
  notice = $state<string | null>(null);
  /** Error of the last edit attempt (the open-file screen uses `error`). */
  editError = $state<AppError | null>(null);
  selectedCharacter = $state<number | null>(null);
  portraits = $state<Record<string, string>>({});
  readonly demo = isDemo;

  t = $derived(dictionaries[this.lang]);
  /** Playable characters of the open save (ids 0..6). */
  party = $derived((this.save?.slot?.characters ?? []).filter((c) => c.id <= 6));
  /** Character shown by the character screens: the selected one, else the controlled one, else the first available. */
  current = $derived(
    this.party.find((c) => c.id === this.selectedCharacter && c.available) ??
      this.party.find((c) => c.id === this.save?.slot?.progress.controlledCharacter && c.available) ??
      this.party.find((c) => c.available) ??
      null,
  );
  slot = $derived(this.save?.slot ?? null);
  searching = $derived(this.query.trim().length > 0);

  index = $derived(
    buildIndex(this.save, catalogs, (k, id) => this.name(k, id), {
      chapter: this.t.overview.chapter, character: this.t.nav.characters,
      quantity: this.t.common.quantity, level: this.t.common.level,
    }),
  );
  hits = $derived<SearchHit[]>(this.searching ? search(this.index, this.query) : []);

  /** Image supplied by the user for a character, if any. */
  portraitOf(id: number): string | undefined { return portraitSrc(id, this.portraits); }

  /** Localized name of a catalog entry, or `#id` when unknown. */
  name(kind: CatalogKind, id: number): string {
    if (kind === 'chapters') {
      return nameOf(catalogs.chapters, id, this.lang).replace(/^Chapter (\d+)$/, (_, n: string) =>
        fill(this.t.overview.chapter, { n }));
    }
    return nameOf(catalogs[kind], id, this.lang);
  }

  /** Party status label of a raw status value (translated when known). */
  partyStatus(status: number): string {
    return (this.t.partyStatus as Record<string, string>)[`s${status}`] ?? this.name('party_status', status);
  }

  applyTheme(): void {
    document.documentElement.dataset.theme = this.theme;
    document.documentElement.lang = this.lang;
  }

  setLang(l: Lang): void { this.lang = l; persist('lang', l); this.applyTheme(); }
  toggleTheme(): void { this.theme = this.theme === 'dark' ? 'light' : 'dark'; persist('theme', this.theme); this.applyTheme(); }
  go(s: Section): void { this.section = s; this.query = ''; }

  async init(): Promise<void> {
    this.applyTheme();
    void loadPortraits().then((p) => { this.portraits = indexPortraits(p); });
    try { this.locations = await detectSaves(); } catch (e) { this.error = toAppError(e); }
    // Browser preview only: `#characters` etc. opens the synthetic save on that section.
    // `#overview+write` also turns write mode on, `#overview+confirm` shows the confirmation dialog.
    const [wanted, ...flags] = location.hash.slice(1).split('+') as [Section, ...string[]];
    if (this.demo && wanted) {
      await this.open(1);
      this.section = wanted;
      if (flags.includes('write')) await this.setWrite(true);
      if (flags.includes('confirm')) this.confirmingWrite = true;
    }
  }

  private async run(job: () => Promise<SaveDto | null>): Promise<void> {
    this.busy = true;
    this.error = null;
    try {
      const s = await job();
      if (s) { this.save = s; this.section = 'overview'; this.query = ''; this.selectedCharacter = null; }
    } catch (e) {
      this.error = toAppError(e);
    } finally {
      this.busy = false;
    }
  }

  /** Turns write mode on or off. Resolves true if the mode is now on. */
  async setWrite(on: boolean): Promise<boolean> {
    this.editError = null;
    this.notice = null;
    try {
      this.writeEnabled = await setWriteMode(on);
    } catch (e) {
      this.writeEnabled = false;
      this.editError = toAppError(e);
    }
    return this.writeEnabled;
  }

  /** Writes a new gil value to the open save; the screen then shows the file as re-read from disk. */
  async setGil(value: number): Promise<boolean> {
    if (!this.save) return false;
    this.busy = true;
    this.editError = null;
    this.notice = null;
    try {
      const out = await editGil(this.save, value);
      this.save = out.save;
      this.notice = fill(this.t.write.done, { file: out.backup ?? '-' });
      return true;
    } catch (e) {
      this.editError = toAppError(e);
      return false;
    } finally {
      this.busy = false;
    }
  }

  /** Writes a new quantity for an inventory item. */
  async setQuantity(itemId: number, value: number): Promise<boolean> {
    if (!this.save) return false;
    this.busy = true;
    this.editError = null;
    this.notice = null;
    try {
      const out = await editItemQuantity(this.save, itemId, value);
      this.save = out.save;
      this.notice = fill(this.t.write.qtyDone, { file: out.backup ?? '-' });
      return true;
    } catch (e) {
      this.editError = toAppError(e);
      return false;
    } finally {
      this.busy = false;
    }
  }

  /** Adds an item (consumable, key item, music track) to the inventory. */
  async addItem(itemId: number, quantity: number): Promise<boolean> {
    return this.inventoryEdit(() => addItem(this.save!, itemId, quantity), this.t.write.addDone);
  }

  /** Removes the inventory entry at index `slot`. */
  async removeItem(slot: number): Promise<boolean> {
    return this.inventoryEdit(() => removeItem(this.save!, slot), this.t.write.removeDone);
  }

  private async inventoryEdit(run: () => Promise<{ save: SaveDto; backup: string | null }>, done: string): Promise<boolean> {
    if (!this.save) return false;
    this.busy = true;
    this.editError = null;
    this.notice = null;
    try {
      const out = await run();
      this.save = out.save;
      this.notice = fill(done, { file: out.backup ?? '-' });
      return true;
    } catch (e) {
      this.editError = toAppError(e);
      return false;
    } finally {
      this.busy = false;
    }
  }

  /** Adds a new materia (level 1, 0 AP, no owner) to the pouch. */
  async addMateria(itemId: number): Promise<boolean> {
    return this.inventoryEdit(() => addMateria(this.save!, itemId), this.t.write.matAddDone);
  }

  /** Removes the unused materia at table index `slot`. */
  async removeMateria(slot: number): Promise<boolean> {
    return this.inventoryEdit(() => removeMateria(this.save!, slot), this.t.write.matRemoveDone);
  }

  /** Adds a weapon (new, unupgraded, empty sockets). Not verified in game. */
  async addWeapon(itemId: number): Promise<boolean> {
    return this.inventoryEdit(() => addWeapon(this.save!, itemId), this.t.write.weaponAddDone);
  }

  /** Removes the last owned weapon (table index `weapon`). Not verified in game. */
  async removeWeapon(weapon: number): Promise<boolean> {
    return this.inventoryEdit(() => removeWeapon(this.save!, weapon), this.t.write.weaponRemoveDone);
  }

  /** Writes a new level and AP for a materia (table index `slot`). */
  async setMateria(slot: number, level: number, ap: number): Promise<boolean> {
    if (!this.save) return false;
    this.busy = true;
    this.editError = null;
    this.notice = null;
    try {
      const out = await editMateria(this.save, slot, level, ap);
      this.save = out.save;
      this.notice = fill(this.t.write.matDone, { file: out.backup ?? '-' });
      return true;
    } catch (e) {
      this.editError = toAppError(e);
      return false;
    } finally {
      this.busy = false;
    }
  }

  /** Writes new level, HP, MP and experience for a character. */
  async setCharacter(id: number, values: CharacterValues): Promise<boolean> {
    if (!this.save) return false;
    this.busy = true;
    this.editError = null;
    this.notice = null;
    try {
      const out = await editCharacter(this.save, id, values);
      this.save = out.save;
      this.notice = fill(this.t.write.charDone, { file: out.backup ?? '-' });
      return true;
    } catch (e) {
      this.editError = toAppError(e);
      return false;
    } finally {
      this.busy = false;
    }
  }

  /** Places a materia (table index) in a weapon socket, or empties the socket when `materia` is null. */
  async setWeaponSocket(weapon: number, position: number, materia: number | null): Promise<boolean> {
    if (!this.save) return false;
    this.busy = true;
    this.editError = null;
    this.notice = null;
    try {
      const out = await editWeaponSocket(this.save, weapon, position, materia);
      this.save = out.save;
      this.notice = fill(this.t.write.socketDone, { file: out.backup ?? '-' });
      return true;
    } catch (e) {
      this.editError = toAppError(e);
      return false;
    } finally {
      this.busy = false;
    }
  }

  async openFolder(kind: 'saves' | 'backups'): Promise<void> {
    this.editError = null;
    try {
      await openFolder(kind, kind === 'saves' ? this.save?.handle : undefined);
    } catch (e) {
      this.editError = toAppError(e);
    }
  }

  open(handle: number): Promise<void> { return this.run(() => openSave(handle)); }
  pick(): Promise<void> { return this.run(() => pickSave()); }
  close(): void {
    if (this.writeEnabled) void this.setWrite(false);
    this.save = null;
    this.error = null;
    this.editError = null;
    this.notice = null;
    this.query = '';
  }
}

export const app = new AppState();
