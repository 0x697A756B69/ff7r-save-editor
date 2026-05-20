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

/** Original emblem and color of a character (no game artwork). */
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
