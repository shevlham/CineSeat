import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';
import type { LayoutConfig } from '@/types/auditorium';
import { buildRoom, EYE_HEIGHT, seatPov } from './roomGeometry';
import { generateSeats, rowLabel } from './seatGenerator';

const FIXTURES = resolve(__dirname, '../../../../docs/fixtures');

function fixture(name: string): { config: LayoutConfig; expected: unknown[] } {
  const raw = JSON.parse(readFileSync(resolve(FIXTURES, `${name}.json`), 'utf8')) as Partial<LayoutConfig>;
  // Default sama dengan backend (serde default).
  const config: LayoutConfig = {
    rowRise: 0,
    aisles: [],
    curvatureRadius: null,
    rowCategories: [],
    disabledSeats: [],
    categoryPricing: { REGULAR: 1, PREMIUM: 1.25, VIP: 1.6 },
    ...raw,
  } as LayoutConfig;
  const expected = JSON.parse(readFileSync(resolve(FIXTURES, `${name}.expected.json`), 'utf8')) as unknown[];
  return { config, expected };
}

describe('seat generator parity with the Rust backend', () => {
  for (const name of ['layout-standard', 'layout-stadium', 'layout-premiere-curved']) {
    it(`matches ${name}.expected.json exactly`, () => {
      const { config, expected } = fixture(name);
      expect(generateSeats(config)).toEqual(expected);
    });
  }

  it('labels rows past Z', () => {
    expect([0, 25, 26, 51, 52].map(rowLabel)).toEqual(['A', 'Z', 'AA', 'AZ', 'BA']);
  });
});

describe('room geometry', () => {
  const { config } = fixture('layout-stadium');
  const seats = generateSeats(config);
  const room = buildRoom(config, seats);

  it('encloses every seat and the screen', () => {
    for (const s of seats) {
      expect(s.position.x).toBeGreaterThan(room.bounds.minX);
      expect(s.position.x).toBeLessThan(room.bounds.maxX);
      expect(s.position.z).toBeLessThan(room.bounds.backZ);
    }
    expect(room.bounds.frontZ).toBeLessThan(config.screenPosition.z);
    expect(room.bounds.height).toBeGreaterThan(config.screenPosition.y + config.screenHeight / 2);
  });

  it('builds one riser per raised row, each taller than the last', () => {
    expect(room.risers).toHaveLength(config.rows - 1);
    const heights = room.risers.map((r) => r.size.y);
    expect([...heights].sort((a, b) => a - b)).toEqual(heights);
    // Kursi baris terakhir berdiri tepat di atas undakan tertinggi.
    expect(heights.at(-1)).toBeCloseTo(seats.at(-1)!.position.y);
  });

  it('places the POV camera at seated eye level looking at the screen', () => {
    const seat = seats.find((s) => s.label === 'J8')!;
    const pov = seatPov(seat, config);
    expect(pov.position).toEqual({ x: seat.position.x, y: seat.position.y + EYE_HEIGHT, z: seat.position.z });
    expect(pov.target).toEqual(config.screenPosition);
  });
});
