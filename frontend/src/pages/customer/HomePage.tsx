import { useMemo } from 'react';
import { Link } from 'react-router';
import { Billboard } from '@/components/Billboard';
import { MapPinIcon } from '@/components/icons';
import { MovieTile } from '@/components/MovieCards';
import { MovieRow } from '@/components/MovieRow';
import { ErrorState, Skeleton } from '@/components/ui';
import { useCinemas, useMovies } from '@/features/queries';
import { localDateKey } from '@/lib/format';
import { hashString } from '@/lib/poster';
import { useCity } from '@/hooks/useCity';
import type { Movie } from '@/types/api';

/** Film unggulan berganti setiap hari, tetapi stabil sepanjang hari itu. */
function pickFeatured(movies: Movie[]): Movie | undefined {
  // Utamakan film yang punya backdrop lebar agar hero tidak memakai poster potret yang terpotong.
  const withBackdrop = movies.filter((m) => m.backdropUrl);
  const pool = withBackdrop.length > 0 ? withBackdrop : movies;
  if (pool.length === 0) return undefined;
  return pool[hashString(localDateKey(new Date())) % pool.length];
}

export function HomePage() {
  const [city] = useCity();
  const nowShowing = useMovies({ status: 'NOW_SHOWING', city: city || undefined, pageSize: 50 });
  const comingSoon = useMovies({ status: 'COMING_SOON', pageSize: 50 });
  const cinemas = useCinemas(city || undefined);

  const playing = nowShowing.data?.movies ?? [];
  const featured = useMemo(() => pickFeatured(playing), [playing]);

  // Baris per genre: hanya genre yang punya minimal 2 film sedang tayang.
  const genreRows = useMemo(() => {
    const map = new Map<string, { name: string; slug: string; movies: Movie[] }>();
    for (const m of playing) {
      for (const g of m.genres) {
        const row = map.get(g.slug) ?? { name: g.name, slug: g.slug, movies: [] };
        row.movies.push(m);
        map.set(g.slug, row);
      }
    }
    return [...map.values()].filter((r) => r.movies.length >= 2).sort((a, b) => b.movies.length - a.movies.length);
  }, [playing]);

  if (nowShowing.isError) {
    return (
      <div className="px-4 pt-28 sm:px-12">
        <ErrorState error={nowShowing.error} onRetry={() => void nowShowing.refetch()} />
      </div>
    );
  }

  return (
    <div className="pb-8">
      {featured ? (
        <Billboard movie={featured} />
      ) : nowShowing.isPending ? (
        <Skeleton className="h-[520px] w-full rounded-none" />
      ) : (
        <div className="px-4 pb-6 pt-28 sm:px-12">
          <h1 className="font-display text-5xl tracking-wide text-white">
            Belum ada film tayang{city ? ` di ${city}` : ''}
          </h1>
          <p className="mt-2 text-mist-400">Coba pilih kota lain dari menu di atas.</p>
        </div>
      )}

      <div className="relative z-10 mt-2 space-y-4">
        <MovieRow
          title={city ? `Sedang Tayang di ${city}` : 'Sedang Tayang'}
          href="/movies?status=NOW_SHOWING"
          loading={nowShowing.isPending}
        >
          {playing.map((m) => (
            <MovieTile key={m.id} movie={m} />
          ))}
        </MovieRow>

        {(comingSoon.data?.movies.length ?? 0) > 0 && (
          <MovieRow title="Segera Tayang" href="/movies?status=COMING_SOON">
            {comingSoon.data!.movies.map((m) => (
              <MovieTile key={m.id} movie={m} />
            ))}
          </MovieRow>
        )}

        {genreRows.map((row) => (
          <MovieRow key={row.slug} title={row.name} href={`/movies?genre=${row.slug}`}>
            {row.movies.map((m) => (
              <MovieTile key={m.id} movie={m} />
            ))}
          </MovieRow>
        ))}

        {(cinemas.data?.length ?? 0) > 0 && (
          <section className="px-4 pt-4 sm:px-12" aria-label="Bioskop">
            <h2 className="mb-3 text-base font-bold text-mist-200 sm:text-xl">
              {city ? `Bioskop di ${city}` : 'Bioskop CineSeat'}
            </h2>
            <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
              {cinemas.data!.map((c) => (
                <Link
                  key={c.id}
                  to={`/cinemas/${c.id}`}
                  className="group rounded-md border border-white/10 bg-ink-850 p-4 transition hover:border-white/30 hover:bg-ink-800"
                >
                  <p className="font-semibold text-mist-200 group-hover:text-white">{c.name}</p>
                  <p className="mt-1 flex items-center gap-1 text-xs text-mist-400">
                    <MapPinIcon size={14} /> {c.address}, {c.city}
                  </p>
                  <p className="mt-3 text-xs text-mist-500">{c.auditoriumCount} studio</p>
                </Link>
              ))}
            </div>
          </section>
        )}
      </div>
    </div>
  );
}
