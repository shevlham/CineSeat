import { useCallback, useEffect, useMemo, useState } from 'react';
import { Link, useNavigate, useParams } from 'react-router';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { ClockIcon, MapPinIcon, ScreenIcon } from '@/components/icons';
import { PosterArt } from '@/components/PosterArt';
import { AgeBadge, ErrorState, FormatBadge, PageNotFound, Skeleton, buttonStyles, errorMessage } from '@/components/ui';
import { useAuth } from '@/features/auth/useAuth';
import { SeatExplorer3D, SeatViewThumbnail, supportsWebGL, type CameraView } from '@/features/booking/SeatExplorer3D';
import { SeatLegend, SeatMap2D } from '@/features/booking/SeatMap2D';
import { MAX_SEATS_PER_BOOKING, seatSelection, useSelectedSeats } from '@/features/booking/seatSelection';
import { useSeatMap, useShowtime } from '@/features/queries';
import { formatLongDate, formatRupiah, formatTime, localDateKey } from '@/lib/format';
import { sumMoney } from '@/lib/money';
import { ApiError } from '@/services/api';
import { bookingApi } from '@/services/endpoints';
import type { ShowtimeSeat } from '@/types/auditorium';

const CATEGORY_LABEL: Record<string, string> = { REGULAR: 'Reguler', PREMIUM: 'Premium', VIP: 'VIP' };

export function ShowtimePage() {
  const id = Number(useParams().id);
  const showtime = useShowtime(id);
  const seatMap = useSeatMap(id);
  const selectedIds = useSelectedSeats(id);
  const [notice, setNotice] = useState<string | null>(null);
  // Tampilan 3D dan denah 2D membaca store pilihan yang sama, jadi selalu sinkron.
  // Default denah 2D (cepat & jelas untuk memilih); 3D bisa dibuka dari tab atau thumbnail Seat View.
  const [view, setView] = useState<'3d' | '2d'>('2d');
  const [webgl] = useState(supportsWebGL);
  const [cameraView, setCameraView] = useState<CameraView>('full');
  const [selectMode, setSelectMode] = useState(true);
  const [focusedId, setFocusedId] = useState<number | null>(null);
  const { user } = useAuth();
  const navigate = useNavigate();
  const queryClient = useQueryClient();

  const seatsById = useMemo(() => new Map((seatMap.data?.seats ?? []).map((s) => [s.id, s])), [seatMap.data]);
  const selected = useMemo(
    () => selectedIds.map((sid) => seatsById.get(sid)).filter((s): s is ShowtimeSeat => Boolean(s)),
    [selectedIds, seatsById],
  );

  // Saat peta kursi diperbarui, buang pilihan yang sudah diambil orang lain.
  useEffect(() => {
    if (!seatMap.data) return;
    const selectable = new Set(seatMap.data.seats.filter((s) => s.status === 'AVAILABLE').map((s) => s.id));
    const dropped = seatSelection.retain(id, selectable);
    if (dropped.length > 0) {
      const labels = dropped.map((d) => seatsById.get(d)?.label ?? d).join(', ');
      setNotice(`Kursi ${labels} baru saja dipesan orang lain dan dihapus dari pilihanmu.`);
    }
  }, [seatMap.data, id, seatsById]);

  const onToggle = useCallback(
    (seat: ShowtimeSeat) => {
      const result = seatSelection.toggle(id, seat.id);
      setNotice(result === 'limit' ? `Maksimal ${MAX_SEATS_PER_BOOKING} kursi per pemesanan.` : null);
      // Kursi yang baru dipilih menjadi fokus Seat View (3D dan thumbnail 2D).
      if (result === 'added') setFocusedId(seat.id);
    },
    [id],
  );

  // Thumbnail Seat View di denah 2D: kursi fokus, atau kursi terakhir yang dipilih.
  const previewSeat = useMemo(() => {
    const idForPreview = focusedId ?? selectedIds.at(-1) ?? null;
    return idForPreview === null ? null : (seatsById.get(idForPreview) ?? null);
  }, [focusedId, selectedIds, seatsById]);

  const openSeatView = () => {
    if (previewSeat) setFocusedId(previewSeat.id);
    setCameraView('seat');
    setView('3d');
  };

  // Menahan kursi di server (sumber kebenaran ketersediaan), lalu ke halaman pembayaran.
  const hold = useMutation({
    mutationFn: () => bookingApi.hold(id, selectedIds),
    onSuccess: (booking) => {
      seatSelection.clear();
      queryClient.setQueryData(['booking', booking.id], booking);
      navigate(`/checkout/${booking.id}`);
    },
    onError: (err) => {
      if (err instanceof ApiError && err.code === 'SEAT_UNAVAILABLE') {
        setNotice('Sebagian kursi baru saja diambil orang lain. Denah sudah diperbarui, silakan pilih ulang.');
        void seatMap.refetch();
      } else {
        setNotice(errorMessage(err));
      }
    },
  });

  const onContinue = () => {
    if (!user) {
      navigate(`/login?next=${encodeURIComponent(`/showtimes/${id}`)}`);
      return;
    }
    hold.mutate();
  };

  if (!Number.isFinite(id) || (showtime.error instanceof ApiError && showtime.error.status === 404)) {
    return <PageNotFound message="Jadwal tayang ini tidak ditemukan." />;
  }
  if (showtime.isError) {
    return (
      <div className="px-4 pt-28 sm:px-12">
        <ErrorState error={showtime.error} onRetry={() => void showtime.refetch()} />
      </div>
    );
  }
  if (showtime.isPending) return <Skeleton className="mx-4 mt-28 h-[60vh] sm:mx-12" />;

  const s = showtime.data;
  // Hanya tampilkan kategori yang benar-benar ada di studio ini.
  const categories = (['REGULAR', 'PREMIUM', 'VIP'] as const).filter(
    (cat) => !seatMap.data || seatMap.data.seats.some((seat) => seat.category === cat),
  );
  const started = new Date(s.startsAt).getTime() <= Date.now();
  const bookable = s.status === 'SCHEDULED' && !started;
  const total = sumMoney(selected.map((seat) => seat.price));

  return (
    <div className="px-4 pt-24 sm:px-12 sm:pt-28">
      <nav className="text-sm text-mist-500" aria-label="Breadcrumb">
        <Link to={`/movies/${s.movie.slug}#jadwal`} className="hover:text-mist-300">
          ‹ Kembali ke jadwal {s.movie.title}
        </Link>
      </nav>

      <header className="mt-4 flex gap-4">
        <div className="hidden w-20 shrink-0 overflow-hidden rounded sm:block">
          <div className="aspect-[2/3]">
            <PosterArt slug={s.movie.slug} title={s.movie.title} imageUrl={s.movie.posterUrl} showTitle={false} />
          </div>
        </div>
        <div>
          <h1 className="font-display text-4xl tracking-wide text-white sm:text-5xl">{s.movie.title}</h1>
          <div className="mt-2 flex flex-wrap items-center gap-x-4 gap-y-1 text-sm text-mist-300">
            <AgeBadge rating={s.movie.ageRating} />
            <span className="flex items-center gap-1">
              <MapPinIcon size={15} /> {s.cinema.name}
            </span>
            <span className="flex items-center gap-1">
              <ScreenIcon size={15} /> {s.auditorium.name} <FormatBadge format={s.auditorium.format} />
            </span>
            <span className="flex items-center gap-1">
              <ClockIcon size={15} /> {formatLongDate(localDateKey(s.startsAt))}, {formatTime(s.startsAt)}–{formatTime(s.endsAt)} WIB
            </span>
          </div>
        </div>
      </header>

      {!bookable && (
        <p className="mt-6 rounded border border-gold-400/30 bg-gold-400/10 px-4 py-3 text-sm text-gold-400" role="status">
          {s.status === 'CANCELLED' ? 'Jadwal ini dibatalkan.' : 'Jadwal ini sudah dimulai dan tidak bisa dipesan.'}
        </p>
      )}

      <div className="mt-8 grid gap-8 lg:grid-cols-[1fr_340px]">
        <section aria-labelledby="pilih-kursi" className="min-w-0 rounded-lg border border-white/10 bg-ink-850 p-4 sm:p-6">
          <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
            <h2 id="pilih-kursi" className="text-lg font-bold text-mist-200">
              Pilih Kursi
            </h2>
            <SeatLegend />
          </div>
          <div className="mb-4 inline-flex rounded-md bg-black/40 p-1 text-sm" role="tablist" aria-label="Tampilan kursi">
            {(
              [
                ['2d', 'Denah 2D'],
                ['3d', 'Auditorium 3D'],
              ] as const
            ).map(([value, label]) => (
              <button
                key={value}
                type="button"
                role="tab"
                aria-selected={view === value}
                onClick={() => setView(value)}
                className={`rounded px-3 py-1.5 font-semibold transition ${
                  view === value ? 'bg-white/15 text-white' : 'text-mist-400 hover:text-mist-200'
                }`}
              >
                {label}
              </button>
            ))}
          </div>
          {seatMap.isError ? (
            <ErrorState error={seatMap.error} onRetry={() => void seatMap.refetch()} />
          ) : seatMap.isPending ? (
            <Skeleton className="aspect-[16/10] w-full" />
          ) : view === '3d' ? (
            <SeatExplorer3D
              layout={seatMap.data.layout}
              seats={seatMap.data.seats}
              selectedIds={bookable ? selectedIds : []}
              bookable={bookable}
              cameraView={cameraView}
              onCameraViewChange={setCameraView}
              selectMode={selectMode && bookable}
              onSelectModeChange={setSelectMode}
              focusedId={focusedId}
              onFocus={(seat) => setFocusedId(seat.id)}
              onToggle={onToggle}
            />
          ) : (
            <div>
              <SeatMap2D
                layout={seatMap.data.layout}
                seats={seatMap.data.seats}
                selected={bookable ? selectedIds : []}
                onToggle={bookable ? onToggle : () => {}}
              />
              {webgl && previewSeat && (
                <div className="mt-3 flex items-end justify-end gap-3">
                  <p className="hidden max-w-48 text-right text-xs text-mist-500 sm:block">
                    Pratinjau sudut pandang dari kursi {previewSeat.label}. Klik untuk membuka di 3D.
                  </p>
                  <SeatViewThumbnail
                  key={previewSeat.id}
                  layout={seatMap.data.layout}
                  seats={seatMap.data.seats}
                  seat={previewSeat}
                  onOpen={openSeatView}
                  />
                </div>
              )}
            </div>
          )}
          <p className="mt-4 text-xs text-mist-500">
            Garis tepi emas = VIP, ungu = Premium. Status kursi diperbarui otomatis setiap 5 detik.
          </p>
        </section>

        <aside className="h-fit rounded-lg border border-white/10 bg-ink-850 p-5 lg:sticky lg:top-24" aria-label="Ringkasan pesanan">
          <h2 className="text-lg font-bold text-mist-200">Ringkasan</h2>
          <dl className="mt-4 space-y-1.5">
            {categories.map((cat) => (
              <div key={cat} className="flex items-baseline justify-between">
                <dt className="text-sm text-mist-400">{CATEGORY_LABEL[cat]}</dt>
                <dd className="text-lg font-bold text-gold-400">{formatRupiah(s.categoryPrices[cat])}</dd>
              </div>
            ))}
          </dl>

          <div className="mt-5 border-t border-white/10 pt-4">
            <p className="text-sm text-mist-400">
              Kursi dipilih ({selected.length}/{MAX_SEATS_PER_BOOKING})
            </p>
            {selected.length === 0 ? (
              <p className="mt-2 text-sm text-mist-500">Klik kursi hijau pada denah untuk memilih.</p>
            ) : (
              <ul className="mt-2 space-y-1.5 text-sm">
                {selected.map((seat) => (
                  <li key={seat.id} className="flex items-center justify-between gap-2">
                    <button
                      type="button"
                      onClick={() => onToggle(seat)}
                      className="rounded bg-seat-selected px-2 py-0.5 text-xs font-bold text-white hover:opacity-80"
                      aria-label={`Hapus kursi ${seat.label}`}
                    >
                      {seat.label} ✕
                    </button>
                    <span className="text-mist-400">{CATEGORY_LABEL[seat.category]}</span>
                    <span className="ml-auto text-mist-200">{formatRupiah(seat.price)}</span>
                  </li>
                ))}
              </ul>
            )}
          </div>

          {notice && (
            <p className="mt-4 rounded bg-seat-reserved/15 px-3 py-2 text-xs text-seat-reserved" role="alert">
              {notice}
            </p>
          )}

          <div className="mt-5 flex items-baseline justify-between border-t border-white/10 pt-4">
            <span className="text-sm text-mist-400">Total</span>
            <span className="text-2xl font-bold text-white">{formatRupiah(total)}</span>
          </div>
          <button
            type="button"
            disabled={!bookable || selected.length === 0 || hold.isPending}
            onClick={onContinue}
            className={`${buttonStyles.brand} mt-5 w-full !py-3`}
          >
            {hold.isPending ? 'Menahan kursi…' : user ? 'Lanjut ke Pembayaran' : 'Masuk untuk Memesan'}
          </button>
          <p className="mt-2 text-center text-xs text-mist-500">
            Kursi ditahan untukmu selama {Math.round((seatMap.data?.holdTtlSeconds ?? 300) / 60)} menit setelah
            menekan tombol ini.
          </p>
        </aside>
      </div>
    </div>
  );
}
