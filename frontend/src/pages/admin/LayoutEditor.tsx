import { lazy, Suspense, useMemo, useState } from 'react';
import { SeatMap2D } from '@/features/booking/SeatMap2D';
import { supportsWebGL } from '@/features/booking/SeatExplorer3D';
import { generateSeats, rowLabel } from '@/three/generators/seatGenerator';
import type { LayoutConfig, SeatCategory, ShowtimeSeat } from '@/types/auditorium';
import { Field, Select, TextInput, adminButton } from './adminUi';

const AuditoriumScene = lazy(() => import('@/three/scenes/AuditoriumScene'));

export const DEFAULT_LAYOUT: LayoutConfig = {
  rows: 8,
  columns: 12,
  seatSpacingX: 1.2,
  rowSpacing: 1.8,
  rowRise: 0.3,
  firstRowDistance: 6,
  aisles: [],
  curvatureRadius: null,
  screenPosition: { x: 0, y: 3.5, z: -11 },
  screenWidth: 12,
  screenHeight: 5,
  rowCategories: [],
  disabledSeats: [],
  categoryPricing: { REGULAR: 1, PREMIUM: 1.25, VIP: 1.6 },
};

const CATEGORIES: SeatCategory[] = ['REGULAR', 'PREMIUM', 'VIP'];

function NumberField({
  label,
  value,
  onChange,
  step = 0.1,
  min,
  max,
  error,
}: {
  label: string;
  value: number;
  onChange: (v: number) => void;
  step?: number;
  min?: number;
  max?: number;
  error?: string;
}) {
  return (
    <Field label={label} error={error}>
      <TextInput
        type="number"
        value={Number.isFinite(value) ? value : ''}
        step={step}
        min={min}
        max={max}
        onChange={(e) => onChange(e.target.value === '' ? Number.NaN : Number(e.target.value))}
      />
    </Field>
  );
}

/**
 * Editor konfigurasi layout dengan pratinjau langsung. Pratinjau memakai port TypeScript dari
 * generator backend (identik, diuji dengan golden fixture); kursi yang disimpan tetap dibangkitkan
 * oleh backend. Klik kursi di pratinjau 2D untuk menonaktifkan/mengaktifkannya.
 */
export function LayoutEditor({
  value,
  onChange,
  errors,
}: {
  value: LayoutConfig;
  onChange: (c: LayoutConfig) => void;
  errors: Record<string, string>;
}) {
  const [preview, setPreview] = useState<'2d' | '3d'>('2d');
  const set = <K extends keyof LayoutConfig>(key: K, v: LayoutConfig[K]) => onChange({ ...value, [key]: v });
  const err = (k: string) => errors[`layout.${k}`] ?? errors[k];

  const plausible =
    value.rows >= 1 &&
    value.rows <= 40 &&
    value.columns >= 1 &&
    value.columns <= 50 &&
    value.seatSpacingX > 0 &&
    value.rowSpacing > 0 &&
    value.aisles.every((a) => a.afterColumn >= 1 && a.afterColumn < value.columns && a.width > 0);

  const seats: ShowtimeSeat[] = useMemo(() => {
    if (!plausible) return [];
    return generateSeats(value).map((s, i) => ({
      id: i + 1,
      rowLabel: s.rowLabel,
      seatNumber: s.seatNumber,
      label: s.label,
      category: s.category,
      position: s.position,
      rotationY: s.rotationY,
      price: '0',
      status: s.isActive ? 'AVAILABLE' : 'UNAVAILABLE',
      heldByMe: false,
    }));
  }, [value, plausible]);

  const rowCategory = (row: string): SeatCategory =>
    value.rowCategories.find((rc) => rc.rows.includes(row))?.category ?? 'REGULAR';

  const setRowCategory = (row: string, category: SeatCategory) => {
    const map = new Map<string, SeatCategory>();
    for (let r = 0; r < value.rows; r++) map.set(rowLabel(r), rowCategory(rowLabel(r)));
    map.set(row, category);
    const groups = CATEGORIES.map((c) => ({ category: c, rows: [...map].filter(([, v]) => v === c).map(([k]) => k) })).filter(
      (g) => g.rows.length > 0 && g.category !== 'REGULAR',
    );
    set('rowCategories', groups);
  };

  const toggleDisabled = (seat: ShowtimeSeat) => {
    const on = value.disabledSeats.includes(seat.label);
    set('disabledSeats', on ? value.disabledSeats.filter((l) => l !== seat.label) : [...value.disabledSeats, seat.label]);
  };

  // Saat baris/kolom berkurang, buang referensi ke kursi/baris yang sudah tidak ada.
  const resize = (rows: number, columns: number) => {
    const validRows = new Set(Array.from({ length: Math.max(0, rows) }, (_, i) => rowLabel(i)));
    onChange({
      ...value,
      rows,
      columns,
      rowCategories: value.rowCategories
        .map((rc) => ({ ...rc, rows: rc.rows.filter((r) => validRows.has(r)) }))
        .filter((rc) => rc.rows.length > 0),
      disabledSeats: value.disabledSeats.filter((l) => {
        const m = /^([A-Z]+)(\d+)$/.exec(l);
        return m !== null && validRows.has(m[1]!) && Number(m[2]) <= columns;
      }),
      aisles: value.aisles.filter((a) => a.afterColumn < columns),
    });
  };

  return (
    <div className="grid gap-6 xl:grid-cols-[360px_1fr]">
      <div className="space-y-5">
        <fieldset className="grid grid-cols-2 gap-3">
          <legend className="col-span-2 mb-1 text-sm font-semibold text-mist-200">Kursi</legend>
          <NumberField label="Baris" value={value.rows} step={1} min={1} max={40} error={err('rows')} onChange={(v) => resize(v, value.columns)} />
          <NumberField label="Kolom" value={value.columns} step={1} min={1} max={50} error={err('columns')} onChange={(v) => resize(value.rows, v)} />
          <NumberField label="Jarak kursi (m)" value={value.seatSpacingX} error={err('seatSpacingX')} onChange={(v) => set('seatSpacingX', v)} />
          <NumberField label="Jarak baris (m)" value={value.rowSpacing} error={err('rowSpacing')} onChange={(v) => set('rowSpacing', v)} />
          <NumberField label="Tinggi undakan (m)" value={value.rowRise} step={0.05} error={err('rowRise')} onChange={(v) => set('rowRise', v)} />
          <NumberField
            label="Baris A ke layar (m)"
            value={value.firstRowDistance}
            error={err('firstRowDistance')}
            onChange={(v) => set('firstRowDistance', v)}
          />
          <label className="col-span-2 flex items-center gap-2 text-sm text-mist-300">
            <input
              type="checkbox"
              checked={value.curvatureRadius !== null}
              onChange={(e) => set('curvatureRadius', e.target.checked ? 18 : null)}
              className="accent-brand-500"
            />
            Baris melengkung
          </label>
          {value.curvatureRadius !== null && (
            <NumberField
              label="Radius lengkung (m)"
              value={value.curvatureRadius}
              step={0.5}
              error={err('curvatureRadius')}
              onChange={(v) => set('curvatureRadius', v)}
            />
          )}
        </fieldset>

        <fieldset className="space-y-2">
          <legend className="mb-1 text-sm font-semibold text-mist-200">Aisle (lorong)</legend>
          {value.aisles.map((a, i) => (
            <div key={i} className="flex items-end gap-2">
              <NumberField
                label="Setelah kolom"
                value={a.afterColumn}
                step={1}
                onChange={(v) => set('aisles', value.aisles.map((x, j) => (j === i ? { ...x, afterColumn: v } : x)))}
              />
              <NumberField
                label="Lebar (m)"
                value={a.width}
                onChange={(v) => set('aisles', value.aisles.map((x, j) => (j === i ? { ...x, width: v } : x)))}
              />
              <button type="button" className={adminButton.link} onClick={() => set('aisles', value.aisles.filter((_, j) => j !== i))}>
                Hapus
              </button>
            </div>
          ))}
          {err('aisles') && <p className="text-xs text-brand-400">{err('aisles')}</p>}
          <button
            type="button"
            className={adminButton.secondary}
            onClick={() => set('aisles', [...value.aisles, { afterColumn: Math.max(1, Math.floor(value.columns / 2)), width: 1.3 }])}
          >
            + Aisle
          </button>
        </fieldset>

        <fieldset className="grid grid-cols-2 gap-3">
          <legend className="col-span-2 mb-1 text-sm font-semibold text-mist-200">Layar</legend>
          <NumberField label="Lebar (m)" value={value.screenWidth} error={err('screenWidth')} onChange={(v) => set('screenWidth', v)} />
          <NumberField label="Tinggi (m)" value={value.screenHeight} error={err('screenHeight')} onChange={(v) => set('screenHeight', v)} />
          <NumberField
            label="Tinggi pusat (y)"
            value={value.screenPosition.y}
            error={err('screenPosition')}
            onChange={(v) => set('screenPosition', { ...value.screenPosition, y: v })}
          />
          <NumberField
            label="Posisi (z)"
            value={value.screenPosition.z}
            onChange={(v) => set('screenPosition', { ...value.screenPosition, z: v })}
          />
        </fieldset>

        <fieldset className="grid grid-cols-3 gap-3">
          <legend className="col-span-3 mb-1 text-sm font-semibold text-mist-200">Pengali harga</legend>
          {CATEGORIES.map((c) => (
            <NumberField
              key={c}
              label={c}
              value={value.categoryPricing[c]}
              step={0.05}
              error={c === 'REGULAR' ? err('categoryPricing') : undefined}
              onChange={(v) => set('categoryPricing', { ...value.categoryPricing, [c]: v })}
            />
          ))}
        </fieldset>

        <fieldset>
          <legend className="mb-2 text-sm font-semibold text-mist-200">Kategori per baris</legend>
          <div className="grid max-h-48 grid-cols-3 gap-2 overflow-y-auto pr-1">
            {Array.from({ length: Math.min(40, Math.max(0, value.rows || 0)) }, (_, r) => rowLabel(r)).map((row) => (
              <label key={row} className="flex items-center gap-1.5 text-xs text-mist-400">
                <span className="w-6 font-mono">{row}</span>
                <Select value={rowCategory(row)} onChange={(e) => setRowCategory(row, e.target.value as SeatCategory)} className="!px-1.5 !py-1 text-xs">
                  {CATEGORIES.map((c) => (
                    <option key={c}>{c}</option>
                  ))}
                </Select>
              </label>
            ))}
          </div>
          {err('rowCategories') && <p className="mt-1 text-xs text-brand-400">{err('rowCategories')}</p>}
        </fieldset>
      </div>

      <div className="min-w-0">
        <div className="mb-3 flex items-center justify-between gap-3">
          <p className="text-sm text-mist-400">
            {seats.length} kursi · {seats.filter((s) => s.status === 'AVAILABLE').length} aktif
            {value.disabledSeats.length > 0 && ` · nonaktif: ${value.disabledSeats.join(', ')}`}
          </p>
          <div className="flex rounded border border-white/15 p-0.5">
            {(['2d', '3d'] as const).map((v) => (
              <button
                key={v}
                type="button"
                onClick={() => setPreview(v)}
                disabled={v === '3d' && !supportsWebGL()}
                className={`rounded px-3 py-1 text-xs font-semibold ${preview === v ? 'bg-white/15 text-white' : 'text-mist-400'}`}
              >
                {v === '2d' ? 'Denah 2D' : 'Pratinjau 3D'}
              </button>
            ))}
          </div>
        </div>
        {!plausible ? (
          <p className="rounded border border-dashed border-white/20 p-8 text-center text-sm text-mist-500">
            Lengkapi angka baris, kolom, jarak, dan aisle untuk melihat pratinjau.
          </p>
        ) : preview === '2d' ? (
          <div className="rounded border border-white/10 bg-black/30 p-3">
            <SeatMap2D layout={value} seats={seats} selected={[]} onToggle={toggleDisabled} editable />
            <p className="mt-2 text-xs text-mist-500">Klik kursi untuk menonaktifkan/mengaktifkannya (abu-abu = nonaktif).</p>
          </div>
        ) : (
          <div className="aspect-[16/10] overflow-hidden rounded border border-white/10 bg-black">
            <Suspense fallback={<p className="p-8 text-center text-sm text-mist-400">Membangun pratinjau 3D…</p>}>
              <AuditoriumScene layout={value} seats={seats} selectedIds={[]} mode="overview" focusedId={null} onPick={() => {}} />
            </Suspense>
          </div>
        )}
      </div>
    </div>
  );
}
