import { useEffect, useMemo, useState } from 'react';
import { Link, useLocation, useParams } from 'react-router';
import { PosterArt } from '@/components/PosterArt';
import { DateTabs, ShowtimesByCinema } from '@/components/Showtimes';
import { TicketIcon } from '@/components/icons';
import { AgeBadge, EmptyState, ErrorState, PageNotFound, Skeleton, buttonStyles } from '@/components/ui';
import { useMovie, useShowtimes } from '@/features/queries';
import { formatDuration, formatReleaseDate, localDateKey, releaseYear, upcomingDateKeys } from '@/lib/format';
import { useCity } from '@/hooks/useCity';
import { ApiError } from '@/services/api';

const DAYS = 7;

export function MovieDetailPage() {
  const { slug } = useParams();
  const { hash } = useLocation();
  const [city, setCity] = useCity();
  const movie = useMovie(slug);
  const [date, setDate] = useState(() => localDateKey(new Date()));

  // Ambil semua jadwal 7 hari sekali, lalu filter per tanggal di klien (tab terasa instan).
  const showtimes = useShowtimes(
    { movieId: movie.data?.id, city: city || undefined, limit: 500 },
    Boolean(movie.data && movie.data.status !== 'ENDED'),
  );

  const dates = useMemo(() => {
    const window = upcomingDateKeys(DAYS);
    const withShows = new Set((showtimes.data ?? []).map((s) => localDateKey(s.startsAt)));
    return window.filter((d) => withShows.has(d));
  }, [showtimes.data]);

  useEffect(() => {
    if (dates.length > 0 && !dates.includes(date)) setDate(dates[0]!);
  }, [dates, date]);

  useEffect(() => {
    if (hash === '#jadwal' && movie.data) {
      document.getElementById('jadwal')?.scrollIntoView({ behavior: 'smooth' });
    }
  }, [hash, movie.data]);

  const todays = useMemo(
    () => (showtimes.data ?? []).filter((s) => localDateKey(s.startsAt) === date),
    [showtimes.data, date],
  );

  if (movie.isError) {
    if (movie.error instanceof ApiError && movie.error.status === 404) {
      return <PageNotFound message="Film ini tidak ditemukan." />;
    }
    return (
      <div className="px-4 pt-28 sm:px-12">
        <ErrorState error={movie.error} onRetry={() => void movie.refetch()} />
      </div>
    );
  }
  if (movie.isPending) {
    return <Skeleton className="h-[70vh] w-full rounded-none" />;
  }

  const m = movie.data;
  return (
    <article>
      <section className="relative min-h-[70vh] overflow-hidden">
        <div className="absolute inset-0">
          <PosterArt slug={m.slug} title={m.title} genres={m.genres} imageUrl={m.backdropUrl ?? m.posterUrl} variant="backdrop" showTitle={false} />
        </div>
        <div className="absolute inset-0 bg-gradient-to-r from-ink-900 via-ink-900/75 to-ink-900/20" />
        <div className="absolute inset-x-0 bottom-0 h-48 bg-gradient-to-t from-ink-900 to-transparent" />

        <div className="relative flex flex-col gap-8 px-4 pb-12 pt-28 sm:px-12 md:flex-row md:items-end md:pt-36">
          <div className="w-40 shrink-0 overflow-hidden rounded-md shadow-2xl ring-1 ring-white/10 sm:w-56">
            <div className="aspect-[2/3]">
              <PosterArt slug={m.slug} title={m.title} genres={m.genres} imageUrl={m.posterUrl} />
            </div>
          </div>
          <div className="max-w-2xl">
            {m.status === 'COMING_SOON' && (
              <p className="mb-2 text-xs font-bold uppercase tracking-[0.3em] text-brand-400">
                Tayang {formatReleaseDate(m.releaseDate)}
              </p>
            )}
            <h1 className="font-display text-6xl leading-[0.9] tracking-wide text-white sm:text-7xl">{m.title}</h1>
            <div className="mt-4 flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-mist-300">
              <AgeBadge rating={m.ageRating} />
              <span>{releaseYear(m.releaseDate)}</span>
              <span>{formatDuration(m.durationMinutes)}</span>
              {m.language && <span>{m.language}</span>}
            </div>
            <p className="mt-5 text-base leading-relaxed text-mist-300">{m.synopsis}</p>
            <dl className="mt-5 grid gap-1.5 text-sm">
              {m.castMembers && (
                <div className="flex gap-2">
                  <dt className="text-mist-500">Pemeran:</dt>
                  <dd className="text-mist-300">{m.castMembers}</dd>
                </div>
              )}
              {m.director && (
                <div className="flex gap-2">
                  <dt className="text-mist-500">Sutradara:</dt>
                  <dd className="text-mist-300">{m.director}</dd>
                </div>
              )}
              <div className="flex gap-2">
                <dt className="text-mist-500">Genre:</dt>
                <dd className="flex flex-wrap gap-x-1 text-mist-300">
                  {m.genres.map((g, i) => (
                    <Link key={g.id} to={`/movies?genre=${g.slug}`} className="hover:underline">
                      {g.name}
                      {i < m.genres.length - 1 ? ',' : ''}
                    </Link>
                  ))}
                </dd>
              </div>
            </dl>
            {m.status === 'NOW_SHOWING' && (
              <a href="#jadwal" className={`${buttonStyles.primary} mt-7`}>
                <TicketIcon size={20} /> Pilih Jadwal
              </a>
            )}
          </div>
        </div>
      </section>

      <section id="jadwal" className="scroll-mt-20 px-4 sm:px-12" aria-labelledby="jadwal-title">
        <div className="flex flex-wrap items-end justify-between gap-3">
          <h2 id="jadwal-title" className="text-xl font-bold text-mist-200 sm:text-2xl">
            Jadwal Tayang{city ? ` di ${city}` : ''}
          </h2>
          {city && (
            <button type="button" onClick={() => setCity('')} className="text-sm text-mist-400 underline-offset-4 hover:underline">
              Tampilkan semua kota
            </button>
          )}
        </div>

        <div className="mt-5">
          {m.status === 'COMING_SOON' ? (
            <EmptyState title="Belum ada jadwal">
              Film ini mulai tayang {formatReleaseDate(m.releaseDate)}. Jadwal akan muncul setelah bioskop menambahkannya.
            </EmptyState>
          ) : m.status === 'ENDED' ? (
            <EmptyState title="Film ini sudah selesai tayang" />
          ) : showtimes.isError ? (
            <ErrorState error={showtimes.error} onRetry={() => void showtimes.refetch()} />
          ) : showtimes.isPending ? (
            <Skeleton className="h-40 w-full" />
          ) : dates.length === 0 ? (
            <EmptyState title={`Tidak ada jadwal${city ? ` di ${city}` : ''} dalam ${DAYS} hari ke depan`}>
              {city && 'Coba pilih “Semua kota”.'}
            </EmptyState>
          ) : (
            <div className="space-y-5">
              <DateTabs dates={dates} value={date} onChange={setDate} />
              <ShowtimesByCinema showtimes={todays} />
              <p className="text-xs text-mist-500">Semua jam dalam WIB. Harga dapat berbeda per kategori kursi.</p>
            </div>
          )}
        </div>
      </section>
    </article>
  );
}
