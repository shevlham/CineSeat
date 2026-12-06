import { useState } from 'react';
import { Link, Navigate, useLocation, useParams } from 'react-router';
import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { QRCodeSVG } from 'qrcode.react';
import { ClockIcon, MapPinIcon, ScreenIcon } from '@/components/icons';
import { PosterArt } from '@/components/PosterArt';
import { EmptyState, ErrorState, PageNotFound, Skeleton, buttonStyles } from '@/components/ui';
import { useAuth } from '@/features/auth/useAuth';
import { formatLongDate, formatRupiah, formatTime, localDateKey } from '@/lib/format';
import { ApiError } from '@/services/api';
import { bookingApi } from '@/services/endpoints';
import type { Booking, BookingStatus } from '@/types/api';

export const BOOKING_STATUS: Record<BookingStatus, { label: string; className: string }> = {
  HELD: { label: 'Menunggu pembayaran', className: 'bg-gold-400/15 text-gold-400' },
  CONFIRMED: { label: 'Lunas', className: 'bg-seat-available/15 text-seat-available' },
  CANCELLED: { label: 'Dibatalkan', className: 'bg-white/10 text-mist-400' },
  EXPIRED: { label: 'Kedaluwarsa', className: 'bg-white/10 text-mist-400' },
};

export function StatusPill({ status }: { status: BookingStatus }) {
  const s = BOOKING_STATUS[status];
  return <span className={`rounded-full px-2.5 py-0.5 text-xs font-semibold ${s.className}`}>{s.label}</span>;
}

const TICKET_STATUS = { VALID: 'Berlaku', USED: 'Sudah dipakai', VOID: 'Dibatalkan' } as const;

function ShowtimeMeta({ b }: { b: Booking }) {
  return (
    <div className="space-y-1 text-sm text-mist-300">
      <p className="flex items-center gap-1.5">
        <MapPinIcon size={15} /> {b.showtime.cinema.name}, {b.showtime.cinema.city}
      </p>
      <p className="flex items-center gap-1.5">
        <ScreenIcon size={15} /> {b.showtime.auditorium.name}
      </p>
      <p className="flex items-center gap-1.5">
        <ClockIcon size={15} /> {formatLongDate(localDateKey(b.showtime.startsAt))}, {formatTime(b.showtime.startsAt)}–
        {formatTime(b.showtime.endsAt)} WIB
      </p>
    </div>
  );
}

/** Detail pesanan + tiket digital (QR) untuk booking yang sudah lunas. */
export function BookingDetailPage() {
  const id = Number(useParams().id);
  const { status: authStatus } = useAuth();
  const location = useLocation();
  const booking = useQuery({
    queryKey: ['booking', id],
    queryFn: ({ signal }) => bookingApi.get(id, signal),
    enabled: authStatus === 'authenticated' && Number.isFinite(id),
  });

  if (authStatus === 'guest') return <Navigate to={`/login?next=${encodeURIComponent(location.pathname)}`} replace />;
  if (booking.error instanceof ApiError && booking.error.status === 404) {
    return <PageNotFound message="Pesanan ini tidak ditemukan." />;
  }
  if (booking.isError) {
    return (
      <div className="px-4 pt-28 sm:px-12">
        <ErrorState error={booking.error} onRetry={() => void booking.refetch()} />
      </div>
    );
  }
  if (!booking.data) return <Skeleton className="mx-4 mt-28 h-96 sm:mx-12" />;
  const b = booking.data;

  return (
    <div className="mx-auto max-w-5xl px-4 pt-24 sm:px-6 sm:pt-28">
      <Link to="/account/bookings" className="text-sm text-mist-500 hover:text-mist-300">
        ‹ Semua pesanan
      </Link>
      <div className="mt-3 flex flex-wrap items-center gap-3">
        <h1 className="font-display text-5xl tracking-wide text-white">{b.showtime.movie.title}</h1>
        <StatusPill status={b.status} />
      </div>
      <p className="mt-1 text-sm text-mist-500">
        Kode pesanan <span className="font-mono font-semibold text-mist-300">{b.bookingCode}</span> · Total{' '}
        {formatRupiah(b.totalAmount)}
      </p>
      <div className="mt-4">
        <ShowtimeMeta b={b} />
      </div>

      {b.status === 'HELD' && (
        <Link to={`/checkout/${b.id}`} className={`${buttonStyles.brand} mt-6`}>
          Lanjutkan pembayaran
        </Link>
      )}

      {b.tickets.length > 0 && (
        <section className="mt-10" aria-labelledby="tiket">
          <h2 id="tiket" className="text-xl font-bold text-mist-200">
            Tiket ({b.tickets.length})
          </h2>
          <p className="mt-1 text-sm text-mist-500">Tunjukkan QR ini kepada petugas di pintu studio.</p>
          <div className="mt-5 grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
            {b.tickets.map((t) => (
              <article
                key={t.id}
                className={`overflow-hidden rounded-xl bg-mist-200 text-ink-950 shadow-xl ${t.status !== 'VALID' ? 'opacity-60' : ''}`}
              >
                <div className="flex items-center justify-between bg-brand-500 px-4 py-2 text-white">
                  <span className="font-display text-xl tracking-wider">CINESEAT</span>
                  <span className="text-xs font-semibold">{TICKET_STATUS[t.status]}</span>
                </div>
                <div className="p-4">
                  <p className="line-clamp-1 font-bold">{b.showtime.movie.title}</p>
                  <p className="text-xs text-ink-600">
                    {b.showtime.cinema.name} · {b.showtime.auditorium.name}
                  </p>
                  <div className="mt-3 grid grid-cols-2 gap-2 text-xs">
                    <div>
                      <p className="text-ink-600">Tanggal</p>
                      <p className="font-semibold">{formatLongDate(localDateKey(b.showtime.startsAt)).replace(/^\w+, /, '')}</p>
                    </div>
                    <div>
                      <p className="text-ink-600">Jam</p>
                      <p className="font-semibold">{formatTime(b.showtime.startsAt)} WIB</p>
                    </div>
                    <div>
                      <p className="text-ink-600">Kursi</p>
                      <p className="text-2xl font-black">{t.seatLabel}</p>
                    </div>
                    <div>
                      <p className="text-ink-600">Kode tiket</p>
                      <p className="font-mono font-semibold">{t.ticketCode}</p>
                    </div>
                  </div>
                </div>
                <div className="flex justify-center border-t-2 border-dashed border-ink-600/30 bg-white p-4">
                  <QRCodeSVG value={t.qrPayload} size={156} level="M" aria-label={`QR tiket ${t.ticketCode}`} />
                </div>
              </article>
            ))}
          </div>
        </section>
      )}
    </div>
  );
}

const FILTERS: { value: BookingStatus | ''; label: string }[] = [
  { value: '', label: 'Semua' },
  { value: 'CONFIRMED', label: 'Lunas' },
  { value: 'HELD', label: 'Menunggu bayar' },
  { value: 'CANCELLED', label: 'Dibatalkan' },
  { value: 'EXPIRED', label: 'Kedaluwarsa' },
];

/** Riwayat pesanan pengguna. */
export function MyBookingsPage() {
  const { status: authStatus } = useAuth();
  const [status, setStatus] = useState<BookingStatus | ''>('');
  const [page, setPage] = useState(1);
  const list = useQuery({
    queryKey: ['my-bookings', status, page],
    queryFn: ({ signal }) => bookingApi.mine(page, status || undefined, signal),
    enabled: authStatus === 'authenticated',
    placeholderData: keepPreviousData,
  });

  if (authStatus === 'guest') return <Navigate to="/login?next=/account/bookings" replace />;
  const pages = Math.max(1, Math.ceil((list.data?.meta.total ?? 0) / 10));

  return (
    <div className="mx-auto max-w-4xl px-4 pt-24 sm:px-6 sm:pt-28">
      <h1 className="font-display text-5xl tracking-wide text-white">Tiket Saya</h1>
      <div className="mt-5 flex flex-wrap gap-2" role="tablist" aria-label="Status pesanan">
        {FILTERS.map((f) => (
          <button
            key={f.value}
            type="button"
            role="tab"
            aria-selected={status === f.value}
            onClick={() => {
              setStatus(f.value);
              setPage(1);
            }}
            className={`rounded-full px-4 py-1.5 text-sm font-semibold transition ${
              status === f.value ? 'bg-mist-200 text-ink-950' : 'bg-white/10 text-mist-300 hover:bg-white/20'
            }`}
          >
            {f.label}
          </button>
        ))}
      </div>

      <div className="mt-6 space-y-3">
        {list.isError ? (
          <ErrorState error={list.error} onRetry={() => void list.refetch()} />
        ) : !list.data ? (
          <Skeleton className="h-40" />
        ) : list.data.bookings.length === 0 ? (
          <EmptyState title="Belum ada pesanan">
            <Link to="/movies?status=NOW_SHOWING" className="text-gold-400 hover:underline">
              Cari film yang sedang tayang
            </Link>
          </EmptyState>
        ) : (
          list.data.bookings.map((b) => (
            <Link
              key={b.id}
              to={b.status === 'HELD' ? `/checkout/${b.id}` : `/bookings/${b.id}`}
              className="flex gap-4 rounded-lg border border-white/10 bg-ink-850 p-3 transition hover:border-white/30 sm:p-4"
            >
              <div className="w-16 shrink-0 overflow-hidden rounded sm:w-20">
                <div className="aspect-[2/3]">
                  <PosterArt slug={b.showtime.movie.slug} title={b.showtime.movie.title} imageUrl={b.showtime.movie.posterUrl} showTitle={false} />
                </div>
              </div>
              <div className="min-w-0 flex-1">
                <div className="flex flex-wrap items-center gap-2">
                  <p className="font-semibold text-mist-200">{b.showtime.movie.title}</p>
                  <StatusPill status={b.status} />
                </div>
                <p className="mt-1 text-xs text-mist-400">
                  {b.showtime.cinema.name} · {formatLongDate(localDateKey(b.showtime.startsAt))}, {formatTime(b.showtime.startsAt)}
                </p>
                <p className="mt-1 text-xs text-mist-500">
                  Kursi {b.seats.map((s) => s.label).join(', ')} · {formatRupiah(b.totalAmount)} · {b.bookingCode}
                </p>
              </div>
            </Link>
          ))
        )}
      </div>

      {pages > 1 && (
        <nav className="mt-6 flex items-center justify-center gap-3 text-sm" aria-label="Halaman">
          <button type="button" disabled={page <= 1} onClick={() => setPage((p) => p - 1)} className="rounded border border-white/20 px-3 py-1.5 disabled:opacity-40">
            Sebelumnya
          </button>
          <span className="text-mist-400">
            {page} / {pages}
          </span>
          <button type="button" disabled={page >= pages} onClick={() => setPage((p) => p + 1)} className="rounded border border-white/20 px-3 py-1.5 disabled:opacity-40">
            Berikutnya
          </button>
        </nav>
      )}
    </div>
  );
}
