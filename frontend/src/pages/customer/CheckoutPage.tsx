import { useEffect, useRef, useState } from 'react';
import { Link, Navigate, useNavigate, useParams } from 'react-router';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { ClockIcon, MapPinIcon, ScreenIcon } from '@/components/icons';
import { PosterArt } from '@/components/PosterArt';
import { ErrorState, PageNotFound, Skeleton, buttonStyles, errorMessage } from '@/components/ui';
import { useAuth } from '@/features/auth/useAuth';
import { formatLongDate, formatRupiah, formatTime, localDateKey } from '@/lib/format';
import { ApiError } from '@/services/api';
import { bookingApi } from '@/services/endpoints';
import type { PaymentMethod } from '@/types/api';

const METHODS: { value: PaymentMethod; label: string; hint: string }[] = [
  { value: 'SIM_EWALLET', label: 'E-Wallet (simulasi)', hint: 'Seolah membayar lewat dompet digital.' },
  { value: 'SIM_VA', label: 'Virtual Account (simulasi)', hint: 'Seolah transfer ke nomor VA.' },
  { value: 'SIM_CARD', label: 'Kartu Debit/Kredit (simulasi)', hint: 'Tidak ada data kartu yang diminta.' },
];

const CATEGORY_LABEL: Record<string, string> = { REGULAR: 'Reguler', PREMIUM: 'Premium', VIP: 'VIP' };

function useCountdown(deadline: string | undefined): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const t = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(t);
  }, []);
  return deadline ? Math.max(0, Math.floor((new Date(deadline).getTime() - now) / 1000)) : 0;
}

function newKey(): string {
  return typeof crypto !== 'undefined' && 'randomUUID' in crypto
    ? crypto.randomUUID()
    : `${Date.now()}-${Math.random().toString(36).slice(2)}`;
}

/** Halaman pembayaran SIMULASI untuk booking yang sedang di-hold. */
export function CheckoutPage() {
  const id = Number(useParams().id);
  const { status: authStatus } = useAuth();
  const navigate = useNavigate();
  const queryClient = useQueryClient();
  const [method, setMethod] = useState<PaymentMethod>('SIM_EWALLET');
  const [decline, setDecline] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // Satu kunci idempotensi per percobaan bayar: klik ganda/retry jaringan tidak menagih dua kali.
  const idempotencyKey = useRef(newKey());

  const booking = useQuery({
    queryKey: ['booking', id],
    queryFn: ({ signal }) => bookingApi.get(id, signal),
    enabled: authStatus === 'authenticated' && Number.isFinite(id),
  });
  const secondsLeft = useCountdown(booking.data?.expiresAt);

  const pay = useMutation({
    mutationFn: () => bookingApi.pay(id, method, decline ? 'DECLINED' : 'SUCCESS', idempotencyKey.current),
    onSuccess: (res) => {
      queryClient.setQueryData(['booking', id], res.booking);
      void queryClient.invalidateQueries({ queryKey: ['my-bookings'] });
      navigate(`/bookings/${id}`, { replace: true });
    },
    onError: (err) => {
      idempotencyKey.current = newKey();
      if (err instanceof ApiError && err.code === 'PAYMENT_FAILED') {
        setError('Pembayaran simulasi ditolak. Kursimu tetap ditahan sampai waktu habis — coba lagi.');
      } else if (err instanceof ApiError && err.code === 'HOLD_EXPIRED') {
        void booking.refetch();
      } else {
        setError(errorMessage(err));
      }
    },
  });

  const cancel = useMutation({
    mutationFn: () => bookingApi.cancel(id),
    onSuccess: (b) => navigate(`/showtimes/${b.showtime.id}`, { replace: true }),
    onError: (err) => setError(errorMessage(err)),
  });

  if (authStatus === 'guest') return <Navigate to={`/login?next=/checkout/${id}`} replace />;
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
  if (b.status === 'CONFIRMED') return <Navigate to={`/bookings/${b.id}`} replace />;
  const expired = b.status === 'EXPIRED' || (b.status === 'HELD' && secondsLeft === 0);
  const closed = b.status === 'CANCELLED' || expired;
  const mm = String(Math.floor(secondsLeft / 60)).padStart(2, '0');
  const ss = String(secondsLeft % 60).padStart(2, '0');

  return (
    <div className="mx-auto max-w-5xl px-4 pt-24 sm:px-6 sm:pt-28">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="text-xs font-bold uppercase tracking-[0.3em] text-brand-400">Pembayaran</p>
          <h1 className="mt-1 font-display text-5xl tracking-wide text-white">Selesaikan Pesanan</h1>
        </div>
        {!closed && (
          <div
            className={`rounded-md px-4 py-2 text-center ${secondsLeft < 60 ? 'bg-brand-500/20 text-brand-400' : 'bg-white/10 text-mist-200'}`}
            role="timer"
            aria-live="off"
            aria-label={`Sisa waktu ${mm} menit ${ss} detik`}
          >
            <p className="text-[10px] font-semibold uppercase tracking-wider">Kursi ditahan</p>
            <p className="font-mono text-2xl font-bold">
              {mm}:{ss}
            </p>
          </div>
        )}
      </div>

      {closed && (
        <div className="mt-6 rounded-md border border-gold-400/30 bg-gold-400/10 p-4 text-sm text-gold-400" role="alert">
          {expired
            ? 'Waktu penahanan kursi sudah habis dan kursi telah dilepas.'
            : 'Pesanan ini sudah dibatalkan.'}{' '}
          <Link to={`/showtimes/${b.showtime.id}`} className="font-semibold underline">
            Pilih kursi lagi
          </Link>
        </div>
      )}

      <div className="mt-8 grid gap-8 lg:grid-cols-[1fr_360px]">
        <section className="space-y-6">
          <div className="flex gap-4 rounded-lg border border-white/10 bg-ink-850 p-4">
            <div className="w-24 shrink-0 overflow-hidden rounded">
              <div className="aspect-[2/3]">
                <PosterArt slug={b.showtime.movie.slug} title={b.showtime.movie.title} imageUrl={b.showtime.movie.posterUrl} />
              </div>
            </div>
            <div className="space-y-1.5 text-sm text-mist-300">
              <p className="text-lg font-bold text-white">{b.showtime.movie.title}</p>
              <p className="flex items-center gap-1.5">
                <MapPinIcon size={15} /> {b.showtime.cinema.name}, {b.showtime.cinema.city}
              </p>
              <p className="flex items-center gap-1.5">
                <ScreenIcon size={15} /> {b.showtime.auditorium.name}
              </p>
              <p className="flex items-center gap-1.5">
                <ClockIcon size={15} /> {formatLongDate(localDateKey(b.showtime.startsAt))}, {formatTime(b.showtime.startsAt)} WIB
              </p>
              <p className="pt-1 text-xs text-mist-500">Kode pesanan {b.bookingCode}</p>
            </div>
          </div>

          <fieldset disabled={closed || pay.isPending} className="rounded-lg border border-white/10 bg-ink-850 p-5">
            <legend className="px-1 text-lg font-bold text-mist-200">Metode pembayaran</legend>
            <div className="mt-2 space-y-2">
              {METHODS.map((m) => (
                <label
                  key={m.value}
                  className={`flex cursor-pointer items-start gap-3 rounded-md border p-3 transition ${
                    method === m.value ? 'border-mist-200 bg-white/5' : 'border-white/10 hover:border-white/30'
                  }`}
                >
                  <input
                    type="radio"
                    name="method"
                    value={m.value}
                    checked={method === m.value}
                    onChange={() => setMethod(m.value)}
                    className="mt-1 accent-brand-500"
                  />
                  <span>
                    <span className="block font-semibold text-mist-200">{m.label}</span>
                    <span className="text-xs text-mist-500">{m.hint}</span>
                  </span>
                </label>
              ))}
            </div>
            <label className="mt-4 flex items-center gap-2 text-sm text-mist-400">
              <input type="checkbox" checked={decline} onChange={(e) => setDecline(e.target.checked)} className="accent-brand-500" />
              Simulasikan pembayaran ditolak (untuk pengujian)
            </label>
            <p className="mt-3 text-xs text-mist-500">
              Ini pembayaran simulasi untuk proyek akademik: tidak ada uang yang ditarik dan tidak ada data
              kartu yang diminta.
            </p>
          </fieldset>
        </section>

        <aside className="h-fit rounded-lg border border-white/10 bg-ink-850 p-5 lg:sticky lg:top-24">
          <h2 className="text-lg font-bold text-mist-200">Rincian</h2>
          <ul className="mt-4 space-y-1.5 text-sm">
            {b.seats.map((s) => (
              <li key={s.seatId} className="flex justify-between gap-2">
                <span className="text-mist-300">
                  Kursi <span className="font-semibold text-white">{s.label}</span>{' '}
                  <span className="text-mist-500">· {CATEGORY_LABEL[s.category]}</span>
                </span>
                <span className="text-mist-200">{formatRupiah(s.price)}</span>
              </li>
            ))}
          </ul>
          <div className="mt-4 flex items-baseline justify-between border-t border-white/10 pt-4">
            <span className="text-sm text-mist-400">Total</span>
            <span className="text-2xl font-bold text-white">{formatRupiah(b.totalAmount)}</span>
          </div>
          {error && (
            <p className="mt-4 rounded bg-brand-500/15 px-3 py-2 text-xs text-brand-400" role="alert">
              {error}
            </p>
          )}
          <button
            type="button"
            onClick={() => {
              setError(null);
              pay.mutate();
            }}
            disabled={closed || pay.isPending}
            className={`${buttonStyles.brand} mt-5 w-full !py-3`}
          >
            {pay.isPending ? 'Memproses…' : `Bayar ${formatRupiah(b.totalAmount)}`}
          </button>
          {!closed && (
            <button
              type="button"
              onClick={() => cancel.mutate()}
              disabled={cancel.isPending || pay.isPending}
              className={`${buttonStyles.ghost} mt-2 w-full text-sm`}
            >
              Batalkan dan lepaskan kursi
            </button>
          )}
        </aside>
      </div>
    </div>
  );
}
