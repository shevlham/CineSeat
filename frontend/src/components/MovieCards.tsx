import { Link } from 'react-router';
import { formatDuration, formatReleaseDate } from '@/lib/format';
import type { Movie } from '@/types/api';
import { PosterArt } from './PosterArt';
import { AgeBadge } from './ui';

/** Lebar kartu poster di baris geser (dipakai juga oleh skeleton). */
export const TILE_WIDTH = 'w-[38vw] sm:w-[26vw] md:w-[19vw] lg:w-[15vw] xl:w-[12.5vw]';

/** Kartu poster potret (2:3) untuk baris geser: poster utuh, judul & info di bawahnya. */
export function MovieTile({ movie }: { movie: Movie }) {
  const comingSoon = movie.status === 'COMING_SOON';
  return (
    <Link
      to={`/movies/${movie.slug}`}
      className={`group/tile block shrink-0 snap-start ${TILE_WIDTH}`}
      aria-label={`${movie.title}, ${movie.ageRating}, ${formatDuration(movie.durationMinutes)}`}
    >
      <div className="relative aspect-[2/3] overflow-hidden rounded-lg bg-ink-800 shadow-lg ring-1 ring-white/10 transition duration-300 group-hover/tile:-translate-y-1 group-hover/tile:shadow-2xl group-hover/tile:ring-white/40 group-focus-visible/tile:ring-2 group-focus-visible/tile:ring-white">
        <PosterArt slug={movie.slug} title={movie.title} genres={movie.genres} imageUrl={movie.posterUrl} />
        {comingSoon && (
          <span className="absolute left-2 top-2 rounded-sm bg-brand-500 px-1.5 py-0.5 text-[10px] font-bold uppercase tracking-wider text-white">
            Segera
          </span>
        )}
      </div>
      <div className="mt-2.5 space-y-1 pr-1">
        <p className="line-clamp-2 text-sm font-semibold leading-snug text-mist-200 group-hover/tile:text-white">
          {movie.title}
        </p>
        <div className="flex items-center gap-2 text-xs text-mist-400">
          <AgeBadge rating={movie.ageRating} />
          <span>{comingSoon ? formatReleaseDate(movie.releaseDate) : formatDuration(movie.durationMinutes)}</span>
        </div>
        <p className="line-clamp-1 text-xs text-mist-500">{movie.genres.map((g) => g.name).join(', ')}</p>
      </div>
    </Link>
  );
}

/** Kartu poster potret untuk grid jelajah film. */
export function PosterCard({ movie }: { movie: Movie }) {
  return (
    <Link to={`/movies/${movie.slug}`} className="group block animate-fade-in">
      <div className="relative aspect-[2/3] overflow-hidden rounded-lg bg-ink-800 shadow-lg ring-1 ring-white/10 transition duration-300 group-hover:-translate-y-1 group-hover:ring-white/40 group-focus-visible:ring-2 group-focus-visible:ring-white">
        <PosterArt slug={movie.slug} title={movie.title} genres={movie.genres} imageUrl={movie.posterUrl} />
        {movie.status === 'COMING_SOON' && (
          <span className="absolute left-2 top-2 rounded-sm bg-brand-500 px-1.5 py-0.5 text-[10px] font-bold uppercase tracking-wider text-white">
            Segera
          </span>
        )}
      </div>
      <div className="mt-2 space-y-1">
        <p className="line-clamp-2 text-sm font-semibold text-mist-200">{movie.title}</p>
        <div className="flex items-center gap-2 text-xs text-mist-400">
          <AgeBadge rating={movie.ageRating} />
          <span>{formatDuration(movie.durationMinutes)}</span>
          <span className="line-clamp-1">{movie.genres[0]?.name}</span>
        </div>
      </div>
    </Link>
  );
}
