import { useState, type FormEvent } from 'react';
import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { ErrorState, Skeleton, errorMessage } from '@/components/ui';
import { useGenres } from '@/features/queries';
import { formatDuration } from '@/lib/format';
import { adminApi, type MovieInput } from '@/services/adminApi';
import type { Genre, Movie } from '@/types/api';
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
} from './adminUi';

const STATUS_LABEL: Record<string, string> = {
  NOW_SHOWING: 'Sedang tayang',
  COMING_SOON: 'Segera tayang',
  ENDED: 'Selesai',
};

function emptyMovie(): MovieInput {
  return {
    title: '',
    synopsis: '',
    durationMinutes: 100,
    ageRating: '13+',
    releaseDate: new Date().toISOString().slice(0, 10),
    status: 'COMING_SOON',
    director: '',
    castMembers: '',
    language: 'Indonesia',
    posterUrl: '',
    backdropUrl: '',
    trailerUrl: '',
    genreIds: [],
  };
}

function toInput(m: Movie): MovieInput {
  return {
    title: m.title,
    synopsis: m.synopsis,
    durationMinutes: m.durationMinutes,
    ageRating: m.ageRating,
    releaseDate: m.releaseDate,
    status: m.status,
    director: m.director ?? '',
    castMembers: m.castMembers ?? '',
    language: m.language ?? '',
    posterUrl: m.posterUrl ?? '',
    backdropUrl: m.backdropUrl ?? '',
    trailerUrl: m.trailerUrl ?? '',
    genreIds: m.genres.map((g) => g.id),
  };
}

function MovieForm({ initial, genres, onSaved, editingId }: { initial: MovieInput; genres: Genre[]; onSaved: () => void; editingId: number | null }) {
  const [form, setForm] = useState(initial);
  const [errors, setErrors] = useState<{ form: string | null; fields: Record<string, string> }>({ form: null, fields: {} });
  const save = useMutation({
    mutationFn: () => (editingId ? adminApi.updateMovie(editingId, form) : adminApi.createMovie(form)),
    onSuccess: onSaved,
    onError: (err) => setErrors(apiErrors(err)),
  });
  const set = <K extends keyof MovieInput>(key: K, value: MovieInput[K]) => setForm((f) => ({ ...f, [key]: value }));
  const submit = (e: FormEvent) => {
    e.preventDefault();
    setErrors({ form: null, fields: {} });
    save.mutate();
  };
  const fe = errors.fields;

  return (
    <form onSubmit={submit} className="space-y-4" noValidate>
      <FormError message={errors.form} />
      <Field label="Judul" error={fe.title}>
        <TextInput value={form.title} onChange={(e) => set('title', e.target.value)} required />
      </Field>
      <Field label="Sinopsis" error={fe.synopsis}>
        <TextArea value={form.synopsis} onChange={(e) => set('synopsis', e.target.value)} required />
      </Field>
      <div className="grid grid-cols-2 gap-3">
        <Field label="Durasi (menit)" error={fe.durationMinutes}>
          <TextInput type="number" min={1} max={600} value={form.durationMinutes} onChange={(e) => set('durationMinutes', Number(e.target.value))} />
        </Field>
        <Field label="Klasifikasi usia" error={fe.ageRating}>
          <Select value={form.ageRating} onChange={(e) => set('ageRating', e.target.value)}>
            {['SU', '13+', '17+', '21+'].map((r) => (
              <option key={r}>{r}</option>
            ))}
          </Select>
        </Field>
        <Field label="Tanggal rilis" error={fe.releaseDate}>
          <TextInput type="date" value={form.releaseDate} onChange={(e) => set('releaseDate', e.target.value)} />
        </Field>
        <Field label="Status" error={fe.status}>
          <Select value={form.status} onChange={(e) => set('status', e.target.value)}>
            {Object.entries(STATUS_LABEL).map(([v, l]) => (
              <option key={v} value={v}>
                {l}
              </option>
            ))}
          </Select>
        </Field>
      </div>
      <Field label="Genre" error={fe.genreIds}>
        <div className="flex flex-wrap gap-2">
          {genres.map((g) => {
            const on = form.genreIds.includes(g.id);
            return (
              <button
                key={g.id}
                type="button"
                aria-pressed={on}
                onClick={() => set('genreIds', on ? form.genreIds.filter((x) => x !== g.id) : [...form.genreIds, g.id])}
                className={`rounded-full border px-3 py-1 text-xs ${on ? 'border-white bg-white/10 text-white' : 'border-white/20 text-mist-400'}`}
              >
                {g.name}
              </button>
            );
          })}
        </div>
      </Field>
      <div className="grid grid-cols-2 gap-3">
        <Field label="Sutradara" error={fe.director}>
          <TextInput value={form.director} onChange={(e) => set('director', e.target.value)} />
        </Field>
        <Field label="Bahasa" error={fe.language}>
          <TextInput value={form.language} onChange={(e) => set('language', e.target.value)} />
        </Field>
      </div>
      <Field label="Pemeran" error={fe.castMembers}>
        <TextInput value={form.castMembers} onChange={(e) => set('castMembers', e.target.value)} />
      </Field>
      <Field label="URL poster (2:3)" error={fe.posterUrl} hint="Kosongkan untuk memakai artwork otomatis.">
        <TextInput type="url" value={form.posterUrl} onChange={(e) => set('posterUrl', e.target.value)} placeholder="https://…" />
      </Field>
      <Field label="URL backdrop (16:9)" error={fe.backdropUrl}>
        <TextInput type="url" value={form.backdropUrl} onChange={(e) => set('backdropUrl', e.target.value)} placeholder="https://…" />
      </Field>
      <Field label="URL trailer" error={fe.trailerUrl}>
        <TextInput type="url" value={form.trailerUrl} onChange={(e) => set('trailerUrl', e.target.value)} placeholder="https://…" />
      </Field>
      <button type="submit" disabled={save.isPending} className={adminButton.primary}>
        {save.isPending ? 'Menyimpan…' : editingId ? 'Simpan perubahan' : 'Tambah film'}
      </button>
    </form>
  );
}

export function AdminMoviesPage() {
  const qc = useQueryClient();
  const [q, setQ] = useState('');
  const [status, setStatus] = useState('');
  const [page, setPage] = useState(1);
  const [editing, setEditing] = useState<Movie | 'new' | null>(null);
  const [error, setError] = useState<string | null>(null);
  const genres = useGenres();
  const movies = useQuery({
    queryKey: ['admin', 'movies', q, status, page],
    queryFn: ({ signal }) => adminApi.movies({ q: q || undefined, status: status || undefined, page }, signal),
    placeholderData: keepPreviousData,
  });
  const remove = useMutation({
    mutationFn: (id: number) => adminApi.deleteMovie(id),
    onSuccess: () => void qc.invalidateQueries({ queryKey: ['admin', 'movies'] }),
    onError: (err) => setError(errorMessage(err)),
  });
  const pages = Math.max(1, Math.ceil((movies.data?.meta.total ?? 0) / 20));

  return (
    <div>
      <PageHeader
        title="Film"
        description="Kelola katalog film. Film yang sudah punya jadwal tidak bisa dihapus; ubah statusnya menjadi Selesai."
        action={
          <button type="button" className={adminButton.primary} onClick={() => setEditing('new')}>
            + Tambah film
          </button>
        }
      />
      <div className="mb-4 flex flex-wrap gap-2">
        <TextInput placeholder="Cari judul…" value={q} onChange={(e) => (setQ(e.target.value), setPage(1))} className="!w-64" aria-label="Cari judul" />
        <Select value={status} onChange={(e) => (setStatus(e.target.value), setPage(1))} className="!w-48" aria-label="Filter status">
          <option value="">Semua status</option>
          {Object.entries(STATUS_LABEL).map(([v, l]) => (
            <option key={v} value={v}>
              {l}
            </option>
          ))}
        </Select>
      </div>
      <FormError message={error} />
      {movies.isError ? (
        <ErrorState error={movies.error} onRetry={() => void movies.refetch()} />
      ) : !movies.data ? (
        <Skeleton className="h-64" />
      ) : (
        <Table head={['Judul', 'Status', 'Durasi', 'Rating', 'Genre', '']} empty={movies.data.movies.length === 0}>
          {movies.data.movies.map((m) => (
            <tr key={m.id} className="text-mist-300">
              <td className="px-3 py-2 font-semibold text-mist-200">{m.title}</td>
              <td className="px-3 py-2">{STATUS_LABEL[m.status]}</td>
              <td className="px-3 py-2">{formatDuration(m.durationMinutes)}</td>
              <td className="px-3 py-2">{m.ageRating}</td>
              <td className="px-3 py-2 text-xs">{m.genres.map((g) => g.name).join(', ')}</td>
              <td className="whitespace-nowrap px-3 py-2 text-right">
                <button type="button" className={adminButton.link} onClick={() => setEditing(m)}>
                  Ubah
                </button>
                <ConfirmButton label="Hapus" confirmLabel="Hapus?" onConfirm={() => remove.mutate(m.id)} />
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

      <Drawer title={editing === 'new' ? 'Tambah film' : `Ubah: ${editing?.title ?? ''}`} open={editing !== null} onClose={() => setEditing(null)}>
        {editing !== null && genres.data && (
          <MovieForm
            key={editing === 'new' ? 'new' : editing.id}
            initial={editing === 'new' ? emptyMovie() : toInput(editing)}
            editingId={editing === 'new' ? null : editing.id}
            genres={genres.data}
            onSaved={() => {
              setEditing(null);
              void qc.invalidateQueries({ queryKey: ['admin', 'movies'] });
              void qc.invalidateQueries({ queryKey: ['movies'] });
            }}
          />
        )}
      </Drawer>
    </div>
  );
}

export function AdminGenresPage() {
  const qc = useQueryClient();
  const genres = useGenres();
  const [name, setName] = useState('');
  const [editing, setEditing] = useState<{ id: number; name: string } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const refresh = () => void qc.invalidateQueries({ queryKey: ['genres'] });
  const onError = (err: unknown) => {
    const e = apiErrors(err);
    setError(e.fields.name ?? e.form);
  };
  const create = useMutation({
    mutationFn: () => adminApi.createGenre(name),
    onSuccess: () => (setName(''), setError(null), refresh()),
    onError,
  });
  const rename = useMutation({
    mutationFn: (g: { id: number; name: string }) => adminApi.updateGenre(g.id, g.name),
    onSuccess: () => (setEditing(null), setError(null), refresh()),
    onError,
  });
  const remove = useMutation({ mutationFn: (id: number) => adminApi.deleteGenre(id), onSuccess: refresh, onError });

  return (
    <div className="max-w-2xl">
      <PageHeader title="Genre" description="Genre yang masih dipakai film tidak bisa dihapus." />
      <form
        onSubmit={(e) => {
          e.preventDefault();
          create.mutate();
        }}
        className="mb-4 flex gap-2"
      >
        <TextInput placeholder="Nama genre baru" value={name} onChange={(e) => setName(e.target.value)} aria-label="Nama genre baru" />
        <button type="submit" className={adminButton.primary} disabled={!name.trim() || create.isPending}>
          Tambah
        </button>
      </form>
      <FormError message={error} />
      <div className="mt-3">
        <Table head={['Nama', 'Slug', '']} empty={genres.data?.length === 0}>
          {genres.data?.map((g) => (
            <tr key={g.id} className="text-mist-300">
              <td className="px-3 py-2">
                {editing?.id === g.id ? (
                  <form
                    onSubmit={(e) => {
                      e.preventDefault();
                      rename.mutate(editing);
                    }}
                    className="flex gap-2"
                  >
                    <TextInput value={editing.name} onChange={(e) => setEditing({ id: g.id, name: e.target.value })} aria-label="Nama genre" autoFocus />
                    <button type="submit" className={adminButton.link}>
                      Simpan
                    </button>
                  </form>
                ) : (
                  <span className="font-semibold text-mist-200">{g.name}</span>
                )}
              </td>
              <td className="px-3 py-2 font-mono text-xs">{g.slug}</td>
              <td className="whitespace-nowrap px-3 py-2 text-right">
                <button type="button" className={adminButton.link} onClick={() => setEditing({ id: g.id, name: g.name })}>
                  Ubah
                </button>
                <ConfirmButton label="Hapus" onConfirm={() => remove.mutate(g.id)} />
              </td>
            </tr>
          ))}
        </Table>
      </div>
    </div>
  );
}
