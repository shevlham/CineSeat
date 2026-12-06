import { afterEach, describe, expect, it } from 'vitest';
import type { LayoutConfig, ShowtimeSeat } from '@/types/auditorium';
import { buildSeatPlan } from './seatPlan';
import { MAX_SEATS_PER_BOOKING, seatSelection } from './seatSelection';

const layout: LayoutConfig = {
  rows: 2,
  columns: 2,
  seatSpacingX: 1.2,
  rowSpacing: 1.8,
  rowRise: 0.3,
  firstRowDistance: 6,
  aisles: [],
  curvatureRadius: null,
  screenPosition: { x: 0, y: 4, z: -12 },
  screenWidth: 10,
  screenHeight: 4,
  rowCategories: [],
  disabledSeats: [],
  categoryPricing: { REGULAR: 1, PREMIUM: 1.25, VIP: 1.6 },
};

function seat(id: number, row: string, n: number, x: number, z: number, rotationY: number): ShowtimeSeat {
  return {
    id,
    rowLabel: row,
    seatNumber: n,
    label: `${row}${n}`,
    category: 'REGULAR',
    price: '45000.00',
    position: { x, y: 0, z },
    rotationY,
    status: 'AVAILABLE',
    heldByMe: false,
  };
}

describe('seat plan projection', () => {
  const seats = [
    seat(1, 'A', 1, -0.6, -6, Math.PI),
    seat(2, 'A', 2, 0.6, -6, -Math.PI),
    seat(3, 'B', 1, -0.6, -4.2, 3.0),
  ];
  const plan = buildSeatPlan(layout, seats);

  it('puts the screen above every seat', () => {
    for (const p of plan.seats) expect(p.cy).toBeGreaterThan(plan.screen.y);
  });

  it('keeps left/right order and row order', () => {
    const [a1, a2, b1] = plan.seats;
    expect(a1!.cx).toBeLessThan(a2!.cx);
    expect(b1!.cy).toBeGreaterThan(a1!.cy);
  });

  it('draws straight rows unrotated', () => {
    expect(plan.seats.map((p) => p.rotate)).toEqual([0, 0, 0]);
  });

  it('rotates seats on curved rows to face the screen', () => {
    const curved = buildSeatPlan({ ...layout, curvatureRadius: 18 }, seats);
    expect(curved.seats[0]!.rotate).toBe(0);
    expect(curved.seats[1]!.rotate).toBe(0);
    expect(curved.seats[2]!.rotate).toBeCloseTo(((Math.PI - 3.0) * 180) / Math.PI);
  });

  it('labels each row once at its left edge', () => {
    expect(plan.rowLabels.map((r) => r.label).sort()).toEqual(['A', 'B']);
    const rowA = plan.rowLabels.find((r) => r.label === 'A')!;
    expect(rowA.x).toBeLessThan(plan.seats[0]!.cx);
  });
});

describe('seat selection store', () => {
  afterEach(() => seatSelection.clear());

  it('toggles seats per showtime and resets on a different showtime', () => {
    expect(seatSelection.toggle(1, 10)).toBe('added');
    expect(seatSelection.toggle(1, 11)).toBe('added');
    expect(seatSelection.toggle(1, 10)).toBe('removed');
    expect(seatSelection.get().seatIds).toEqual([11]);
    seatSelection.toggle(2, 20);
    expect(seatSelection.get()).toEqual({ showtimeId: 2, seatIds: [20] });
  });

  it('enforces the per-booking limit', () => {
    for (let i = 0; i < MAX_SEATS_PER_BOOKING; i++) seatSelection.toggle(1, i);
    expect(seatSelection.toggle(1, 99)).toBe('limit');
  });

  it('drops seats that became unavailable', () => {
    seatSelection.toggle(1, 1);
    seatSelection.toggle(1, 2);
    expect(seatSelection.retain(1, new Set([2]))).toEqual([1]);
    expect(seatSelection.get().seatIds).toEqual([2]);
  });
});
