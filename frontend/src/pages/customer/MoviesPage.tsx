import { useEffect, useState } from 'react';
import { useSearchParams } from 'react-router';
import { PosterCard } from '@/components/MovieCards';
import { EmptyState, ErrorState, Skeleton } from '@/components/ui';
import { useGenres, useMovies } from '@/features/queries';
import { useCity } from '@/hooks/useCity';
import type { MovieStatus } from '@/types/api';

const STATUS_TABS: { value: MovieStatus | ''; label: string }[] = [
  { value: '', label: 'Semua' },
  { value: 'NOW_SHOWING', label: 'Sedang Tayang' },
  { value: 'COMING_SOON', label: 'Segera Tayang' },
];

const PAGE_SIZE = 24;

export function MoviesPage() {
  const [params, setParams] = useSearchParams();
  const [city] = useCity();
  const status = (params.get('status') ?? '') as MovieStatus | '';
  const genre = params.get('genre') ?? '';
  const q = params.get('q') ?? '';
  const page = Math.max(1, Number(params.get('page')) || 1);
  const [term, setTerm] = useState(q);
  useEffect(() => setTerm(q), [q]);

  const genres = useGenres();
  const movies = useMovies({
    status: status || undefined,
    genre: genre || undefined,
    q: q || undefined,
    // Filter kota hanya relevan untuk film yang sedang tayang.
    city: status === 'NOW_SHOWING' && city ? city : undefined,
    page,
    pageSize: PAGE_SIZE,
  });

  const update = (patch: Record<string, string>) => {
    const next = new URLSearchParams(params);
    for (const [k, v] of Object.entries(patch)) {
      if (v) next.set(k, v);
      else next.delete(k);
    }
    if (!('page' in patch)) next.delete('page');
    setParams(next, { replace: true });
  };

  // Debounce input pencarian agar tidak memanggil API di setiap ketikan.
  useEffect(() => {
    if (term.trim() === q) return;
    const t = setTimeout(() => update({ q: term.trim() }), 350);
    return () => clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [term]);

  const total = movies.data?.meta.total ?? 0;
  const pages = Math.max(1, Math.ceil(total / PAGE_SIZE));
  const activeGenre = genres.data?.find((g) => g.slug === genre);

  return (
    <div className="px-4 pt-24 sm:px-12 sm:pt-28">
      <div className="flex flex-col gap-4 lg:flex-row lg:items-end lg:justify-between">
        <div>
          <h1 className="font-display text-5xl tracking-wide text-white">{activeGenre ? activeGenre.name : 'Film'}</h1>
          <p className="mt-1 text-sm text-mist-400">
            {movies.isPending ? 'Memuat…' : `${total} film${q ? ` untuk “${q}”` : ''}`}
            {status === 'NOW_SHOWING' && city ? ` · di ${city}` : ''}
          </p>
        </div>
        <input
          type="search"
          value={term}
          onChange={(e) => setTerm(e.target.value)}
          placeholder="Cari judul film…"
          aria-label="Cari judul film"
          className="w-full rounded border border-white/20 bg-black/40 px-4 py-2.5 text-sm text-white placeholder:text-mist-500 focus:border-white/60 focus:outline-none lg:w-80"
        />
      </div>

      <div className="mt-6 flex flex-wrap items-center gap-2" role="tablist" aria-label="Status film">
        {STATUS_TABS.map((t) => (
          <button
            key={t.value}
            type="button"
            role="tab"
            aria-selected={status === t.value}
            onClick={() => update({ status: t.value })}
            className={`rounded-full px-4 py-1.5 text-sm font-semibold transition ${
              status === t.value ? 'bg-mist-200 text-ink-950' : 'bg-white/10 text-mist-300 hover:bg-white/20'
            }`}
          >
            {t.label}
          </button>
        ))}
        <span className="mx-1 hidden h-6 w-px bg-white/15 sm:block" aria-hidden />
        <div className="scrollbar-none -mx-4 flex w-full gap-2 overflow-x-auto px-4 sm:mx-0 sm:w-auto sm:flex-wrap sm:px-0">
          <button
            type="button"
            onClick={() => update({ genre: '' })}
            className={`shrink-0 rounded-full border px-3 py-1 text-xs transition ${
              !genre ? 'border-white text-white' : 'border-white/20 text-mist-400 hover:border-white/50'
            }`}
          >
            Semua genre
          </button>
          {genres.data?.map((g) => (
            <button
              key={g.id}
              type="button"
              onClick={() => update({ genre: g.slug === genre ? '' : g.slug })}
              aria-pressed={g.slug === genre}
              className={`shrink-0 rounded-full border px-3 py-1 text-xs transition ${
                g.slug === genre ? 'border-white text-white' : 'border-white/20 text-mist-400 hover:border-white/50'
              }`}
            >
              {g.name}
            </button>
          ))}
        </div>
      </div>

      <div className="mt-8">
        {movies.isError ? (
          <ErrorState error={movies.error} onRetry={() => void movies.refetch()} />
        ) : movies.isPending ? (
          <div className="grid grid-cols-2 gap-x-3 gap-y-6 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-6">
            {Array.from({ length: 12 }, (_, i) => (
              <Skeleton key={i} className="aspect-[2/3]" />
            ))}
          </div>
        ) : movies.data.movies.length === 0 ? (
          <EmptyState title="Tidak ada film yang cocok">Coba kata kunci atau genre lain.</EmptyState>
        ) : (
          <div
            className={`grid grid-cols-2 gap-x-3 gap-y-6 transition-opacity sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-6 ${
              movies.isPlaceholderData ? 'opacity-60' : ''
            }`}
          >
            {movies.data.movies.map((m) => (
              <PosterCard key={m.id} movie={m} />
            ))}
          </div>
        )}
      </div>

      {pages > 1 && (
        <nav className="mt-10 flex items-center justify-center gap-3 text-sm" aria-label="Halaman">
          <button
            type="button"
            disabled={page <= 1}
            onClick={() => update({ page: String(page - 1) })}
            className="rounded border border-white/20 px-3 py-1.5 disabled:opacity-40"
          >
            Sebelumnya
          </button>
          <span className="text-mist-400">
            {page} / {pages}
          </span>
          <button
            type="button"
            disabled={page >= pages}
            onClick={() => update({ page: String(page + 1) })}
            className="rounded border border-white/20 px-3 py-1.5 disabled:opacity-40"
          >
            Berikutnya
          </button>
        </nav>
      )}
    </div>
  );
}
