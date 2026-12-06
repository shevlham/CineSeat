import { describe, expect, it } from 'vitest';
import { dateTabLabel, formatDuration, formatRupiah, formatTime, localDateKey, upcomingDateKeys } from './format';
import { fromCents, minMoney, sumMoney, toCents } from './money';
import { hashString, posterPalette } from './poster';

describe('money', () => {
  it('sums decimal strings without float error', () => {
    expect(sumMoney(['0.10', '0.20'])).toBe('0.30');
    expect(sumMoney(['56250.00', '56250.00', '45000'])).toBe('157500.00');
    expect(sumMoney([])).toBe('0.00');
  });

  it('converts cents both ways', () => {
    expect(toCents('45000.5')).toBe(4500050n);
    expect(fromCents(-150n)).toBe('-1.50');
    expect(() => toCents('12,5')).toThrow();
  });

  it('finds the minimum price', () => {
    expect(minMoney(['62500.00', '45000.00', '80000.00'])).toBe('45000.00');
    expect(minMoney([])).toBeNull();
  });
});

describe('format', () => {
  it('formats rupiah and durations', () => {
    expect(formatRupiah('45000.00')).toBe('Rp 45.000');
    expect(formatDuration(128)).toBe('2j 8m');
    expect(formatDuration(45)).toBe('45m');
    expect(formatDuration(120)).toBe('2j');
  });

  it('uses Jakarta time for times and local dates', () => {
    expect(formatTime('2026-12-07T04:00:00Z')).toBe('11.00');
    // 18:00 UTC sudah tanggal berikutnya di WIB.
    expect(localDateKey('2026-12-06T18:00:00Z')).toBe('2026-12-07');
    expect(upcomingDateKeys(3, new Date('2026-12-06T18:00:00Z'))).toEqual([
      '2026-12-07',
      '2026-12-08',
      '2026-12-09',
    ]);
  });

  it('labels today and tomorrow', () => {
    expect(dateTabLabel('2026-12-07', '2026-12-07').top).toBe('Hari ini');
    expect(dateTabLabel('2026-12-08', '2026-12-07').top).toBe('Besok');
    expect(dateTabLabel('2026-12-09', '2026-12-07')).toEqual({ top: 'Rab', bottom: '9 Des' });
  });
});

describe('poster palette', () => {
  it('is deterministic per slug', () => {
    expect(hashString('orbit-sunyi')).toBe(hashString('orbit-sunyi'));
    expect(posterPalette('orbit-sunyi', ['fiksi-ilmiah'])).toEqual(posterPalette('orbit-sunyi', ['fiksi-ilmiah']));
    expect(posterPalette('a')).not.toEqual(posterPalette('b'));
  });
});
