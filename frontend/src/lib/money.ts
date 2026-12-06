/**
 * Aritmetika uang tanpa float: nilai desimal string ("45000.00") diubah ke sen (BigInt),
 * dijumlahkan, lalu dikembalikan sebagai string dua desimal.
 */

export function toCents(amount: string): bigint {
  const trimmed = amount.trim();
  const match = /^(-)?(\d+)(?:\.(\d{1,2}))?$/.exec(trimmed);
  if (!match) throw new Error(`Invalid money value: ${amount}`);
  const [, sign, whole = '0', frac = ''] = match;
  const cents = BigInt(whole) * 100n + BigInt(frac.padEnd(2, '0') || '0');
  return sign ? -cents : cents;
}

export function fromCents(cents: bigint): string {
  const negative = cents < 0n;
  const abs = negative ? -cents : cents;
  const whole = abs / 100n;
  const frac = (abs % 100n).toString().padStart(2, '0');
  return `${negative ? '-' : ''}${whole}.${frac}`;
}

export function sumMoney(amounts: readonly string[]): string {
  return fromCents(amounts.reduce((acc, a) => acc + toCents(a), 0n));
}

/** Nilai terkecil dari beberapa harga (mis. "mulai Rp45.000"). */
export function minMoney(amounts: readonly string[]): string | null {
  if (amounts.length === 0) return null;
  let min = toCents(amounts[0] as string);
  for (const a of amounts) {
    const c = toCents(a);
    if (c < min) min = c;
  }
  return fromCents(min);
}
