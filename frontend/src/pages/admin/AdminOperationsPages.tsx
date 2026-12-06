import { useMemo, useState, type FormEvent } from 'react';
import { Link } from 'react-router';
import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { ErrorState, FormatBadge, Skeleton, errorMessage } from '@/components/ui';
import { formatLongDate, formatRupiah, formatTime, localDateKey } from '@/lib/format';
import { StatusPill } from '@/pages/customer/BookingPages';
import { adminApi } from '@/services/adminApi';
import type { BookingStatus, Showtime, Ticket, ValidationResultCode } from '@/types/api';
import {
  ConfirmButton,
  Drawer,
  Field,
  FormError,
  PageHeader,
  Select,
  Table,
  TextArea,
  TextInput,
  adminButton,
  apiErrors,
  isoToWibInput,
  wibInputToIso,
} from './adminUi';

function useAdminCinemas() {
  return useQuery({ queryKey: ['admin', 'cinemas'], queryFn: ({ signal }) => adminApi.cinemas(signal) });
}

// ---------- Jadwal tayang ----------

function ShowtimeForm({ showtime, onSaved }: { showtime: Showtime | null; onSaved: () => void }) {
  const cinemas = useAdminCinemas();
  const movies = useQuery({
    queryKey: ['admin', 'movies', 'schedulable'],
    queryFn: async ({ signal }) => {
      const [now, soon] = await Promise.all([
        adminApi.movies({ status: 'NOW_SHOWING' }, signal),
        adminApi.movies({ status: 'COMING_SOON' }, signal),
      ]);
      return [...now.movies, ...soon.movies];
    },
  });
  const [cinemaId, setCinemaId] = useState<number | ''>(showtime?.cinema.id ?? '');
  const cinema = useQuery({
    queryKey: ['admin', 'cinema', cinemaId],
    queryFn: ({ signal }) => adminApi.cinema(cinemaId as number, signal),
    enabled: cinemaId !== '',
  });
  const [movieId, setMovieId] = useState<number | ''>(showtime?.movieId ?? '');
  const [auditoriumId, setAuditoriumId] = useState<number | ''>(showtime?.auditoriumId ?? '');
  const [startsAt, setStartsAt] = useState(showtime ? isoToWibInput(showtime.startsAt) : '');
  const [basePrice, setBasePrice] = useState(showtime ? String(Number(showtime.basePrice)) : '45000');
  const [errors, setErrors] = useState<{ form: string | null; fields: Record<string, string> }>({ form: null, fields: {} });

  const save = useMutation({
    mutationFn: () => {
      const body = { movieId: Number(movieId), startsAt: wibInputToIso(startsAt), basePrice };
      return showtime
        ? adminApi.updateShowtime(showtime.id, body)
        : adminApi.createShowtime({ ...body, auditoriumId: Number(auditoriumId) });
    },
    onSuccess: onSaved,
    onError: (err) => setErrors(apiErrors(err)),
  });

  const submit = (e: FormEvent) => {
    e.preventDefault();
    const fields: Record<string, string> = {};
    if (!movieId) fields.movieId = 'Pilih film.';
    if (!showtime && !auditoriumId) fields.auditoriumId = 'Pilih studio.';
    if (!startsAt) fields.startsAt = 'Isi waktu mulai.';
    setErrors({ form: null, fields });
    if (Object.keys(fields).length === 0) save.mutate();
  };

  return (
    <form onSubmit={submit} className="space-y-4" noValidate>
      <FormError message={errors.form} />
      <Field label="Film" error={errors.fields.movieId}>
        <Select value={movieId} onChange={(e) => setMovieId(e.target.value ? Number(e.target.value) : '')}>
          <option value="">Pilih film…</option>
          {movies.data?.map((m) => (
            <option key={m.id} value={m.id}>
              {m.title} ({m.durationMinutes} mnt)
            </option>
          ))}
        </Select>
      </Field>
      {!showtime && (
        <div className="grid grid-cols-2 gap-3">
          <Field label="Bioskop">
            <Select
              value={cinemaId}
              onChange={(e) => {
                setCinemaId(e.target.value ? Number(e.target.value) : '');
                setAuditoriumId('');
              }}
            >
              <option value="">Pilih bioskop…</option>
              {cinemas.data?.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.name}
                </option>
              ))}
            </Select>
          </Field>
          <Field label="Studio" error={errors.fields.auditoriumId}>
            <Select value={auditoriumId} onChange={(e) => setAuditoriumId(e.target.value ? Number(e.target.value) : '')} disabled={!cinema.data}>
              <option value="">Pilih studio…</option>
              {cinema.data?.auditoriums
                .filter((a) => a.isActive)
                .map((a) => (
                  <option key={a.id} value={a.id}>
                    {a.name} · {a.format} · {a.capacity} kursi
                  </option>
                ))}
            </Select>
          </Field>
        </div>
      )}
      <div className="grid grid-cols-2 gap-3">
        <Field label="Mulai (WIB)" error={errors.fields.startsAt} hint="Selesai = mulai + 20 mnt iklan + durasi film.">
          <TextInput type="datetime-local" value={startsAt} onChange={(e) => setStartsAt(e.target.value)} />
        </Field>
        <Field label="Harga dasar (Rp)" error={errors.fields.basePrice} hint="Kategori Premium/VIP dikalikan pengali layout.">
          <TextInput type="number" min={0} step={500} value={basePrice} onChange={(e) => setBasePrice(e.target.value)} />
        </Field>
      </div>
      {showtime && (
        <p className="text-xs text-mist-500">
          Jika jadwal ini sudah punya pesanan, hanya harga yang boleh diubah.
        </p>
      )}
      <button type="submit" className={adminButton.primary} disabled={save.isPending}>
        {save.isPending ? 'Menyimpan…' : showtime ? 'Simpan perubahan' : 'Buat jadwal'}
      </button>
    </form>
  );
}

export function AdminShowtimesPage() {
  const qc = useQueryClient();
  const cinemas = useAdminCinemas();
  const [cinemaId, setCinemaId] = useState<number | undefined>();
  const [date, setDate] = useState(() => localDateKey(new Date()));
  const [status, setStatus] = useState('SCHEDULED');
  const [editing, setEditing] = useState<Showtime | 'new' | null>(null);
  const [error, setError] = useState<string | null>(null);
  const list = useQuery({
    queryKey: ['admin', 'showtimes', cinemaId, date, status],
    queryFn: ({ signal }) => adminApi.showtimes({ cinemaId, date, status }, signal),
    placeholderData: keepPreviousData,
  });
  const refresh = () => {
    void qc.invalidateQueries({ queryKey: ['admin', 'showtimes'] });
    void qc.invalidateQueries({ queryKey: ['showtimes'] });
  };
  const cancel = useMutation({
    mutationFn: (id: number) => adminApi.cancelShowtime(id),
    onSuccess: refresh,
    onError: (err) => setError(errorMessage(err)),
  });

  return (
    <div>
      <PageHeader
        title="Jadwal Tayang"
        description="Sistem menolak jadwal yang bertumpuk di studio yang sama (termasuk jeda bersih-bersih 15 menit)."
        action={
          <button type="button" className={adminButton.primary} onClick={() => setEditing('new')}>
            + Jadwal baru
          </button>
        }
      />
      <div className="mb-4 flex flex-wrap gap-2">
        <TextInput type="date" value={date} onChange={(e) => setDate(e.target.value)} className="!w-44" aria-label="Tanggal (WIB)" />
        <Select value={cinemaId ?? ''} onChange={(e) => setCinemaId(e.target.value ? Number(e.target.value) : undefined)} className="!w-56" aria-label="Bioskop">
          <option value="">Semua bioskop</option>
          {cinemas.data?.map((c) => (
            <option key={c.id} value={c.id}>
              {c.name}
            </option>
          ))}
        </Select>
        <Select value={status} onChange={(e) => setStatus(e.target.value)} className="!w-44" aria-label="Status">
          <option value="SCHEDULED">Terjadwal</option>
          <option value="CANCELLED">Dibatalkan</option>
          <option value="COMPLETED">Selesai</option>
        </Select>
      </div>
      <FormError message={error} />
      {list.isError ? (
        <ErrorState error={list.error} onRetry={() => void list.refetch()} />
      ) : !list.data ? (
        <Skeleton className="h-64" />
      ) : (
        <>
          <p className="mb-2 text-sm text-mist-400">{formatLongDate(date)}</p>
          <Table head={['Jam (WIB)', 'Film', 'Bioskop · Studio', 'Harga dasar', 'Terisi', '']} empty={list.data.length === 0}>
            {list.data.map((s) => (
              <tr key={s.id} className="text-mist-300">
                <td className="whitespace-nowrap px-3 py-2 font-semibold text-mist-200">
                  {formatTime(s.startsAt)}–{formatTime(s.endsAt)}
                </td>
                <td className="px-3 py-2">{s.movie.title}</td>
                <td className="px-3 py-2">
                  {s.cinema.name} · {s.auditorium.name} <FormatBadge format={s.auditorium.format} />
                </td>
                <td className="px-3 py-2">{formatRupiah(s.basePrice)}</td>
                <td className="px-3 py-2">
                  {s.totalSeats - s.availableSeats}/{s.totalSeats}
                </td>
                <td className="whitespace-nowrap px-3 py-2 text-right">
                  <Link to={`/showtimes/${s.id}`} className={adminButton.link}>
                    Lihat
                  </Link>
                  {s.status === 'SCHEDULED' && (
                    <>
                      <button type="button" className={adminButton.link} onClick={() => setEditing(s)}>
                        Ubah
                      </button>
                      <ConfirmButton label="Batalkan" confirmLabel="Batalkan + refund?" onConfirm={() => cancel.mutate(s.id)} />
                    </>
                  )}
                </td>
              </tr>
            ))}
          </Table>
        </>
      )}
      <Drawer title={editing === 'new' ? 'Jadwal baru' : 'Ubah jadwal'} open={editing !== null} onClose={() => setEditing(null)}>
        {editing !== null && (
          <ShowtimeForm
            key={editing === 'new' ? 'new' : editing.id}
            showtime={editing === 'new' ? null : editing}
            onSaved={() => {
              setEditing(null);
              refresh();
            }}
          />
        )}
      </Drawer>
    </div>
  );
}

// ---------- Pemesanan ----------

export function AdminBookingsPage() {
  const qc = useQueryClient();
  const cinemas = useAdminCinemas();
  const [status, setStatus] = useState<BookingStatus | ''>('');
  const [cinemaId, setCinemaId] = useState<number | undefined>();
  const [q, setQ] = useState('');
  const [page, setPage] = useState(1);
  const [error, setError] = useState<string | null>(null);
  const list = useQuery({
    queryKey: ['admin', 'bookings', status, cinemaId, q, page],
    queryFn: ({ signal }) => adminApi.bookings({ status: status || undefined, cinemaId, q: q.trim() || undefined, page }, signal),
    placeholderData: keepPreviousData,
  });
  const cancel = useMutation({
    mutationFn: (id: number) => adminApi.cancelBooking(id),
    onSuccess: () => void qc.invalidateQueries({ queryKey: ['admin', 'bookings'] }),
    onError: (err) => setError(errorMessage(err)),
  });
  const pages = Math.max(1, Math.ceil((list.data?.meta.total ?? 0) / 20));

  return (
    <div>
      <PageHeader title="Pemesanan" description="Cari berdasarkan kode pesanan atau email pemesan. Membatalkan pesanan lunas akan membatalkan tiketnya." />
      <div className="mb-4 flex flex-wrap gap-2">
        <TextInput placeholder="Kode pesanan / email" value={q} onChange={(e) => (setQ(e.target.value), setPage(1))} className="!w-64" aria-label="Cari" />
        <Select value={status} onChange={(e) => (setStatus(e.target.value as BookingStatus | ''), setPage(1))} className="!w-48" aria-label="Status">
          <option value="">Semua status</option>
          <option value="CONFIRMED">Lunas</option>
          <option value="HELD">Menunggu bayar</option>
          <option value="CANCELLED">Dibatalkan</option>
          <option value="EXPIRED">Kedaluwarsa</option>
        </Select>
        <Select value={cinemaId ?? ''} onChange={(e) => (setCinemaId(e.target.value ? Number(e.target.value) : undefined), setPage(1))} className="!w-56" aria-label="Bioskop">
          <option value="">Semua bioskop</option>
          {cinemas.data?.map((c) => (
            <option key={c.id} value={c.id}>
              {c.name}
            </option>
          ))}
        </Select>
      </div>
      <FormError message={error} />
      {list.isError ? (
        <ErrorState error={list.error} onRetry={() => void list.refetch()} />
      ) : !list.data ? (
        <Skeleton className="h-64" />
      ) : (
        <Table head={['Kode', 'Film · Jadwal', 'Kursi', 'Total', 'Status', 'Dibuat', '']} empty={list.data.bookings.length === 0}>
          {list.data.bookings.map((b) => (
            <tr key={b.id} className="text-mist-300">
              <td className="px-3 py-2 font-mono text-xs font-semibold text-mist-200">{b.bookingCode}</td>
              <td className="px-3 py-2">
                <p className="text-mist-200">{b.showtime.movie.title}</p>
                <p className="text-xs text-mist-500">
                  {b.showtime.cinema.name} · {localDateKey(b.showtime.startsAt)} {formatTime(b.showtime.startsAt)}
                </p>
              </td>
              <td className="px-3 py-2 text-xs">{b.seats.map((s) => s.label).join(', ')}</td>
              <td className="px-3 py-2">{formatRupiah(b.totalAmount)}</td>
              <td className="px-3 py-2">
                <StatusPill status={b.status} />
              </td>
              <td className="px-3 py-2 text-xs">
                {localDateKey(b.createdAt)} {formatTime(b.createdAt)}
              </td>
              <td className="px-3 py-2 text-right">
                {(b.status === 'HELD' || b.status === 'CONFIRMED') && (
                  <ConfirmButton label="Batalkan" confirmLabel="Yakin batalkan?" onConfirm={() => cancel.mutate(b.id)} />
                )}
              </td>
            </tr>
          ))}
        </Table>
      )}
      {pages > 1 && (
        <div className="mt-4 flex items-center gap-3 text-sm">
          <button type="button" className={adminButton.secondary} disabled={page <= 1} onClick={() => setPage((p) => p - 1)}>
            ‹
          </button>
          <span className="text-mist-400">
            {page}/{pages}
          </span>
          <button type="button" className={adminButton.secondary} disabled={page >= pages} onClick={() => setPage((p) => p + 1)}>
            ›
          </button>
        </div>
      )}
    </div>
  );
}

// ---------- Validasi tiket ----------

const RESULT_TEXT: Record<ValidationResultCode, { title: string; tone: string }> = {
  ACCEPTED: { title: 'Diterima — silakan masuk', tone: 'border-seat-available bg-seat-available/10 text-seat-available' },
  VALID: { title: 'Tiket sah (belum di-check-in)', tone: 'border-seat-available bg-seat-available/10 text-seat-available' },
  REJECTED_USED: { title: 'Ditolak — tiket sudah dipakai', tone: 'border-brand-500 bg-brand-500/10 text-brand-400' },
  REJECTED_VOID: { title: 'Ditolak — tiket dibatalkan', tone: 'border-brand-500 bg-brand-500/10 text-brand-400' },
  REJECTED_NOT_TODAY: { title: 'Ditolak — bukan jadwal hari ini', tone: 'border-gold-400 bg-gold-400/10 text-gold-400' },
  REJECTED_INVALID: { title: 'Ditolak — QR tidak sah / dipalsukan', tone: 'border-brand-500 bg-brand-500/10 text-brand-400' },
};

export function AdminTicketsPage() {
  const [payload, setPayload] = useState('');
  const [commit, setCommit] = useState(true);
  const [result, setResult] = useState<{ result: ValidationResultCode; ticket: Ticket | null } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const validate = useMutation({
    mutationFn: () => adminApi.validateTicket(payload.trim(), commit),
    onSuccess: (r) => {
      setResult(r);
      setPayload('');
    },
    onError: (err) => setError(errorMessage(err)),
  });
  const tone = useMemo(() => (result ? RESULT_TEXT[result.result] : null), [result]);

  return (
    <div className="max-w-2xl">
      <PageHeader
        title="Validasi Tiket"
        description="Tempel isi QR (dari pemindai) untuk check-in. Tanda tangan HMAC diperiksa di server, dan setiap percobaan dicatat."
      />
      <form
        onSubmit={(e) => {
          e.preventDefault();
          setError(null);
          validate.mutate();
        }}
        className="space-y-3"
      >
        <Field label="Isi QR">
          <TextArea value={payload} onChange={(e) => setPayload(e.target.value)} placeholder="KODETIKET.tanda-tangan" className="font-mono" />
        </Field>
        <label className="flex items-center gap-2 text-sm text-mist-300">
          <input type="checkbox" checked={commit} onChange={(e) => setCommit(e.target.checked)} className="accent-brand-500" />
          Check-in (tandai tiket sudah dipakai). Matikan untuk verifikasi saja.
        </label>
        <button type="submit" className={adminButton.primary} disabled={!payload.trim() || validate.isPending}>
          {validate.isPending ? 'Memeriksa…' : 'Periksa tiket'}
        </button>
      </form>
      <div className="mt-4">
        <FormError message={error} />
      </div>
      {result && tone && (
        <div className={`mt-6 rounded-lg border p-5 ${tone.tone}`} role="status">
          <p className="text-lg font-bold">{tone.title}</p>
          {result.ticket && (
            <dl className="mt-3 grid grid-cols-2 gap-2 text-sm text-mist-200">
              <dt className="text-mist-400">Film</dt>
              <dd>{result.ticket.showtime.movie.title}</dd>
              <dt className="text-mist-400">Jadwal</dt>
              <dd>
                {formatLongDate(localDateKey(result.ticket.showtime.startsAt))}, {formatTime(result.ticket.showtime.startsAt)} WIB
              </dd>
              <dt className="text-mist-400">Bioskop · Studio</dt>
              <dd>
                {result.ticket.showtime.cinema.name} · {result.ticket.showtime.auditorium.name}
              </dd>
              <dt className="text-mist-400">Kursi</dt>
              <dd className="text-xl font-black">{result.ticket.seat.label}</dd>
              <dt className="text-mist-400">Kode tiket / pesanan</dt>
              <dd className="font-mono text-xs">
                {result.ticket.ticketCode} / {result.ticket.bookingCode}
              </dd>
            </dl>
          )}
        </div>
      )}
    </div>
  );
}
