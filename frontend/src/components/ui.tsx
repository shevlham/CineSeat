/** Komponen UI kecil yang dipakai bersama: badge, tombol, skeleton, status kosong/error. */

import type { ReactNode } from 'react';
import { Link } from 'react-router';
import { ApiError } from '@/services/api';
import type { AgeRating } from '@/types/api';

export function AgeBadge({ rating, className = '' }: { rating: AgeRating; className?: string }) {
  return (
    <span
      className={`inline-flex items-center border border-mist-500/70 px-1.5 py-px text-[11px] font-semibold leading-4 text-mist-300 ${className}`}
      title={`Klasifikasi usia ${rating}`}
    >
      {rating}
    </span>
  );
}

export function FormatBadge({ format }: { format: string }) {
  if (format === 'REGULAR') return null;
  return (
    <span className="rounded-sm bg-gold-400/15 px-1.5 py-px text-[10px] font-bold uppercase tracking-wider text-gold-400">
      {format}
    </span>
  );
}

const buttonBase =
  'inline-flex items-center justify-center gap-2 rounded-md font-semibold transition-colors disabled:cursor-not-allowed disabled:opacity-50';

export const buttonStyles = {
  primary: `${buttonBase} bg-mist-200 px-5 py-2.5 text-ink-950 hover:bg-mist-200/80`,
  secondary: `${buttonBase} bg-mist-500/40 px-5 py-2.5 text-white backdrop-blur hover:bg-mist-500/30`,
  brand: `${buttonBase} bg-brand-500 px-5 py-2.5 text-white hover:bg-brand-600`,
  ghost: `${buttonBase} px-3 py-2 text-mist-300 hover:bg-white/10`,
};

export function Skeleton({ className = '' }: { className?: string }) {
  return <div className={`animate-pulse rounded-md bg-ink-700/70 ${className}`} aria-hidden="true" />;
}

export function errorMessage(err: unknown): string {
  if (err instanceof ApiError) {
    if (err.code === 'NETWORK_ERROR') return 'Tidak dapat terhubung ke server. Pastikan backend berjalan.';
    if (err.code === 'NOT_FOUND') return 'Data yang dicari tidak ditemukan.';
    return err.message;
  }
  return 'Terjadi kesalahan yang tidak terduga.';
}

export function ErrorState({ error, onRetry }: { error: unknown; onRetry?: () => void }) {
  return (
    <div className="flex flex-col items-center gap-3 rounded-lg border border-ink-700 bg-ink-850 px-6 py-10 text-center" role="alert">
      <p className="text-sm text-mist-400">{errorMessage(error)}</p>
      {onRetry && (
        <button type="button" onClick={onRetry} className={buttonStyles.secondary}>
          Coba lagi
        </button>
      )}
    </div>
  );
}

export function EmptyState({ title, children }: { title: string; children?: ReactNode }) {
  return (
    <div className="rounded-lg border border-dashed border-ink-600 px-6 py-10 text-center">
      <p className="font-semibold text-mist-300">{title}</p>
      {children && <div className="mt-2 text-sm text-mist-400">{children}</div>}
    </div>
  );
}

export function PageNotFound({ message = 'Halaman yang kamu cari tidak tersedia.' }: { message?: string }) {
  return (
    <section className="mx-auto flex min-h-[60vh] max-w-xl flex-col items-center justify-center px-4 pt-24 text-center">
      <p className="font-display text-8xl tracking-wide text-brand-500">404</p>
      <p className="mt-2 text-mist-400">{message}</p>
      <Link to="/" className={`${buttonStyles.primary} mt-8`}>
        Kembali ke Beranda
      </Link>
    </section>
  );
}

export function SectionTitle({ children, action }: { children: ReactNode; action?: ReactNode }) {
  return (
    <div className="mb-3 flex items-end justify-between gap-4">
      <h2 className="text-lg font-bold text-mist-200 sm:text-xl">{children}</h2>
      {action}
    </div>
  );
}
