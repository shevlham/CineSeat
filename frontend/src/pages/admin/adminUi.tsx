/** Komponen form & tabel sederhana untuk area admin. */

import { useEffect, useRef, useState, type InputHTMLAttributes, type ReactNode, type SelectHTMLAttributes, type TextareaHTMLAttributes } from 'react';
import { ApiError } from '@/services/api';

export const inputClass =
  'w-full rounded border border-white/15 bg-ink-900 px-3 py-2 text-sm text-mist-200 placeholder:text-mist-500 focus:border-mist-400 focus:outline-none disabled:opacity-50';

export function Field({ label, error, children, hint }: { label: string; error?: string; hint?: string; children: ReactNode }) {
  return (
    <label className="block space-y-1">
      <span className="text-xs font-semibold uppercase tracking-wide text-mist-400">{label}</span>
      {children}
      {hint && !error && <span className="block text-xs text-mist-500">{hint}</span>}
      {error && <span className="block text-xs text-brand-400">{error}</span>}
    </label>
  );
}

export function TextInput(props: InputHTMLAttributes<HTMLInputElement>) {
  return <input {...props} className={`${inputClass} ${props.className ?? ''}`} />;
}

export function TextArea(props: TextareaHTMLAttributes<HTMLTextAreaElement>) {
  return <textarea {...props} className={`${inputClass} min-h-24 ${props.className ?? ''}`} />;
}

export function Select(props: SelectHTMLAttributes<HTMLSelectElement>) {
  return <select {...props} className={`${inputClass} ${props.className ?? ''}`} />;
}

/** Ubah error API menjadi pesan per field (`details`) + pesan umum. */
export function apiErrors(err: unknown): { form: string | null; fields: Record<string, string> } {
  if (err instanceof ApiError) {
    const fields: Record<string, string> = {};
    for (const [k, v] of Object.entries(err.fieldErrors())) fields[k] = v.join(' ');
    return { form: Object.keys(fields).length ? 'Periksa kembali isian yang ditandai.' : err.message, fields };
  }
  return { form: 'Terjadi kesalahan.', fields: {} };
}

export function FormError({ message }: { message: string | null }) {
  if (!message) return null;
  return (
    <p className="rounded bg-brand-500/15 px-3 py-2 text-sm text-brand-400" role="alert">
      {message}
    </p>
  );
}

export function PageHeader({ title, description, action }: { title: string; description?: string; action?: ReactNode }) {
  return (
    <div className="mb-6 flex flex-wrap items-end justify-between gap-4">
      <div>
        <h1 className="text-2xl font-bold text-white">{title}</h1>
        {description && <p className="mt-1 text-sm text-mist-400">{description}</p>}
      </div>
      {action}
    </div>
  );
}

/** Panel samping untuk form tambah/ubah. */
export function Drawer({
  title,
  open,
  onClose,
  children,
  wide = false,
}: {
  title: string;
  open: boolean;
  onClose: () => void;
  children: ReactNode;
  wide?: boolean;
}) {
  const panel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => e.key === 'Escape' && onClose();
    document.addEventListener('keydown', onKey);
    panel.current?.querySelector<HTMLElement>('input, select, textarea')?.focus();
    return () => document.removeEventListener('keydown', onKey);
  }, [open, onClose]);
  if (!open) return null;
  return (
    <div className="fixed inset-0 z-50 flex justify-end">
      <button type="button" aria-label="Tutup" className="absolute inset-0 bg-black/60" onClick={onClose} />
      <div
        ref={panel}
        role="dialog"
        aria-modal="true"
        aria-label={title}
        className={`relative h-full w-full ${wide ? 'max-w-6xl' : 'max-w-xl'} overflow-y-auto border-l border-white/10 bg-ink-850 p-6 shadow-2xl`}
      >
        <div className="mb-5 flex items-center justify-between">
          <h2 className="text-lg font-bold text-white">{title}</h2>
          <button type="button" onClick={onClose} className="rounded px-2 py-1 text-mist-400 hover:bg-white/10" aria-label="Tutup panel">
            ✕
          </button>
        </div>
        {children}
      </div>
    </div>
  );
}

/** Tombol aksi berbahaya dengan konfirmasi dua langkah (tanpa dialog browser). */
export function ConfirmButton({
  label,
  confirmLabel = 'Yakin?',
  onConfirm,
  disabled,
}: {
  label: string;
  confirmLabel?: string;
  onConfirm: () => void;
  disabled?: boolean;
}) {
  const [armed, setArmed] = useState(false);
  useEffect(() => {
    if (!armed) return;
    const t = setTimeout(() => setArmed(false), 4000);
    return () => clearTimeout(t);
  }, [armed]);
  return (
    <button
      type="button"
      disabled={disabled}
      onClick={() => (armed ? (setArmed(false), onConfirm()) : setArmed(true))}
      className={`rounded px-2.5 py-1 text-xs font-semibold transition disabled:opacity-40 ${
        armed ? 'bg-brand-500 text-white' : 'text-brand-400 hover:bg-brand-500/15'
      }`}
    >
      {armed ? confirmLabel : label}
    </button>
  );
}

export function Table({ head, children, empty }: { head: string[]; children: ReactNode; empty?: boolean }) {
  return (
    <div className="overflow-x-auto rounded-lg border border-white/10">
      <table className="w-full min-w-[640px] text-left text-sm">
        <thead className="bg-white/5 text-xs uppercase tracking-wide text-mist-400">
          <tr>
            {head.map((h) => (
              <th key={h} scope="col" className="px-3 py-2.5 font-semibold">
                {h}
              </th>
            ))}
          </tr>
        </thead>
        <tbody className="divide-y divide-white/5">
          {children}
          {empty && (
            <tr>
              <td colSpan={head.length} className="px-3 py-8 text-center text-mist-500">
                Tidak ada data.
              </td>
            </tr>
          )}
        </tbody>
      </table>
    </div>
  );
}

export const adminButton = {
  primary: 'rounded bg-brand-500 px-4 py-2 text-sm font-semibold text-white hover:bg-brand-600 disabled:opacity-50',
  secondary: 'rounded border border-white/20 px-4 py-2 text-sm font-semibold text-mist-200 hover:bg-white/10 disabled:opacity-50',
  link: 'rounded px-2.5 py-1 text-xs font-semibold text-mist-300 hover:bg-white/10',
};

/** "2026-12-10T14:00" (WIB) ↔ ISO UTC untuk input datetime-local. */
export function wibInputToIso(value: string): string {
  return new Date(`${value}:00+07:00`).toISOString();
}

export function isoToWibInput(iso: string): string {
  const d = new Date(new Date(iso).getTime() + 7 * 3_600_000);
  return d.toISOString().slice(0, 16);
}
