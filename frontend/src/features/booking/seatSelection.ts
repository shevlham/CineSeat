/**
 * Store pilihan kursi (belum di-hold) yang dipakai bersama oleh peta kursi 2D dan,
 * nanti di Fase 7, scene 3D — keduanya membaca store yang sama sehingga selalu sinkron.
 */

import { useSyncExternalStore } from 'react';

export const MAX_SEATS_PER_BOOKING = 10;

interface SelectionState {
  showtimeId: number | null;
  seatIds: readonly number[];
}

let state: SelectionState = { showtimeId: null, seatIds: [] };
const listeners = new Set<() => void>();

function emit(next: SelectionState) {
  state = next;
  listeners.forEach((l) => l());
}

function forShowtime(showtimeId: number): readonly number[] {
  return state.showtimeId === showtimeId ? state.seatIds : [];
}

export type ToggleResult = 'added' | 'removed' | 'limit';

export const seatSelection = {
  get: () => state,
  subscribe(listener: () => void) {
    listeners.add(listener);
    return () => {
      listeners.delete(listener);
    };
  },
  toggle(showtimeId: number, seatId: number): ToggleResult {
    const current = forShowtime(showtimeId);
    if (current.includes(seatId)) {
      emit({ showtimeId, seatIds: current.filter((id) => id !== seatId) });
      return 'removed';
    }
    if (current.length >= MAX_SEATS_PER_BOOKING) return 'limit';
    emit({ showtimeId, seatIds: [...current, seatId] });
    return 'added';
  },
  clear() {
    emit({ showtimeId: null, seatIds: [] });
  },
  /** Membuang pilihan yang tidak lagi tersedia; mengembalikan id yang dibuang. */
  retain(showtimeId: number, selectable: ReadonlySet<number>): number[] {
    const current = forShowtime(showtimeId);
    const dropped = current.filter((id) => !selectable.has(id));
    if (dropped.length > 0) {
      emit({ showtimeId, seatIds: current.filter((id) => selectable.has(id)) });
    }
    return dropped;
  },
};

const EMPTY: readonly number[] = [];

/** Id kursi yang dipilih untuk `showtimeId` (stabil antar-render). */
export function useSelectedSeats(showtimeId: number): readonly number[] {
  return useSyncExternalStore(
    seatSelection.subscribe,
    () => (state.showtimeId === showtimeId ? state.seatIds : EMPTY),
    () => EMPTY,
  );
}
