/**
 * Port TypeScript dari generator kursi backend (`backend/src/services/layout_generator.rs`).
 * Dipakai untuk pratinjau langsung di editor layout admin. Kursi yang DISIMPAN selalu dari
 * backend; kesamaan hasil keduanya dijaga oleh golden fixture di `docs/fixtures/`.
 */

import type { LayoutConfig, SeatCategory, Vec3 } from '@/types/auditorium';

export interface GeneratedSeat {
  rowLabel: string;
  seatNumber: number;
  label: string;
  category: SeatCategory;
  position: Vec3;
  rotationY: number;
  isActive: boolean;
}

/** 0 → "A", 25 → "Z", 26 → "AA". */
export function rowLabel(index: number): string {
  let n = index + 1;
  let label = '';
  while (n > 0) {
    const rem = (n - 1) % 26;
    label = String.fromCharCode(65 + rem) + label;
    n = Math.floor((n - 1) / 26);
  }
  return label;
}

/** Pembulatan seperti `f64::round` di Rust (setengah menjauhi nol), tanpa "-0". */
function roundTo(value: number, decimals: number): number {
  const f = 10 ** decimals;
  const scaled = value * f;
  const rounded = Math.sign(scaled) * Math.round(Math.abs(scaled));
  const result = rounded / f;
  return result === 0 ? 0 : result;
}

export function totalWidth(c: LayoutConfig): number {
  const gaps = c.aisles.reduce((sum, a) => sum + a.width, 0);
  return Math.max(0, c.columns - 1) * c.seatSpacingX + gaps;
}

export function generateSeats(c: LayoutConfig): GeneratedSeat[] {
  const screen = c.screenPosition;
  const width = totalWidth(c);
  const disabled = new Set(c.disabledSeats);
  const categories = new Map<string, SeatCategory>();
  for (const rc of c.rowCategories) for (const r of rc.rows) categories.set(r, rc.category);

  const seats: GeneratedSeat[] = [];
  for (let r = 0; r < c.rows; r++) {
    const row = rowLabel(r);
    const category = categories.get(row) ?? 'REGULAR';
    const zRow = screen.z + c.firstRowDistance + r * c.rowSpacing;
    const y = r * c.rowRise;
    for (let col = 0; col < c.columns; col++) {
      const aisleOffset = c.aisles.filter((a) => a.afterColumn <= col).reduce((s, a) => s + a.width, 0);
      const flatX = col * c.seatSpacingX + aisleOffset - width / 2;
      let x: number;
      let z: number;
      if (c.curvatureRadius !== null) {
        const theta = flatX / c.curvatureRadius;
        x = screen.x + c.curvatureRadius * Math.sin(theta);
        z = zRow - c.curvatureRadius * (1 - Math.cos(theta));
      } else {
        x = screen.x + flatX;
        z = zRow;
      }
      const label = `${row}${col + 1}`;
      seats.push({
        rowLabel: row,
        seatNumber: col + 1,
        label,
        category,
        position: { x: roundTo(x, 3), y: roundTo(y, 3), z: roundTo(z, 3) },
        rotationY: roundTo(Math.atan2(screen.x - x, screen.z - z), 5),
        isActive: !disabled.has(label),
      });
    }
  }
  return seats;
}
