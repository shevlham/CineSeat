import { memo, useMemo, type KeyboardEvent } from 'react';
import type { LayoutConfig, SeatStatus, ShowtimeSeat } from '@/types/auditorium';
import { buildSeatPlan } from './seatPlan';

const FILL: Record<SeatStatus | 'SELECTED', string> = {
  AVAILABLE: 'var(--color-seat-available)',
  SELECTED: 'var(--color-seat-selected)',
  RESERVED: 'var(--color-seat-reserved)',
  OCCUPIED: 'var(--color-seat-occupied)',
  UNAVAILABLE: 'var(--color-seat-unavailable)',
};

const STATUS_LABEL: Record<SeatStatus | 'SELECTED', string> = {
  AVAILABLE: 'tersedia',
  SELECTED: 'dipilih',
  RESERVED: 'sedang dipesan orang lain',
  OCCUPIED: 'terisi',
  UNAVAILABLE: 'tidak dapat dipakai',
};

export function SeatLegend() {
  const items: [SeatStatus | 'SELECTED', string][] = [
    ['AVAILABLE', 'Tersedia'],
    ['SELECTED', 'Pilihanmu'],
    ['RESERVED', 'Sedang dipesan'],
    ['OCCUPIED', 'Terisi'],
    ['UNAVAILABLE', 'Tidak tersedia'],
  ];
  return (
    <ul className="flex flex-wrap gap-x-4 gap-y-2 text-xs text-mist-400">
      {items.map(([key, label]) => (
        <li key={key} className="flex items-center gap-1.5">
          <span className="h-3 w-3 rounded-sm" style={{ background: FILL[key] }} aria-hidden />
          {label}
        </li>
      ))}
    </ul>
  );
}

interface SeatMap2DProps {
  layout: LayoutConfig;
  seats: readonly ShowtimeSeat[];
  selected: readonly number[];
  onToggle: (seat: ShowtimeSeat) => void;
  /** Mode editor layout admin: semua kursi bisa diklik (untuk menonaktifkan/mengaktifkan). */
  editable?: boolean;
}

/** Denah kursi tampak atas yang digambar dari koordinat kursi di database. */
export const SeatMap2D = memo(function SeatMap2D({ layout, seats, selected, onToggle, editable = false }: SeatMap2DProps) {
  const plan = useMemo(() => buildSeatPlan(layout, seats), [layout, seats]);
  const selectedSet = useMemo(() => new Set(selected), [selected]);
  const { seatWidth: w, seatDepth: d, screen } = plan;

  const onKey = (e: KeyboardEvent, seat: ShowtimeSeat) => {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      onToggle(seat);
    }
  };

  return (
    <div className="overflow-x-auto">
      <svg
        viewBox={`0 0 ${plan.width} ${plan.height}`}
        className="mx-auto block h-auto w-full min-w-[420px] max-w-4xl select-none"
        role="group"
        aria-label="Denah kursi, layar di bagian atas"
      >
        <defs>
          <linearGradient id="screen-glow" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stopColor="#fff" stopOpacity="0.35" />
            <stop offset="1" stopColor="#fff" stopOpacity="0" />
          </linearGradient>
        </defs>
        <path
          d={`M${screen.x1} ${screen.y + screen.curve} Q${(screen.x1 + screen.x2) / 2} ${screen.y - screen.curve} ${screen.x2} ${screen.y + screen.curve} L${screen.x2} ${screen.y + 2.2} L${screen.x1} ${screen.y + 2.2} Z`}
          fill="url(#screen-glow)"
        />
        <path
          d={`M${screen.x1} ${screen.y + screen.curve} Q${(screen.x1 + screen.x2) / 2} ${screen.y - screen.curve} ${screen.x2} ${screen.y + screen.curve}`}
          stroke="#e5e5e5"
          strokeWidth={0.18}
          fill="none"
          strokeLinecap="round"
        />
        <text x={(screen.x1 + screen.x2) / 2} y={screen.y + 1.1} textAnchor="middle" fontSize={0.55} fill="#b3b3b3" letterSpacing={0.25}>
          LAYAR
        </text>

        {plan.rowLabels.map((r) => (
          <text key={r.label} x={r.x} y={r.y} textAnchor="middle" dominantBaseline="central" fontSize={0.5} fill="#808080">
            {r.label}
          </text>
        ))}

        {plan.seats.map(({ seat, cx, cy, rotate }) => {
          const isSelected = selectedSet.has(seat.id);
          const state = isSelected ? 'SELECTED' : seat.status;
          const clickable = editable || seat.status === 'AVAILABLE';
          return (
            <g
              key={seat.id}
              transform={`translate(${cx} ${cy}) rotate(${rotate})`}
              role={clickable ? 'button' : 'img'}
              tabIndex={clickable ? 0 : -1}
              aria-pressed={clickable ? isSelected : undefined}
              aria-label={`Kursi ${seat.label}, ${seat.category.toLowerCase()}, ${STATUS_LABEL[state]}`}
              onClick={clickable ? () => onToggle(seat) : undefined}
              onKeyDown={clickable ? (e) => onKey(e, seat) : undefined}
              className={clickable ? 'cursor-pointer outline-none [&:focus-visible>rect]:stroke-white [&:hover>rect]:opacity-80' : 'cursor-not-allowed'}
            >
              <title>{`${seat.label} · ${seat.category}`}</title>
              <rect
                x={-w / 2}
                y={-d / 2}
                width={w}
                height={d}
                rx={d * 0.28}
                fill={FILL[state]}
                opacity={seat.status === 'UNAVAILABLE' ? 0.45 : 1}
                stroke={seat.category === 'REGULAR' ? 'none' : seat.category === 'VIP' ? '#f5c451' : '#c084fc'}
                strokeWidth={0.07}
              />
              {/* Sandaran kursi di sisi belakang (menjauhi layar). */}
              <rect x={-w / 2} y={d / 2 - 0.08} width={w} height={0.12} rx={0.05} fill="#000" opacity={0.35} />
              {isSelected && (
                <text textAnchor="middle" dominantBaseline="central" fontSize={Math.min(0.42, w * 0.45)} fill="#fff" fontWeight={700}>
                  {seat.seatNumber}
                </text>
              )}
            </g>
          );
        })}
      </svg>
    </div>
  );
});
