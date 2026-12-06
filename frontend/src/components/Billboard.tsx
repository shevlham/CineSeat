import { Link } from 'react-router';
import { formatDuration, releaseYear } from '@/lib/format';
import type { Movie } from '@/types/api';
import { InfoIcon, TicketIcon } from './icons';
import { PosterArt } from './PosterArt';
import { AgeBadge, buttonStyles } from './ui';

/**
 * Hero film unggulan: latar backdrop (atau poster yang diburamkan bila tidak ada backdrop),
 * informasi film di kiri, dan poster utuh 2:3 di kanan.
 */
export function Billboard({ movie }: { movie: Movie }) {
  const background = movie.backdropUrl ?? movie.posterUrl;
  return (
    <section className="relative w-full overflow-hidden" aria-label={`Film unggulan: ${movie.title}`}>
      <div className={`absolute inset-0 ${movie.backdropUrl ? '' : 'scale-110 blur-2xl'}`}>
        <PosterArt
          slug={movie.slug}
          title={movie.title}
          genres={movie.genres}
          imageUrl={background}
          variant="backdrop"
          showTitle={false}
        />
      </div>
      <div className="absolute inset-0 bg-gradient-to-r from-ink-900 via-ink-900/80 to-ink-900/40" />
      <div className="absolute inset-x-0 bottom-0 h-32 bg-gradient-to-t from-ink-900 to-transparent" />

      <div className="relative mx-auto flex max-w-7xl items-center gap-10 px-4 pb-14 pt-28 sm:px-12 sm:pt-32">
        <div className="min-w-0 flex-1">
          <p className="mb-3 text-xs font-bold uppercase tracking-[0.3em] text-brand-400">
            {movie.status === 'NOW_SHOWING' ? 'Sedang tayang' : 'Segera tayang'}
          </p>
          <h1 className="font-display text-5xl leading-[0.9] tracking-wide text-white drop-shadow-lg sm:text-7xl">
            {movie.title}
          </h1>
          <div className="mt-4 flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-mist-300">
            <AgeBadge rating={movie.ageRating} />
            <span>{releaseYear(movie.releaseDate)}</span>
            <span>{formatDuration(movie.durationMinutes)}</span>
            <span className="text-mist-400">{movie.genres.map((g) => g.name).join(' • ')}</span>
          </div>
          <p className="mt-4 line-clamp-3 max-w-xl text-sm text-mist-300 sm:text-base">{movie.synopsis}</p>
          <div className="mt-6 flex flex-wrap gap-3">
            <Link to={`/movies/${movie.slug}#jadwal`} className={buttonStyles.brand}>
              <TicketIcon size={20} /> Pilih Jadwal
            </Link>
            <Link to={`/movies/${movie.slug}`} className={buttonStyles.secondary}>
              <InfoIcon size={20} /> Detail Film
            </Link>
          </div>
        </div>

        <Link
          to={`/movies/${movie.slug}`}
          className="hidden w-56 shrink-0 overflow-hidden rounded-xl shadow-2xl ring-1 ring-white/15 transition hover:-translate-y-1 hover:ring-white/40 md:block lg:w-64"
          aria-label={`Poster ${movie.title}`}
        >
          <div className="aspect-[2/3]">
            <PosterArt slug={movie.slug} title={movie.title} genres={movie.genres} imageUrl={movie.posterUrl} />
          </div>
        </Link>
      </div>
    </section>
  );
}
