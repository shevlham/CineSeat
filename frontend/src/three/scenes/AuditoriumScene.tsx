import { useMemo, useState } from 'react';
import { Canvas } from '@react-three/fiber';
import { Html } from '@react-three/drei';
import { formatRupiah } from '@/lib/format';
import type { LayoutConfig, ShowtimeSeat } from '@/types/auditorium';
import { CameraRig } from '../cameras/CameraRig';
import { Room } from '../components/Room';
import { Seats } from '../components/Seats';
import { buildRoom, seatPov } from '../generators/roomGeometry';

export type ViewMode = 'overview' | 'select' | 'pov';

export interface AuditoriumSceneProps {
  layout: LayoutConfig;
  seats: readonly ShowtimeSeat[];
  selectedIds: readonly number[];
  mode: ViewMode;
  /** Kursi yang dipakai untuk POV dan panel info. */
  focusedId: number | null;
  onPick: (seat: ShowtimeSeat) => void;
  /** Pratinjau kecil (thumbnail): resolusi rendah, tanpa tooltip, kamera langsung di posisi akhir. */
  compact?: boolean;
}

const STATUS_TEXT: Record<string, string> = {
  AVAILABLE: 'Tersedia',
  RESERVED: 'Sedang dipesan',
  OCCUPIED: 'Terisi',
  UNAVAILABLE: 'Tidak tersedia',
};

/**
 * Auditorium 3D yang dibangkitkan dari konfigurasi layout dan koordinat kursi dari backend.
 * Mode: ikhtisar (orbit), pilih kursi (klik = pilih), POV (kamera di mata penonton).
 */
export default function AuditoriumScene({
  layout,
  seats,
  selectedIds,
  mode,
  focusedId,
  onPick,
  compact = false,
}: AuditoriumSceneProps) {
  const [hovered, setHovered] = useState<ShowtimeSeat | null>(null);
  const room = useMemo(() => buildRoom(layout, seats), [layout, seats]);
  const selected = useMemo(() => new Set(selectedIds), [selectedIds]);
  const focused = useMemo(() => seats.find((s) => s.id === focusedId) ?? null, [seats, focusedId]);
  const pov = useMemo(() => (mode === 'pov' && focused ? seatPov(focused, layout) : null), [mode, focused, layout]);
  const overview = room.overview;
  const showTooltip = !compact && hovered && mode !== 'pov';
  const start = compact && pov ? pov.position : overview.position;

  return (
    <Canvas
      dpr={compact ? 1 : [1, 1.75]}
      camera={{ fov: 50, near: 0.03, far: 250, position: [start.x, start.y, start.z] }}
      gl={{ antialias: true, powerPreference: 'high-performance' }}
      style={{
        cursor: hovered && mode !== 'pov' && hovered.status === 'AVAILABLE' ? 'pointer' : 'grab',
        pointerEvents: compact ? 'none' : 'auto',
      }}
      onPointerMissed={() => setHovered(null)}
    >
      <color attach="background" args={['#050505']} />
      <fog attach="fog" args={['#050505', 30, 90]} />
      <Room room={room} />
      <Seats
        seats={seats}
        selected={selected}
        hoveredId={hovered?.id ?? null}
        focusedId={focusedId}
        spacing={layout.seatSpacingX}
        interactive={mode !== 'pov'}
        onHover={setHovered}
        onPick={onPick}
      />
      {showTooltip && (
        <Html
          position={[hovered.position.x, hovered.position.y + 1.25, hovered.position.z]}
          center
          pointerEvents="none"
          zIndexRange={[20, 0]}
        >
          <div className="whitespace-nowrap rounded bg-black/85 px-2.5 py-1.5 text-xs text-white shadow-lg ring-1 ring-white/10">
            <p>
              <span className="font-bold">{hovered.label}</span> · {hovered.category}
              <span className="ml-1 text-mist-400">({STATUS_TEXT[hovered.status]})</span>
            </p>
            <p className="text-base font-bold leading-tight text-gold-400">{formatRupiah(hovered.price)}</p>
          </div>
        </Html>
      )}
      <CameraRig overview={overview} pov={pov} />
    </Canvas>
  );
}
