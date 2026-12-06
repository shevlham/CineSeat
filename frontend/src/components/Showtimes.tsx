/** Tab tanggal dan daftar jam tayang yang dikelompokkan per bioskop atau per film. */

import { Link } from 'react-router';
import { dateTabLabel, formatRupiah, formatTime, localDateKey } from '@/lib/format';
import { minMoney } from '@/lib/money';
import type { Showtime } from '@/types/api';
import { MapPinIcon } from './icons';
import { PosterArt } from './PosterArt';
import { AgeBadge, FormatBadge } from './ui';

export function DateTabs({
  dates,
  value,
  onChange,
}: {
  dates: string[];
  value: string;
  onChange: (date: string) => void;
}) {
  const today = localDateKey(new Date());
  return (
    <div role="tablist" aria-label="Tanggal tayang" className="scrollbar-none -mx-4 flex gap-2 overflow-x-auto px-4 pb-1">
      {dates.map((d) => {
        const { top, bottom } = dateTabLabel(d, today);
        const active = d === value;
        return (
          <button
            key={d}
            type="button"
            role="tab"
            aria-selected={active}
            onClick={() => onChange(d)}
            className={`flex min-w-[72px] shrink-0 flex-col items-center rounded-md border px-3 py-2 transition ${
              active
                ? 'border-mist-200 bg-mist-200 text-ink-950'
                : 'border-white/15 bg-white/5 text-mist-300 hover:border-white/40'
            }`}
          >
            <span className="text-xs font-semibold">{top}</span>
            <span className="text-sm font-bold">{bottom}</span>
          </button>
        );
      })}
    </div>
  );
}

function TimeChip({ s }: { s: Showtime }) {
  const soldOut = s.availableSeats === 0;
  const fewLeft = !soldOut && s.availableSeats <= Math.max(10, s.totalSeats * 0.1);
  const label = `${formatTime(s.startsAt)}, ${s.auditorium.name}, ${soldOut ? 'habis' : `${s.availableSeats} kursi tersisa`}`;
  if (soldOut) {
    return (
      <span aria-label={label} className="flex flex-col items-center rounded border border-white/10 px-3 py-1.5 text-mist-500 line-through">
        <span className="text-sm font-bold">{formatTime(s.startsAt)}</span>
        <span className="text-[10px]">Habis</span>
      </span>
    );
  }
  return (
    <Link
      to={`/showtimes/${s.id}`}
      aria-label={label}
      className="group flex flex-col items-center rounded border border-white/20 px-3 py-1.5 transition hover:border-white hover:bg-white hover:text-ink-950"
    >
      <span className="text-sm font-bold">{formatTime(s.startsAt)}</span>
      <span className={`text-[10px] ${fewLeft ? 'text-gold-400 group-hover:text-ink-950' : 'text-mist-400 group-hover:text-ink-950'}`}>
        {fewLeft ? `Sisa ${s.availableSeats}` : s.auditorium.name}
      </span>
    </Link>
  );
}

function priceFrom(list: Showtime[]): string | null {
  return minMoney(list.flatMap((s) => Object.values(s.categoryPrices)));
}

function groupBy<T>(items: T[], key: (item: T) => string): [string, T[]][] {
  const map = new Map<string, T[]>();
  for (const item of items) {
    const k = key(item);
    const bucket = map.get(k);
    if (bucket) bucket.push(item);
    else map.set(k, [item]);
  }
  return [...map.entries()];
}

/** Untuk halaman film: bioskop → format studio → jam. */
export function ShowtimesByCinema({ showtimes }: { showtimes: Showtime[] }) {
  const byCinema = groupBy(showtimes, (s) => String(s.cinema.id));
  return (
    <div className="divide-y divide-white/10 rounded-lg border border-white/10 bg-ink-850">
      {byCinema.map(([cinemaId, list]) => {
        const cinema = list[0]!.cinema;
        const from = priceFrom(list);
        return (
          <div key={cinemaId} className="p-4 sm:p-5">
            <div className="flex flex-wrap items-baseline justify-between gap-2">
              <Link to={`/cinemas/${cinema.id}`} className="font-semibold text-mist-200 hover:underline">
                {cinema.name}
              </Link>
              <span className="flex items-center gap-1 text-xs text-mist-400">
                <MapPinIcon size={14} /> {cinema.city}
                {from && <span className="ml-3 text-mist-300">mulai {formatRupiah(from)}</span>}
              </span>
            </div>
            {groupBy(list, (s) => s.auditorium.format).map(([format, slots]) => (
              <div key={format} className="mt-3 flex flex-wrap items-center gap-2">
                <span className="w-20 shrink-0 text-xs font-semibold uppercase tracking-wider text-mist-500">
                  {format === 'REGULAR' ? '2D Reguler' : format}
                </span>
                {slots.map((s) => (
                  <TimeChip key={s.id} s={s} />
                ))}
              </div>
            ))}
          </div>
        );
      })}
    </div>
  );
}

/** Untuk halaman bioskop: film → jam. */
export function ShowtimesByMovie({ showtimes }: { showtimes: Showtime[] }) {
  const byMovie = groupBy(showtimes, (s) => String(s.movie.id));
  return (
    <div className="space-y-3">
      {byMovie.map(([movieId, list]) => {
        const movie = list[0]!.movie;
        return (
          <div key={movieId} className="flex gap-4 rounded-lg border border-white/10 bg-ink-850 p-3 sm:p-4">
            <Link to={`/movies/${movie.slug}`} className="w-20 shrink-0 overflow-hidden rounded sm:w-24">
              <div className="aspect-[2/3]">
                <PosterArt slug={movie.slug} title={movie.title} imageUrl={movie.posterUrl} />
              </div>
            </Link>
            <div className="min-w-0 flex-1">
              <Link to={`/movies/${movie.slug}`} className="font-semibold text-mist-200 hover:underline">
                {movie.title}
              </Link>
              <div className="mt-1 flex items-center gap-2 text-xs text-mist-400">
                <AgeBadge rating={movie.ageRating} />
                <span>{movie.durationMinutes} menit</span>
              </div>
              <div className="mt-3 flex flex-wrap items-center gap-2">
                {list.map((s) => (
                  <div key={s.id} className="flex items-center gap-1">
                    <TimeChip s={s} />
                    <FormatBadge format={s.auditorium.format} />
                  </div>
                ))}
              </div>
            </div>
          </div>
        );
      })}
    </div>
  );
}
