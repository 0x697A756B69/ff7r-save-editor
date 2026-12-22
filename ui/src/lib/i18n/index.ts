import { fr, type Dict } from './fr';
import { en } from './en';

export type Lang = 'fr' | 'en';
export const LANGS: Lang[] = ['en', 'fr'];
export const dictionaries: Record<Lang, Dict> = { fr, en };

/** Replaces `{key}` placeholders. */
export function fill(template: string, vars: Record<string, string | number>): string {
  return template.replace(/\{(\w+)\}/g, (_, k: string) => String(vars[k] ?? ''));
}

/** Walks both dictionaries and lists the keys missing or empty in `b` compared to `a`. */
export function missingKeys(a: object, b: object, prefix = ''): string[] {
  const out: string[] = [];
  for (const [k, v] of Object.entries(a)) {
    const other = (b as Record<string, unknown>)[k];
    const path = prefix + k;
    if (typeof v === 'object' && v !== null) {
      if (typeof other !== 'object' || other === null) out.push(path);
      else out.push(...missingKeys(v, other, path + '.'));
    } else if (typeof other !== 'string' || other === '') out.push(path);
  }
  return out;
}
