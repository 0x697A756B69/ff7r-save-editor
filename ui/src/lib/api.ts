import { invoke } from '@tauri-apps/api/core';
import type { AppError, SaveDto, SaveLocation } from './types';
import type { PortraitFile } from './portraits';
import { demoLocations, demoSave } from './demo';

/** True when running in a plain browser (dev preview): no backend, synthetic data. */
export const isDemo = !(typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window);

export function toAppError(e: unknown): AppError {
  if (e && typeof e === 'object' && 'code' in e) {
    const { code, detail } = e as AppError;
    return { code: String(code), detail: String(detail ?? '') };
  }
  return { code: 'unknown', detail: '' };
}

export async function detectSaves(): Promise<SaveLocation[]> {
  return isDemo ? demoLocations : invoke<SaveLocation[]>('detect_saves');
}

export async function openSave(handle: number): Promise<SaveDto> {
  return isDemo ? demoSave : invoke<SaveDto>('open_save', { handle });
}

/** Native file dialog (driven by the backend). Resolves to null if cancelled. */
export async function pickSave(): Promise<SaveDto | null> {
  return isDemo ? demoSave : invoke<SaveDto | null>('pick_save');
}

/** Optional user-supplied portraits, read by the backend from its fixed folder. Never fails. */
export async function loadPortraits(): Promise<PortraitFile[]> {
  if (isDemo) return loadDevPortraits();
  try {
    return await invoke<PortraitFile[]>('load_portraits');
  } catch {
    return [];
  }
}

declare const __DEV_PORTRAITS__: string;

/** Dev server only: reads the repository portraits folder through Vite so the preview shows them. */
async function loadDevPortraits(): Promise<PortraitFile[]> {
  if (!__DEV_PORTRAITS__) return [];
  const names = ['cloud', 'barret', 'tifa', 'aerith', 'redxiii', 'yuffie', 'sonon'];
  const out: PortraitFile[] = [];
  for (const name of names) {
    try {
      const r = await fetch(`/@fs/${__DEV_PORTRAITS__}/${name}.png`);
      if (!r.ok || !r.headers.get('content-type')?.startsWith('image/')) continue;
      const blob = await r.blob();
      const dataUrl = await new Promise<string>((ok, ko) => {
        const fr = new FileReader();
        fr.onload = () => ok(String(fr.result));
        fr.onerror = () => ko(fr.error);
        fr.readAsDataURL(blob);
      });
      out.push({ name, dataUrl });
    } catch { /* missing portrait: emblem fallback */ }
  }
  return out;
}
