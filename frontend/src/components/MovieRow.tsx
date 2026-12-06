import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react';
import { Link } from 'react-router';
import { ChevronLeftIcon, ChevronRightIcon } from './icons';
import { TILE_WIDTH } from './MovieCards';
import { Skeleton } from './ui';

interface MovieRowProps {
  title: string;
  /** Tautan "Lihat semua" opsional. */
  href?: string;
  loading?: boolean;
  children: ReactNode;
}

/** Baris carousel horizontal dengan tombol geser kiri/kanan (seperti layanan streaming). */
export function MovieRow({ title, href, loading, children }: MovieRowProps) {
  const track = useRef<HTMLDivElement>(null);
  const [canLeft, setCanLeft] = useState(false);
  const [canRight, setCanRight] = useState(false);

  const update = useCallback(() => {
    const el = track.current;
    if (!el) return;
    setCanLeft(el.scrollLeft > 4);
    setCanRight(el.scrollLeft + el.clientWidth < el.scrollWidth - 4);
  }, []);

  useEffect(() => {
    update();
    const el = track.current;
    if (!el) return;
    const ro = new ResizeObserver(update);
    ro.observe(el);
    return () => ro.disconnect();
  }, [update, children]);

  const scroll = (dir: -1 | 1) => {
    const el = track.current;
    if (el) el.scrollBy({ left: dir * el.clientWidth * 0.9, behavior: 'smooth' });
  };

  return (
    <section className="group/row relative" aria-label={title}>
      <div className="mb-2 flex items-baseline gap-3 px-4 sm:px-12">
        <h2 className="text-base font-bold text-mist-200 sm:text-xl">{title}</h2>
        {href && (
          <Link
            to={href}
            className="text-xs font-semibold text-gold-400 opacity-0 transition group-hover/row:opacity-100 focus-visible:opacity-100"
          >
            Lihat semua ›
          </Link>
        )}
      </div>
      <div className="relative">
        <div
          ref={track}
          onScroll={update}
          className="scrollbar-none flex snap-x snap-mandatory gap-4 overflow-x-auto scroll-px-4 px-4 py-4 sm:scroll-px-12 sm:px-12"
        >
          {loading
            ? Array.from({ length: 6 }, (_, i) => (
                <Skeleton key={i} className={`aspect-[2/3] shrink-0 ${TILE_WIDTH}`} />
              ))
            : children}
        </div>
        {canLeft && (
          <button
            type="button"
            onClick={() => scroll(-1)}
            aria-label={`Geser ${title} ke kiri`}
            className="absolute left-2 top-[38%] z-20 hidden h-11 w-11 -translate-y-1/2 items-center justify-center rounded-full bg-black/75 text-white opacity-0 shadow-lg ring-1 ring-white/20 transition hover:bg-black group-hover/row:opacity-100 focus-visible:opacity-100 sm:flex"
          >
            <ChevronLeftIcon size={24} />
          </button>
        )}
        {canRight && (
          <button
            type="button"
            onClick={() => scroll(1)}
            aria-label={`Geser ${title} ke kanan`}
            className="absolute right-2 top-[38%] z-20 hidden h-11 w-11 -translate-y-1/2 items-center justify-center rounded-full bg-black/75 text-white opacity-0 shadow-lg ring-1 ring-white/20 transition hover:bg-black group-hover/row:opacity-100 focus-visible:opacity-100 sm:flex"
          >
            <ChevronRightIcon size={24} />
          </button>
        )}
      </div>
    </section>
  );
}
