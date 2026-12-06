import { useEffect, useMemo, useState } from 'react';
import { useParams } from 'react-router';
import { MapPinIcon } from '@/components/icons';
import { DateTabs, ShowtimesByMovie } from '@/components/Showtimes';
import { EmptyState, ErrorState, FormatBadge, PageNotFound, Skeleton } from '@/components/ui';
import { useCinema, useShowtimes } from '@/features/queries';
import { localDateKey, upcomingDateKeys } from '@/lib/format';
import { ApiError } from '@/services/api';

export function CinemaDetailPage() {
  const id = Number(useParams().id);
  const cinema = useCinema(id);
  const showtimes = useShowtimes({ cinemaId: id, limit: 500 }, Boolean(cinema.data));
  const [date, setDate] = useState(() => localDateKey(new Date()));

  const dates = useMemo(() => {
    const withShows = new Set((showtimes.data ?? []).map((s) => localDateKey(s.startsAt)));
    return upcomingDateKeys(7).filter((d) => withShows.has(d));
  }, [showtimes.data]);
  useEffect(() => {
    if (dates.length > 0 && !dates.includes(date)) setDate(dates[0]!);
  }, [dates, date]);
  const todays = useMemo(
    () => (showtimes.data ?? []).filter((s) => localDateKey(s.startsAt) === date),
    [showtimes.data, date],
  );

  if (!Number.isFinite(id) || (cinema.error instanceof ApiError && cinema.error.status === 404)) {
    return <PageNotFound message="Bioskop ini tidak ditemukan." />;
  }
  if (cinema.isError) {
    return (
      <div className="px-4 pt-28 sm:px-12">
        <ErrorState error={cinema.error} onRetry={() => void cinema.refetch()} />
      </div>
    );
  }
  if (cinema.isPending) return <Skeleton className="mx-4 mt-28 h-64 sm:mx-12" />;

  const c = cinema.data;
  return (
    <div className="px-4 pt-24 sm:px-12 sm:pt-28">
      <header className="border-b border-white/10 pb-6">
        <p className="text-xs font-bold uppercase tracking-[0.3em] text-brand-400">{c.city}</p>
        <h1 className="mt-2 font-display text-5xl tracking-wide text-white sm:text-6xl">{c.name}</h1>
        <p className="mt-2 flex items-center gap-1 text-sm text-mist-400">
          <MapPinIcon size={16} /> {c.address}, {c.city}
        </p>
        {c.description && <p className="mt-3 max-w-2xl text-mist-300">{c.description}</p>}
        <ul className="mt-5 flex flex-wrap gap-2" aria-label="Studio">
          {c.auditoriums.map((a) => (
            <li key={a.id} className="flex items-center gap-2 rounded border border-white/10 bg-ink-850 px-3 py-1.5 text-sm">
              <span className="font-semibold text-mist-200">{a.name}</span>
              <FormatBadge format={a.format} />
              <span className="text-xs text-mist-500">{a.capacity} kursi</span>
            </li>
          ))}
        </ul>
      </header>

      <section className="mt-8" aria-labelledby="jadwal-bioskop">
        <h2 id="jadwal-bioskop" className="mb-4 text-xl font-bold text-mist-200">
          Jadwal Tayang
        </h2>
        {showtimes.isError ? (
          <ErrorState error={showtimes.error} onRetry={() => void showtimes.refetch()} />
        ) : showtimes.isPending ? (
          <Skeleton className="h-48" />
        ) : dates.length === 0 ? (
          <EmptyState title="Belum ada jadwal dalam 7 hari ke depan" />
        ) : (
          <div className="space-y-5">
            <DateTabs dates={dates} value={date} onChange={setDate} />
            <ShowtimesByMovie showtimes={todays} />
          </div>
        )}
      </section>
    </div>
  );
}
