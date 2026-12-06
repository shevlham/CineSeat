/**
 * Geometri ruangan auditorium (lantai, undakan, panggung, layar, dinding, plafon) yang
 * diturunkan secara deterministik dari konfigurasi layout + posisi kursi dari database.
 * Lihat docs/architecture.md §7.4. Fungsi murni: tidak menyentuh Three.js.
 */

import type { LayoutConfig, Vec3 } from '@/types/auditorium';

/** Tinggi mata penonton duduk di atas lantai undakan (meter). */
export const EYE_HEIGHT = 1.15;

export interface Box {
  /** Pusat kotak. */
  center: Vec3;
  size: { x: number; y: number; z: number };
}

export interface RoomGeometry {
  bounds: { minX: number; maxX: number; frontZ: number; backZ: number; height: number };
  floor: Box;
  risers: Box[];
  stage: Box;
  screen: { center: Vec3; width: number; height: number; curved: boolean };
  /** Pose kamera awal mode ikhtisar. */
  overview: { position: Vec3; target: Vec3 };
}

interface SeatLike {
  rowLabel: string;
  position: Vec3;
}

const SIDE_MARGIN = 2;
const BACK_MARGIN = 3;
const CEILING_CLEARANCE = 2.5;

export function buildRoom(layout: LayoutConfig, seats: readonly SeatLike[]): RoomGeometry {
  const screen = layout.screenPosition;
  const xs = seats.map((s) => s.position.x);
  const zs = seats.map((s) => s.position.z);
  const seatMinX = xs.length ? Math.min(...xs) : screen.x - 1;
  const seatMaxX = xs.length ? Math.max(...xs) : screen.x + 1;
  const seatMaxZ = zs.length ? Math.max(...zs) : screen.z + layout.firstRowDistance;

  const halfWidth = Math.max(
    layout.screenWidth / 2 + 1.5,
    Math.max(Math.abs(seatMinX - screen.x), Math.abs(seatMaxX - screen.x)) + SIDE_MARGIN,
  );
  const minX = screen.x - halfWidth;
  const maxX = screen.x + halfWidth;
  const frontZ = screen.z - 0.6;
  const backZ = seatMaxZ + BACK_MARGIN;
  const lastRowRise = Math.max(0, layout.rows - 1) * layout.rowRise;
  const height = Math.max(screen.y + layout.screenHeight / 2, lastRowRise + EYE_HEIGHT) + CEILING_CLEARANCE;
  const width = maxX - minX;

  // Undakan: tiap baris (kecuali baris lantai) adalah kotak dari depan barisnya sampai dinding
  // belakang; baris yang lebih tinggi digambar menutupi yang lebih rendah sehingga tampak bertingkat.
  const rowFront = new Map<string, number>();
  for (const s of seats) {
    const z = s.position.z - layout.rowSpacing * 0.45;
    rowFront.set(s.rowLabel, Math.min(rowFront.get(s.rowLabel) ?? Infinity, z));
  }
  const risers: Box[] = [];
  [...rowFront.values()]
    .sort((a, b) => a - b)
    .forEach((front, r) => {
      const h = r * layout.rowRise;
      if (h <= 0) return;
      const depth = backZ - front;
      risers.push({
        center: { x: screen.x, y: h / 2, z: front + depth / 2 },
        size: { x: width, y: h, z: depth },
      });
    });

  const stageDepth = Math.max(1, layout.firstRowDistance * 0.4);
  const stage: Box = {
    center: { x: screen.x, y: 0.3, z: screen.z + stageDepth / 2 },
    size: { x: Math.min(width, layout.screenWidth + 2), y: 0.6, z: stageDepth },
  };

  const floorDepth = backZ - frontZ;
  const floor: Box = {
    center: { x: screen.x, y: -0.05, z: frontZ + floorDepth / 2 },
    size: { x: width, y: 0.1, z: floorDepth },
  };

  return {
    bounds: { minX, maxX, frontZ, backZ, height },
    floor,
    risers,
    stage,
    screen: {
      center: { x: screen.x, y: screen.y, z: screen.z },
      width: layout.screenWidth,
      height: layout.screenHeight,
      curved: layout.screenWidth > 12,
    },
    overview: {
      position: { x: screen.x + width * 0.35, y: height * 0.9, z: backZ + 4 },
      target: { x: screen.x, y: 1, z: (screen.z + seatMaxZ) / 2 },
    },
  };
}

/** Pose kamera POV: mata penonton di kursi, menghadap tengah layar. */
export function seatPov(seat: { position: Vec3 }, layout: LayoutConfig): { position: Vec3; target: Vec3 } {
  return {
    position: { x: seat.position.x, y: seat.position.y + EYE_HEIGHT, z: seat.position.z },
    target: { ...layout.screenPosition },
  };
}
