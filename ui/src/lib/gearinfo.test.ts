import { describe, expect, it } from 'vitest';
import { gearInfo, socketCount } from './gearinfo';

describe('gearinfo', () => {
  it('reads weapon stats and base sockets', () => {
    const w = gearInfo(1001, 'en');
    expect(w?.attack).toBe(22);
    expect(w?.magicAttack).toBe(22);
    expect(w?.baseSockets).toBe(2);
    expect(w?.description).toContain('broadsword');
  });
  it('reads protection defenses and accessory effects in the chosen language', () => {
    expect(gearInfo(9001, 'fr')?.defense).toBe(10);
    expect(gearInfo(9017, 'fr')?.effects[0]).toContain('force');
  });
  it('has nothing for unknown ids', () => {
    expect(gearInfo(-1, 'en')).toBeUndefined();
    expect(gearInfo(undefined, 'en')).toBeUndefined();
  });
  it('rounds the socket count up to a pair', () => {
    expect(socketCount(2, -1)).toBe(2);
    expect(socketCount(1, 0)).toBe(2);
    expect(socketCount(2, 4)).toBe(6);
    expect(socketCount(0, -1)).toBe(0);
  });
});
