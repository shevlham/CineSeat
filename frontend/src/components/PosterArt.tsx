import { memo, useId, useState } from 'react';
import { posterPalette } from '@/lib/poster';

interface PosterArtProps {
  slug: string;
  title: string;
  genres?: readonly { slug: string }[];
  /** Gambar asli dari admin; jika gagal dimuat, kembali ke artwork. */
  imageUrl?: string | null;
  /** `poster` = 2:3, `backdrop` = 16:9. */
  variant?: 'poster' | 'backdrop';
  /** Tampilkan judul di atas artwork (hanya untuk artwork, bukan gambar asli). */
  showTitle?: boolean;
  className?: string;
}

/**
 * Artwork film. Film tanpa poster asli mendapat artwork tipografis yang deterministik:
 * warna dari genre + slug, cahaya, dan motif dekoratif, lalu judul dalam huruf display.
 */
export const PosterArt = memo(function PosterArt({
  slug,
  title,
  genres = [],
  imageUrl,
  variant = 'poster',
  showTitle = true,
  className = '',
}: PosterArtProps) {
  const [failed, setFailed] = useState(false);
  const id = useId().replace(/:/g, '');
  const p = posterPalette(slug, genres.map((g) => g.slug));
  const [w, h] = variant === 'poster' ? [200, 300] : [400, 225];

  if (imageUrl && !failed) {
    return (
      <img
        src={imageUrl}
        alt={`Poster ${title}`}
        loading="lazy"
        onError={() => setFailed(true)}
        className={`h-full w-full object-cover ${className}`}
      />
    );
  }

  const cx = p.focusX * w;
  const cy = p.focusY * h;
  return (
    <div
      className={`relative h-full w-full overflow-hidden ${className}`}
      style={{ containerType: 'inline-size' }}
      role="img"
      aria-label={`Artwork ${title}`}
    >
      <svg viewBox={`0 0 ${w} ${h}`} preserveAspectRatio="xMidYMid slice" className="absolute inset-0 h-full w-full">
        <defs>
          <radialGradient id={`g${id}`} cx={p.focusX} cy={p.focusY} r="0.75">
            <stop offset="0" stopColor={p.glow} stopOpacity="0.95" />
            <stop offset="0.45" stopColor={p.glow} stopOpacity="0.25" />
            <stop offset="1" stopColor={p.base} stopOpacity="0" />
          </radialGradient>
          <linearGradient id={`a${id}`} gradientTransform={`rotate(${p.angle} 0.5 0.5)`}>
            <stop offset="0" stopColor={p.accent} stopOpacity="0.35" />
            <stop offset="0.6" stopColor={p.accent} stopOpacity="0" />
          </linearGradient>
          <linearGradient id={`f${id}`} x1="0" y1="0" x2="0" y2="1">
            <stop offset="0.45" stopColor="#000" stopOpacity="0" />
            <stop offset="1" stopColor="#000" stopOpacity="0.85" />
          </linearGradient>
        </defs>
        <rect width={w} height={h} fill={p.base} />
        <rect width={w} height={h} fill={`url(#a${id})`} />
        <rect width={w} height={h} fill={`url(#g${id})`} />
        <g stroke={p.accent} fill="none" opacity="0.35">
          {p.motif === 0 &&
            [0.18, 0.3, 0.44, 0.6].map((r) => <circle key={r} cx={cx} cy={cy} r={r * w} strokeWidth={1} />)}
          {p.motif === 1 &&
            [0, 1, 2, 3, 4].map((i) => (
              <path key={i} d={`M${cx} ${cy} L${(i / 4) * w * 1.4 - w * 0.2} ${h}`} strokeWidth={0.8} />
            ))}
          {p.motif === 2 &&
            [0.55, 0.65, 0.75, 0.85, 0.95].map((y) => (
              <path key={y} d={`M0 ${y * h} Q${w / 2} ${y * h - h * 0.08} ${w} ${y * h}`} strokeWidth={0.8} />
            ))}
          {p.motif === 3 && (
            <>
              <circle cx={cx} cy={cy} r={w * 0.22} fill={p.glow} fillOpacity="0.25" stroke="none" />
              <path d={`M0 ${h * 0.68} H${w}`} strokeWidth={1.2} />
            </>
          )}
        </g>
        <rect width={w} height={h} fill={`url(#f${id})`} />
      </svg>
      {showTitle && (
        <div className="absolute inset-x-0 bottom-0 p-[8%]">
          <p
            className={`font-display leading-[0.9] tracking-wide text-white drop-shadow-[0_2px_8px_rgba(0,0,0,0.6)] ${
              variant === 'poster' ? 'text-[clamp(1.1rem,9cqw,2.6rem)]' : 'text-[clamp(1rem,7cqw,2.2rem)]'
            }`}
          >
            {title}
          </p>
        </div>
      )}
    </div>
  );
});
