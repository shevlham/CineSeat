/**
 * Proyeksi denah kursi 2D (tampak atas) dari koordinat 3D yang sama dengan yang nanti
 * dipakai scene 3D: x → horizontal, z → vertikal (layar di atas). Dengan begitu baris
 * melengkung, aisle, dan undakan tergambar persis sesuai layout di database.
 */

import type { LayoutConfig, ShowtimeSeat } from '@/types/auditorium';

export interface PlannedSeat {
  seat: ShowtimeSeat;
  /** Pusat kursi di koordinat SVG. */
  cx: number;
  cy: number;
  /** Rotasi (derajat, searah jarum jam) agar kursi menghadap layar. */
  rotate: number;
}

export interface SeatPlan {
  width: number;
  height: number;
  seatWidth: number;
  seatDepth: number;
  seats: PlannedSeat[];
  screen: { x1: number; x2: number; y: number; curve: number };
  rowLabels: { label: string; x: number; y: number }[];
}

const PAD = 1.2;

export function buildSeatPlan(layout: LayoutConfig, seats: readonly ShowtimeSeat[]): SeatPlan {
  const seatWidth = layout.seatSpacingX * 0.82;
  const seatDepth = Math.min(layout.rowSpacing * 0.5, seatWidth);
  const screen = layout.screenPosition;
  const halfScreen = layout.screenWidth / 2;

  const xs = seats.map((s) => s.position.x);
  const zs = seats.map((s) => s.position.z);
  const minX = Math.min(screen.x - halfScreen, ...xs) - PAD - 1;
  const maxX = Math.max(screen.x + halfScreen, ...xs) + PAD;
  const minZ = screen.z - PAD;
  const maxZ = Math.max(...zs, screen.z) + PAD;

  // Di denah 2D, kursi baris lurus digambar lurus agar mudah dibaca; rotasi menghadap
  // layar hanya ditampilkan untuk baris melengkung (di 3D semua kursi tetap menghadap layar).
  const curved = layout.curvatureRadius !== null;
  const planned = seats.map((seat) => ({
    seat,
    cx: seat.position.x - minX,
    cy: seat.position.z - minZ,
    // Model kursi menghadap +z lokal; θ = π berarti menghadap layar lurus ke atas.
    rotate: curved ? normalizeDeg(((Math.PI - seat.rotationY) * 180) / Math.PI) : 0,
  }));

  const firstInRow = new Map<string, PlannedSeat>();
  for (const p of planned) {
    const existing = firstInRow.get(p.seat.rowLabel);
    if (!existing || p.seat.seatNumber < existing.seat.seatNumber) firstInRow.set(p.seat.rowLabel, p);
  }
  const rowLabels = [...firstInRow.entries()].map(([label, p]) => ({
    label,
    x: p.cx - seatWidth - 0.35,
    y: p.cy,
  }));

  return {
    width: maxX - minX,
    height: maxZ - minZ,
    seatWidth,
    seatDepth,
    seats: planned,
    screen: {
      x1: screen.x - halfScreen - minX,
      x2: screen.x + halfScreen - minX,
      y: screen.z - minZ,
      curve: layout.screenWidth > 12 ? 0.6 : 0.35,
    },
    rowLabels,
  };
}

function normalizeDeg(deg: number): number {
  const d = ((deg % 360) + 360) % 360;
  const signed = d > 180 ? d - 360 : d;
  return Math.abs(signed) < 1e-6 ? 0 : signed;
}
