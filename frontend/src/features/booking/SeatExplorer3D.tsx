import { Component, lazy, Suspense, type ReactNode } from 'react';
import { formatRupiah } from '@/lib/format';
import type { LayoutConfig, ShowtimeSeat } from '@/types/auditorium';

const AuditoriumScene = lazy(() => import('@/three/scenes/AuditoriumScene'));

/** Full View = orbit bebas seluruh auditorium; Seat View = kamera di mata penonton kursi terpilih. */
export type CameraView = 'full' | 'seat';

export function supportsWebGL(): boolean {
  try {
    const canvas = document.createElement('canvas');
    return Boolean(canvas.getContext('webgl2') ?? canvas.getContext('webgl'));
  } catch {
    return false;
  }
}

class SceneErrorBoundary extends Component<{ fallback: ReactNode; children: ReactNode }, { failed: boolean }> {
  state = { failed: false };
  static getDerivedStateFromError() {
    return { failed: true };
  }
  render() {
    return this.state.failed ? this.props.fallback : this.props.children;
  }
}

const CATEGORY_LABEL: Record<string, string> = { REGULAR: 'Reguler', PREMIUM: 'Premium', VIP: 'VIP' };

const fallback = (
  <div className="flex h-full items-center justify-center bg-ink-900 p-6 text-center text-sm text-mist-400">
    Tampilan 3D tidak dapat dimuat di perangkat ini. Gunakan Denah 2D.
  </div>
);

interface SeatExplorer3DProps {
  layout: LayoutConfig;
  seats: readonly ShowtimeSeat[];
  selectedIds: readonly number[];
  bookable: boolean;
  cameraView: CameraView;
  onCameraViewChange: (v: CameraView) => void;
  /** Saat aktif, klik kursi hijau = pilih/batal pilih. Saat nonaktif, klik hanya memfokuskan kursi. */
  selectMode: boolean;
  onSelectModeChange: (on: boolean) => void;
  focusedId: number | null;
  onFocus: (seat: ShowtimeSeat) => void;
  onToggle: (seat: ShowtimeSeat) => void;
}

/** Panel auditorium 3D. State-nya dikendalikan halaman agar sinkron dengan denah 2D. */
export function SeatExplorer3D({
  layout,
  seats,
  selectedIds,
  bookable,
  cameraView,
  onCameraViewChange,
  selectMode,
  onSelectModeChange,
  focusedId,
  onFocus,
  onToggle,
}: SeatExplorer3DProps) {
  const focused = seats.find((s) => s.id === focusedId) ?? null;
  const seatView = cameraView === 'seat' && focused !== null;
  const sceneMode = seatView ? 'pov' : selectMode ? 'select' : 'overview';
  const canSelect = bookable && selectMode;

  const onPick = (seat: ShowtimeSeat) => {
    onFocus(seat);
    if (canSelect && seat.status === 'AVAILABLE') onToggle(seat);
  };

  return (
    <div>
      {/* Saklar mode pilih kursi: warna berubah jelas saat aktif. */}
      <div className="mb-3 flex flex-wrap items-center gap-3">
        <button
          type="button"
          role="switch"
          aria-checked={selectMode}
          disabled={!bookable}
          onClick={() => onSelectModeChange(!selectMode)}
          className={`group inline-flex items-center gap-3 rounded-full border px-2 py-1.5 pr-4 text-sm font-semibold transition disabled:cursor-not-allowed disabled:opacity-40 ${
            selectMode
              ? 'border-seat-selected bg-seat-selected text-white shadow-[0_0_0_3px_rgba(59,130,246,0.25)]'
              : 'border-white/25 bg-transparent text-mist-300 hover:border-white/50'
          }`}
        >
          <span
            className={`relative h-5 w-9 rounded-full transition ${selectMode ? 'bg-white/35' : 'bg-white/15'}`}
            aria-hidden
          >
            <span
              className={`absolute top-0.5 h-4 w-4 rounded-full bg-white shadow transition-all ${selectMode ? 'left-[18px]' : 'left-0.5'}`}
            />
          </span>
          Mode Pilih Kursi {selectMode ? 'AKTIF' : 'NONAKTIF'}
        </button>
        <p className="text-xs text-mist-500">
          {selectMode
            ? 'Klik kursi hijau untuk menambah/membatalkan kursi.'
            : 'Klik kursi untuk melihat infonya tanpa memilih; aktifkan saklar untuk menambah kursi.'}
        </p>
      </div>

      <div
        className={`relative aspect-[4/3] overflow-hidden rounded-md bg-black ring-1 transition sm:aspect-[16/10] ${
          canSelect && !seatView ? 'ring-2 ring-seat-selected/70' : 'ring-white/10'
        }`}
      >
        <SceneErrorBoundary fallback={fallback}>
          <Suspense
            fallback={
              <div className="flex h-full items-center justify-center text-sm text-mist-400" role="status">
                Membangun auditorium 3D…
              </div>
            }
          >
            <AuditoriumScene
              layout={layout}
              seats={seats}
              selectedIds={selectedIds}
              mode={sceneMode}
              focusedId={focusedId}
              onPick={onPick}
            />
          </Suspense>
        </SceneErrorBoundary>

        {focused && (
          <div className="pointer-events-none absolute left-3 top-3 rounded-md bg-black/80 px-3 py-2 text-xs text-mist-300 ring-1 ring-white/10 backdrop-blur">
            <p className="text-sm font-bold text-white">
              Kursi {focused.label} <span className="font-normal text-mist-400">· {CATEGORY_LABEL[focused.category]}</span>
            </p>
            <p className="mt-0.5 text-xl font-bold leading-tight text-gold-400">{formatRupiah(focused.price)}</p>
          </div>
        )}

        {/* Kontrol kamera: Full View | Seat View, di pojok kanan bawah viewer. */}
        <div
          className="absolute bottom-3 right-3 flex overflow-hidden rounded-full bg-black/80 p-1 text-xs font-bold ring-1 ring-white/15 backdrop-blur"
          role="radiogroup"
          aria-label="Sudut kamera"
        >
          {(
            [
              ['full', 'Full View'],
              ['seat', 'Seat View'],
            ] as const
          ).map(([value, label]) => {
            const disabled = value === 'seat' && !focused;
            const active = value === 'seat' ? seatView : !seatView;
            return (
              <button
                key={value}
                type="button"
                role="radio"
                aria-checked={active}
                disabled={disabled}
                title={disabled ? 'Klik sebuah kursi terlebih dahulu' : undefined}
                onClick={() => onCameraViewChange(value)}
                className={`rounded-full px-4 py-1.5 transition disabled:cursor-not-allowed disabled:opacity-40 ${
                  active ? 'bg-mist-200 text-ink-950' : 'text-mist-300 hover:text-white'
                }`}
              >
                {label}
                {value === 'seat' && focused ? ` · ${focused.label}` : ''}
              </button>
            );
          })}
        </div>
      </div>
      <p className="mt-2 text-xs text-mist-500">
        {seatView
          ? 'Seat View: seret untuk melihat sekeliling dari posisi duduk.'
          : 'Full View: seret untuk memutar, scroll untuk zoom, klik kanan untuk menggeser.'}
      </p>
    </div>
  );
}

/**
 * Pratinjau kecil sudut pandang 3D dari kursi, ditampilkan di pojok denah 2D.
 * Klik untuk membuka Auditorium 3D dalam Seat View.
 */
export function SeatViewThumbnail({
  layout,
  seats,
  seat,
  onOpen,
}: {
  layout: LayoutConfig;
  seats: readonly ShowtimeSeat[];
  seat: ShowtimeSeat;
  onOpen: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onOpen}
      aria-label={`Buka Seat View 3D dari kursi ${seat.label}`}
      className="group w-48 shrink-0 overflow-hidden rounded-lg bg-black text-left shadow-2xl ring-1 ring-white/20 transition hover:ring-2 hover:ring-white sm:w-60"
    >
      <div className="pointer-events-none aspect-video">
        <SceneErrorBoundary fallback={<div className="h-full bg-ink-900" />}>
          <Suspense fallback={<div className="h-full animate-pulse bg-ink-800" />}>
            <AuditoriumScene
              layout={layout}
              seats={seats}
              selectedIds={[seat.id]}
              mode="pov"
              focusedId={seat.id}
              onPick={() => {}}
              compact
            />
          </Suspense>
        </SceneErrorBoundary>
      </div>
      <div className="flex items-center justify-between gap-2 bg-black/90 px-2.5 py-1.5 text-[11px]">
        <span className="font-bold text-white">Seat View · {seat.label}</span>
        <span className="text-mist-400 group-hover:text-white">Buka 3D ›</span>
      </div>
    </button>
  );
}
