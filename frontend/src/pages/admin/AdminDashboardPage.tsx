import { useMemo, useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { ErrorState, Skeleton } from '@/components/ui';
import { formatRupiah, localDateKey } from '@/lib/format';
import { adminApi } from '@/services/adminApi';
import type { DashboardStats } from '@/types/api';
import { PageHeader, Select, Table } from './adminUi';

const RANGES = [
  { days: 7, label: '7 hari' },
  { days: 30, label: '30 hari' },
  { days: 90, label: '90 hari' },
];

function shiftDays(key: string, days: number): string {
  const d = new Date(`${key}T00:00:00Z`);
  d.setUTCDate(d.getUTCDate() + days);
  return d.toISOString().slice(0, 10);
}

function StatTile({ label, value, sub }: { label: string; value: string; sub?: string }) {
  return (
    <div className="rounded-lg border border-white/10 bg-ink-850 p-4">
      <p className="text-xs font-semibold uppercase tracking-wide text-mist-400">{label}</p>
      <p className="mt-2 text-2xl font-bold text-white">{value}</p>
      {sub && <p className="mt-1 text-xs text-mist-500">{sub}</p>}
    </div>
  );
}

const dayFmt = new Intl.DateTimeFormat('id-ID', { day: 'numeric', month: 'short', timeZone: 'UTC' });
const compact = new Intl.NumberFormat('id-ID', { notation: 'compact', maximumFractionDigits: 1 });

/**
 * Grafik batang satu seri (pendapatan per hari). Satu warna, tanpa legenda (judul menamai seri),
 * sumbu & grid samar, tooltip per batang, dan tabel sebagai tampilan alternatif.
 */
function RevenueChart({ data }: { data: DashboardStats['revenueByDay'] }) {
  const [hover, setHover] = useState<number | null>(null);
  const [asTable, setAsTable] = useState(false);
  const values = data.map((d) => Number(d.revenue));
  const max = Math.max(1, ...values);
  // Batas atas "rapi" untuk garis grid.
  const step = 10 ** Math.floor(Math.log10(max));
  const top = Math.ceil(max / step) * step;
  const W = 720;
  const H = 220;
  const pad = { l: 44, r: 8, t: 12, b: 24 };
  const plotW = W - pad.l - pad.r;
  const plotH = H - pad.t - pad.b;
  const slot = plotW / data.length;
  const barW = Math.max(2, Math.min(28, slot - 2)); // celah 2px antar-batang
  const labelEvery = Math.ceil(data.length / 8);
  const hovered = hover !== null ? data[hover] : undefined;

  return (
    <section className="rounded-lg border border-white/10 bg-ink-850 p-4" aria-labelledby="rev-title">
      <div className="mb-3 flex items-center justify-between">
        <h2 id="rev-title" className="text-sm font-semibold text-mist-200">
          Pendapatan harian
        </h2>
        <button type="button" onClick={() => setAsTable((v) => !v)} className="text-xs text-mist-400 underline-offset-4 hover:underline">
          {asTable ? 'Tampilkan grafik' : 'Tampilkan tabel'}
        </button>
      </div>
      {asTable ? (
        <div className="max-h-72 overflow-y-auto">
          <table className="w-full text-sm">
            <thead className="text-xs text-mist-400">
              <tr>
                <th className="py-1 text-left">Tanggal</th>
                <th className="py-1 text-right">Tiket</th>
                <th className="py-1 text-right">Pendapatan</th>
              </tr>
            </thead>
            <tbody>
              {data.map((d) => (
                <tr key={d.date} className="border-t border-white/5 text-mist-300">
                  <td className="py-1">{dayFmt.format(new Date(`${d.date}T00:00:00Z`))}</td>
                  <td className="py-1 text-right">{d.tickets}</td>
                  <td className="py-1 text-right">{formatRupiah(d.revenue)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : (
        <div className="relative">
          <svg viewBox={`0 0 ${W} ${H}`} className="h-auto w-full" role="img" aria-label="Grafik batang pendapatan harian">
            {[0, 0.5, 1].map((f) => {
              const y = pad.t + plotH * (1 - f);
              return (
                <g key={f}>
                  <line x1={pad.l} x2={W - pad.r} y1={y} y2={y} stroke="#ffffff" strokeOpacity={f === 0 ? 0.25 : 0.08} />
                  <text x={pad.l - 6} y={y} textAnchor="end" dominantBaseline="central" fontSize={10} fill="#808080">
                    {compact.format(top * f)}
                  </text>
                </g>
              );
            })}
            {data.map((d, i) => {
              const v = values[i] ?? 0;
              const h = (v / top) * plotH;
              const x = pad.l + i * slot + (slot - barW) / 2;
              const y = pad.t + plotH - h;
              const r = Math.min(4, barW / 2, h);
              return (
                <g key={d.date}>
                  {h > 0 && (
                    <path
                      d={`M${x} ${y + h} V${y + r} Q${x} ${y} ${x + r} ${y} H${x + barW - r} Q${x + barW} ${y} ${x + barW} ${y + r} V${y + h} Z`}
                      fill="#f0475a"
                      opacity={hover === null || hover === i ? 1 : 0.45}
                    />
                  )}
                  {i % labelEvery === 0 && (
                    <text x={x + barW / 2} y={H - 6} textAnchor="middle" fontSize={10} fill="#808080">
                      {dayFmt.format(new Date(`${d.date}T00:00:00Z`))}
                    </text>
                  )}
                  {/* Area hover lebih besar dari batang */}
                  <rect
                    x={pad.l + i * slot}
                    y={pad.t}
                    width={slot}
                    height={plotH}
                    fill="transparent"
                    onMouseEnter={() => setHover(i)}
                    onMouseLeave={() => setHover(null)}
                  />
                </g>
              );
            })}
          </svg>
          {hovered && hover !== null && (
            <div
              className="pointer-events-none absolute top-0 rounded bg-black/90 px-2.5 py-1.5 text-xs text-mist-200 shadow-lg ring-1 ring-white/10"
              style={{ left: `${((pad.l + hover * slot + slot / 2) / W) * 100}%`, transform: 'translateX(-50%)' }}
            >
              <p className="font-semibold">{dayFmt.format(new Date(`${hovered.date}T00:00:00Z`))}</p>
              <p>{formatRupiah(hovered.revenue)}</p>
              <p className="text-mist-400">{hovered.tickets} tiket</p>
            </div>
          )}
        </div>
      )}
    </section>
  );
}

export function AdminDashboardPage() {
  const [days, setDays] = useState(30);
  const [cinemaId, setCinemaId] = useState<number | undefined>();
  const today = localDateKey(new Date());
  const query = useMemo(() => ({ from: shiftDays(today, -(days - 1)), to: today, cinemaId }), [today, days, cinemaId]);
  const cinemas = useQuery({ queryKey: ['admin', 'cinemas'], queryFn: ({ signal }) => adminApi.cinemas(signal) });
  const stats = useQuery({
    queryKey: ['admin', 'dashboard', query],
    queryFn: ({ signal }) => adminApi.dashboard(query, signal),
    refetchInterval: 30_000,
  });

  return (
    <div>
      <PageHeader
        title="Dashboard"
        description="Ringkasan penjualan berdasarkan waktu pembayaran (WIB)."
        action={
          <div className="flex flex-wrap items-center gap-2">
            <div className="flex rounded border border-white/15 p-0.5" role="radiogroup" aria-label="Rentang waktu">
              {RANGES.map((r) => (
                <button
                  key={r.days}
                  type="button"
                  role="radio"
                  aria-checked={days === r.days}
                  onClick={() => setDays(r.days)}
                  className={`rounded px-3 py-1 text-xs font-semibold ${days === r.days ? 'bg-white/15 text-white' : 'text-mist-400'}`}
                >
                  {r.label}
                </button>
              ))}
            </div>
            <Select
              aria-label="Filter bioskop"
              value={cinemaId ?? ''}
              onChange={(e) => setCinemaId(e.target.value ? Number(e.target.value) : undefined)}
              className="!w-48 !py-1.5"
            >
              <option value="">Semua bioskop</option>
              {cinemas.data?.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.name}
                </option>
              ))}
            </Select>
          </div>
        }
      />

      {stats.isError ? (
        <ErrorState error={stats.error} onRetry={() => void stats.refetch()} />
      ) : !stats.data ? (
        <Skeleton className="h-96" />
      ) : (
        <div className="space-y-6">
          <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
            <StatTile label="Pendapatan" value={formatRupiah(stats.data.revenue)} sub={`${stats.data.bookingsConfirmed} pesanan lunas`} />
            <StatTile label="Tiket terjual" value={String(stats.data.ticketsSold)} sub={`${stats.data.bookingsCancelled} pesanan dibatalkan`} />
            <StatTile
              label="Okupansi"
              value={`${(stats.data.occupancyRate * 100).toFixed(1)}%`}
              sub={`${stats.data.showtimesInRange} jadwal dalam rentang`}
            />
            <StatTile label="Hold aktif" value={String(stats.data.activeHolds)} sub="Kursi sedang ditahan saat ini" />
          </div>

          <RevenueChart data={stats.data.revenueByDay} />

          <div className="grid gap-6 xl:grid-cols-[2fr_1fr]">
            <section aria-labelledby="top-movies" className="min-w-0">
              <h2 id="top-movies" className="mb-3 text-sm font-semibold text-mist-200">
                Film terlaris
              </h2>
              <Table head={['Film', 'Tiket', 'Pendapatan']} empty={stats.data.topMovies.length === 0}>
                {stats.data.topMovies.map((m) => (
                  <tr key={m.movieId} className="text-mist-300">
                    <td className="px-3 py-2 font-semibold text-mist-200">{m.title}</td>
                    <td className="px-3 py-2">{m.ticketsSold}</td>
                    <td className="px-3 py-2">{formatRupiah(m.revenue)}</td>
                  </tr>
                ))}
              </Table>
            </section>
            <section aria-labelledby="totals" className="rounded-lg border border-white/10 bg-ink-850 p-4">
              <h2 id="totals" className="mb-3 text-sm font-semibold text-mist-200">
                Katalog
              </h2>
              <dl className="space-y-2 text-sm">
                {(
                  [
                    ['Film', stats.data.totals.movies],
                    ['Bioskop', stats.data.totals.cinemas],
                    ['Studio', stats.data.totals.auditoriums],
                    ['Pelanggan', stats.data.totals.customers],
                    ['Jadwal mendatang', stats.data.totals.upcomingShowtimes],
                  ] as const
                ).map(([k, v]) => (
                  <div key={k} className="flex justify-between">
                    <dt className="text-mist-400">{k}</dt>
                    <dd className="font-semibold text-mist-200">{v}</dd>
                  </div>
                ))}
              </dl>
            </section>
          </div>
        </div>
      )}
    </div>
  );
}
