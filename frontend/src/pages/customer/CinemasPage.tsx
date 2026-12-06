import { Link } from 'react-router';
import { MapPinIcon } from '@/components/icons';
import { EmptyState, ErrorState, Skeleton } from '@/components/ui';
import { useCinemas, useCities } from '@/features/queries';
import { useCity } from '@/hooks/useCity';
import { hashString } from '@/lib/poster';

export function CinemasPage() {
  const [city, setCity] = useCity();
  const cities = useCities();
  const cinemas = useCinemas(city || undefined);

  return (
    <div className="px-4 pt-24 sm:px-12 sm:pt-28">
      <h1 className="font-display text-5xl tracking-wide text-white">Bioskop</h1>
      <div className="mt-5 flex flex-wrap gap-2" role="tablist" aria-label="Kota">
        {['', ...(cities.data ?? [])].map((c) => (
          <button
            key={c || 'all'}
            type="button"
            role="tab"
            aria-selected={city === c}
            onClick={() => setCity(c)}
            className={`rounded-full px-4 py-1.5 text-sm font-semibold transition ${
              city === c ? 'bg-mist-200 text-ink-950' : 'bg-white/10 text-mist-300 hover:bg-white/20'
            }`}
          >
            {c || 'Semua kota'}
          </button>
        ))}
      </div>

      <div className="mt-8">
        {cinemas.isError ? (
          <ErrorState error={cinemas.error} onRetry={() => void cinemas.refetch()} />
        ) : cinemas.isPending ? (
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            {Array.from({ length: 3 }, (_, i) => (
              <Skeleton key={i} className="h-56" />
            ))}
          </div>
        ) : cinemas.data.length === 0 ? (
          <EmptyState title="Belum ada bioskop di kota ini" />
        ) : (
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            {cinemas.data.map((c) => {
              const hue = hashString(c.slug) % 360;
              return (
                <Link
                  key={c.id}
                  to={`/cinemas/${c.id}`}
                  className="group overflow-hidden rounded-lg border border-white/10 bg-ink-850 transition hover:border-white/30"
                >
                  <div
                    className="relative flex h-32 items-end p-4"
                    style={{
                      background: `radial-gradient(circle at 30% 20%, hsl(${hue} 70% 35% / 0.9), transparent 60%), linear-gradient(135deg, hsl(${hue} 40% 12%), #141414)`,
                    }}
                  >
                    {c.imageUrl && (
                      <img src={c.imageUrl} alt="" className="absolute inset-0 h-full w-full object-cover opacity-60" loading="lazy" />
                    )}
                    <span className="relative font-display text-3xl tracking-wide text-white drop-shadow">{c.city}</span>
                  </div>
                  <div className="p-4">
                    <p className="font-semibold text-mist-200 group-hover:text-white">{c.name}</p>
                    <p className="mt-1 flex items-start gap-1 text-xs text-mist-400">
                      <MapPinIcon size={14} className="mt-px shrink-0" /> {c.address}
                    </p>
                    {c.description && <p className="mt-3 line-clamp-2 text-sm text-mist-400">{c.description}</p>}
                    <p className="mt-3 text-xs font-semibold text-mist-500">{c.auditoriumCount} studio</p>
                  </div>
                </Link>
              );
            })}
          </div>
        )}
      </div>
    </div>
  );
}
