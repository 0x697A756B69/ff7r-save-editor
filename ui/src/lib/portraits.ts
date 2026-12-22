export type Emblem = 'spikes' | 'ring' | 'chevrons' | 'petals' | 'flame' | 'shuriken' | 'blades' | 'plain';

const TABLE: Record<number, { color: string; emblem: Emblem }> = {
  0: { color: '#4f86e8', emblem: 'spikes' },
  1: { color: '#d9803a', emblem: 'ring' },
  2: { color: '#d94f6c', emblem: 'chevrons' },
  3: { color: '#d97fb0', emblem: 'petals' },
  4: { color: '#d4553a', emblem: 'flame' },
  5: { color: '#4fae6e', emblem: 'shuriken' },
  6: { color: '#3aa6a0', emblem: 'blades' },
};

/** File stem expected in the portraits folder, per character id. Mirrors the backend whitelist. */
export const PORTRAIT_FILES: Record<number, string> = {
  0: 'cloud', 1: 'barret', 2: 'tifa', 3: 'aerith', 4: 'redxiii', 5: 'yuffie', 6: 'sonon',
};

export interface PortraitFile { name: string; dataUrl: string }

/** Portrait file name (without extension) of a character, or undefined for unknown ids. */
export function portraitName(id: number): string | undefined {
  return PORTRAIT_FILES[id];
}

/** Indexes loaded portraits by name; ignores anything not on the whitelist or not an image data URL. */
export function indexPortraits(files: PortraitFile[]): Record<string, string> {
  const allowed = new Set(Object.values(PORTRAIT_FILES));
  const out: Record<string, string> = {};
  for (const f of files) {
    if (allowed.has(f.name) && /^data:image\/(png|jpeg|webp);base64,/.test(f.dataUrl)) out[f.name] = f.dataUrl;
  }
  return out;
}

/** User-supplied image of a character, or undefined: callers then draw the built-in emblem. */
export function portraitSrc(id: number, loaded: Record<string, string>): string | undefined {
  const name = portraitName(id);
  return name ? loaded[name] : undefined;
}

/** Portrait shipped with the application (ui/public/portraits), undefined for unknown ids. */
export function bundledPortrait(id: number): string | undefined {
  const name = portraitName(id);
  return name ? `/portraits/${name}.webp` : undefined;
}

/** Original emblem and color of a character, drawn when there is no image. */
export function portrait(id: number): { color: string; emblem: Emblem } {
  return TABLE[id] ?? { color: '#6b7399', emblem: 'plain' };
}

/** SVG polygon points of a star centered at (60, 60). */
export function star(points: number, outer: number, inner: number): string {
  const out: string[] = [];
  for (let i = 0; i < points * 2; i++) {
    const r = i % 2 === 0 ? outer : inner;
    const a = (Math.PI * i) / points - Math.PI / 2;
    out.push(`${(60 + r * Math.cos(a)).toFixed(1)},${(60 + r * Math.sin(a)).toFixed(1)}`);
  }
  return out.join(' ');
}

/** Orb color of a materia category. */
export function materiaColor(category: string | undefined): string {
  switch (category) {
    case 'magic': return '#3fcf7a';
    case 'command': return '#f0c63e';
    case 'support': return '#4f9bf0';
    case 'summon': return '#e5534b';
    case 'complete': return '#b07cf0';
    case 'independent': return '#e8903a';
    default: return '#8890b5';
  }
}
