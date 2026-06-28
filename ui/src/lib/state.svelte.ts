import { loadPortraits, detectSaves, openSave, pickSave, toAppError, isDemo } from './api';
import { catalogs, nameOf, type CatalogKind } from './names';
import { buildIndex, search, type SearchHit } from './search';
import { indexPortraits, portraitSrc } from './portraits';
import { dictionaries, fill, type Lang } from './i18n';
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
    const wanted = location.hash.slice(1) as Section;
    if (this.demo && wanted) {
      await this.open(1);
      this.section = wanted;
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

  open(handle: number): Promise<void> { return this.run(() => openSave(handle)); }
  pick(): Promise<void> { return this.run(() => pickSave()); }
  close(): void { this.save = null; this.error = null; this.query = ''; }
}

export const app = new AppState();
