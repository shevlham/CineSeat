/**
 * Palet artwork poster yang deterministik per film. Film seed belum punya poster asli,
 * jadi `PosterArt` menggambar artwork tipografis dari slug + genre; jika `posterUrl`
 * diisi admin, gambar asli yang dipakai.
 */

export interface PosterPalette {
  /** Warna dasar gelap. */
  base: string;
  /** Warna cahaya utama. */
  glow: string;
  /** Warna aksen kedua. */
  accent: string;
  /** Sudut gradien (derajat). */
  angle: number;
  /** Posisi pusat cahaya (0..1). */
  focusX: number;
  focusY: number;
  /** Varian pola dekoratif 0..3. */
  motif: number;
}

/** Hash FNV-1a 32-bit — stabil antar-browser. */
export function hashString(input: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < input.length; i++) {
    h ^= input.charCodeAt(i);
    h = Math.imul(h, 0x01000193);
  }
  return h >>> 0;
}

/** Rentang hue per genre agar warna terasa sesuai suasana film. */
const GENRE_HUES: Record<string, [number, number]> = {
  horor: [0, 20],
  thriller: [200, 230],
  kriminal: [210, 240],
  aksi: [10, 35],
  'fiksi-ilmiah': [185, 215],
  drama: [25, 45],
  romantis: [330, 355],
  komedi: [40, 60],
  keluarga: [35, 55],
  animasi: [160, 190],
  petualangan: [140, 170],
};

export function posterPalette(slug: string, genreSlugs: readonly string[] = []): PosterPalette {
  const h = hashString(slug);
  const range = genreSlugs.map((g) => GENRE_HUES[g]).find(Boolean) ?? [0, 360];
  const span = range[1] - range[0];
  const hue = range[0] + (h % 1000) / 1000 * span;
  const accentHue = (hue + 30 + ((h >>> 10) % 60)) % 360;
  return {
    base: `hsl(${Math.round(hue)} 45% 8%)`,
    glow: `hsl(${Math.round(hue)} 85% 55%)`,
    accent: `hsl(${Math.round(accentHue)} 80% 60%)`,
    angle: (h >>> 4) % 360,
    focusX: 0.25 + ((h >>> 12) % 50) / 100,
    focusY: 0.2 + ((h >>> 18) % 40) / 100,
    motif: (h >>> 24) % 4,
  };
}
