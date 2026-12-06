/** Format tampilan: Rupiah, durasi, tanggal & jam dalam zona waktu bioskop (WIB). */

export const CINEMA_TIME_ZONE = 'Asia/Jakarta';

const rupiah = new Intl.NumberFormat('id-ID', {
  style: 'currency',
  currency: 'IDR',
  maximumFractionDigits: 0,
});

/** "45000.00" → "Rp 45.000". Hanya untuk tampilan; total dihitung dengan `money.ts`. */
export function formatRupiah(amount: string | number): string {
  const n = typeof amount === 'number' ? amount : Number(amount);
  return Number.isFinite(n) ? rupiah.format(n).replace(/ /g, ' ') : '-';
}

/** 128 → "2j 8m". */
export function formatDuration(minutes: number): string {
  const h = Math.floor(minutes / 60);
  const m = minutes % 60;
  if (h === 0) return `${m}m`;
  return m === 0 ? `${h}j` : `${h}j ${m}m`;
}

const timeFmt = new Intl.DateTimeFormat('id-ID', {
  timeZone: CINEMA_TIME_ZONE,
  hour: '2-digit',
  minute: '2-digit',
  hour12: false,
});

/** "2026-12-07T04:00:00Z" → "11.00" (WIB). */
export function formatTime(iso: string): string {
  return timeFmt.format(new Date(iso)).replace(':', '.');
}

const keyFmt = new Intl.DateTimeFormat('en-CA', {
  timeZone: CINEMA_TIME_ZONE,
  year: 'numeric',
  month: '2-digit',
  day: '2-digit',
});

/** Tanggal lokal bioskop "YYYY-MM-DD" untuk sebuah waktu. */
export function localDateKey(value: string | Date): string {
  return keyFmt.format(typeof value === 'string' ? new Date(value) : value);
}

/** `n` tanggal lokal berturut-turut mulai hari ini. */
export function upcomingDateKeys(n: number, now: Date = new Date()): string[] {
  const keys: string[] = [];
  for (let i = 0; i < n; i++) {
    keys.push(localDateKey(new Date(now.getTime() + i * 86_400_000)));
  }
  return keys;
}

const weekdayFmt = new Intl.DateTimeFormat('id-ID', { weekday: 'short', timeZone: 'UTC' });
const dayMonthFmt = new Intl.DateTimeFormat('id-ID', { day: 'numeric', month: 'short', timeZone: 'UTC' });
const longFmt = new Intl.DateTimeFormat('id-ID', {
  weekday: 'long',
  day: 'numeric',
  month: 'long',
  year: 'numeric',
  timeZone: 'UTC',
});

function keyToUtcDate(key: string): Date {
  return new Date(`${key}T00:00:00Z`);
}

/** Label tab tanggal: { top: "Hari ini" | "Sen", bottom: "7 Des" }. */
export function dateTabLabel(key: string, todayKey: string = localDateKey(new Date())): { top: string; bottom: string } {
  const date = keyToUtcDate(key);
  const diff = Math.round((date.getTime() - keyToUtcDate(todayKey).getTime()) / 86_400_000);
  const top = diff === 0 ? 'Hari ini' : diff === 1 ? 'Besok' : weekdayFmt.format(date).replace('.', '');
  return { top, bottom: dayMonthFmt.format(date).replace('.', '') };
}

/** "Senin, 7 Desember 2026". */
export function formatLongDate(key: string): string {
  return longFmt.format(keyToUtcDate(key));
}

export function releaseYear(date: string): string {
  return date.slice(0, 4);
}

const releaseFmt = new Intl.DateTimeFormat('id-ID', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' });

export function formatReleaseDate(date: string): string {
  return releaseFmt.format(keyToUtcDate(date));
}
