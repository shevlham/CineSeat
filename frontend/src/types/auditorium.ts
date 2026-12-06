/** Kontrak layout auditorium + kursi (docs/architecture.md §7, api-specification.md §7, §9). */

export type SeatCategory = 'REGULAR' | 'PREMIUM' | 'VIP';
export type SeatStatus = 'AVAILABLE' | 'RESERVED' | 'OCCUPIED' | 'UNAVAILABLE';

export interface Vec3 {
  x: number;
  y: number;
  z: number;
}

export interface Aisle {
  /** Kolom (berbasis 1) yang setelahnya disisipkan celah aisle. */
  afterColumn: number;
  width: number;
}

export interface LayoutConfig {
  rows: number;
  columns: number;
  seatSpacingX: number;
  rowSpacing: number;
  rowRise: number;
  firstRowDistance: number;
  aisles: Aisle[];
  curvatureRadius: number | null;
  screenPosition: Vec3;
  screenWidth: number;
  screenHeight: number;
  rowCategories: { rows: string[]; category: SeatCategory }[];
  disabledSeats: string[];
  categoryPricing: Record<SeatCategory, number>;
}

export interface Seat {
  id: number;
  rowLabel: string;
  seatNumber: number;
  label: string;
  category: SeatCategory;
  position: Vec3;
  rotationY: number;
  isActive: boolean;
}

export interface ShowtimeSeat extends Omit<Seat, 'isActive'> {
  price: string;
  status: SeatStatus;
  heldByMe: boolean;
}
