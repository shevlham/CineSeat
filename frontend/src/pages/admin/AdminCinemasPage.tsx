import { useState, type FormEvent } from 'react';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { ErrorState, FormatBadge, Skeleton, errorMessage } from '@/components/ui';
import { adminApi, type CinemaInput } from '@/services/adminApi';
import type { Auditorium, Cinema } from '@/types/api';
import type { LayoutConfig } from '@/types/auditorium';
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
import { DEFAULT_LAYOUT, LayoutEditor } from './LayoutEditor';

const FORMATS = ['REGULAR', 'PREMIERE', 'IMAX', '4DX'];
type Errors = { form: string | null; fields: Record<string, string> };
const NO_ERRORS: Errors = { form: null, fields: {} };

function CinemaForm({ cinema, onSaved }: { cinema: Cinema | null; onSaved: () => void }) {
  const [form, setForm] = useState<CinemaInput>({
    name: cinema?.name ?? '',
    address: cinema?.address ?? '',
    city: cinema?.city ?? '',
    description: cinema?.description ?? '',
    imageUrl: cinema?.imageUrl ?? '',
    isActive: cinema?.isActive ?? true,
  });
  const [errors, setErrors] = useState<Errors>(NO_ERRORS);
  const save = useMutation({
    mutationFn: () => (cinema ? adminApi.updateCinema(cinema.id, form) : adminApi.createCinema(form)),
    onSuccess: onSaved,
    onError: (err) => setErrors(apiErrors(err)),
  });
  const set = <K extends keyof CinemaInput>(k: K, v: CinemaInput[K]) => setForm((f) => ({ ...f, [k]: v }));
  return (
    <form
      onSubmit={(e: FormEvent) => {
        e.preventDefault();
        setErrors(NO_ERRORS);
        save.mutate();
      }}
      className="space-y-4"
      noValidate
    >
      <FormError message={errors.form} />
      <Field label="Nama" error={errors.fields.name}>
        <TextInput value={form.name} onChange={(e) => set('name', e.target.value)} />
      </Field>
      <Field label="Alamat" error={errors.fields.address}>
        <TextInput value={form.address} onChange={(e) => set('address', e.target.value)} />
      </Field>
      <Field label="Kota" error={errors.fields.city}>
        <TextInput value={form.city} onChange={(e) => set('city', e.target.value)} />
      </Field>
      <Field label="Deskripsi" error={errors.fields.description}>
        <TextArea value={form.description} onChange={(e) => set('description', e.target.value)} />
      </Field>
      <Field label="URL gambar" error={errors.fields.imageUrl}>
        <TextInput type="url" value={form.imageUrl} onChange={(e) => set('imageUrl', e.target.value)} placeholder="https://…" />
      </Field>
      <label className="flex items-center gap-2 text-sm text-mist-300">
        <input type="checkbox" checked={form.isActive} onChange={(e) => set('isActive', e.target.checked)} className="accent-brand-500" />
        Aktif (tampil di situs customer)
      </label>
      <button type="submit" className={adminButton.primary} disabled={save.isPending}>
        {save.isPending ? 'Menyimpan…' : cinema ? 'Simpan' : 'Tambah bioskop'}
      </button>
    </form>
  );
}

type StudioEdit =
  | { kind: 'new'; cinemaId: number }
  | { kind: 'info'; auditorium: Auditorium }
  | { kind: 'layout'; auditorium: Auditorium; config: LayoutConfig };

function StudioForm({ edit, onSaved }: { edit: StudioEdit; onSaved: (msg: string) => void }) {
  const [name, setName] = useState(edit.kind === 'new' ? '' : edit.auditorium.name);
  const [format, setFormat] = useState(edit.kind === 'new' ? 'REGULAR' : edit.auditorium.format);
  const [active, setActive] = useState(edit.kind === 'new' ? true : edit.auditorium.isActive);
  const [layout, setLayout] = useState<LayoutConfig>(edit.kind === 'layout' ? edit.config : DEFAULT_LAYOUT);
  const [errors, setErrors] = useState<Errors>(NO_ERRORS);

  const save = useMutation({
    mutationFn: async () => {
      if (edit.kind === 'new') {
        await adminApi.createAuditorium({ cinemaId: edit.cinemaId, name, format, layout });
        return 'Studio dibuat.';
      }
      if (edit.kind === 'info') {
        await adminApi.updateAuditorium(edit.auditorium.id, { name, format, isActive: active });
        return 'Studio diperbarui.';
      }
      const res = await adminApi.replaceLayout(edit.auditorium.id, layout);
      return `Layout versi ${res.layout.version} disimpan (${res.seats.length} kursi). ${res.movedShowtimes ?? 0} jadwal mendatang tanpa pesanan dipindah ke layout baru.`;
    },
    onSuccess: onSaved,
    onError: (err) => setErrors(apiErrors(err)),
  });

  return (
    <form
      onSubmit={(e) => {
        e.preventDefault();
        setErrors(NO_ERRORS);
        save.mutate();
      }}
      className="space-y-5"
      noValidate
    >
      <FormError message={errors.form} />
      {edit.kind !== 'layout' && (
        <div className="grid gap-3 sm:grid-cols-3">
          <Field label="Nama studio" error={errors.fields.name}>
            <TextInput value={name} onChange={(e) => setName(e.target.value)} />
          </Field>
          <Field label="Format" error={errors.fields.format}>
            <Select value={format} onChange={(e) => setFormat(e.target.value)}>
              {FORMATS.map((f) => (
                <option key={f}>{f}</option>
              ))}
            </Select>
          </Field>
          {edit.kind === 'info' && (
            <label className="flex items-center gap-2 self-end pb-2 text-sm text-mist-300">
              <input type="checkbox" checked={active} onChange={(e) => setActive(e.target.checked)} className="accent-brand-500" />
              Aktif
            </label>
          )}
        </div>
      )}
      {edit.kind === 'layout' && (
        <p className="rounded bg-white/5 px-3 py-2 text-xs text-mist-400">
          Menyimpan membuat <b>versi layout baru</b>. Jadwal mendatang yang sudah punya pesanan tetap memakai layout lamanya,
          sehingga kursi yang sudah dibeli tidak berubah.
        </p>
      )}
      {edit.kind !== 'info' && <LayoutEditor value={layout} onChange={setLayout} errors={errors.fields} />}
      <button type="submit" className={adminButton.primary} disabled={save.isPending}>
        {save.isPending ? 'Menyimpan…' : edit.kind === 'layout' ? 'Simpan layout' : 'Simpan studio'}
      </button>
    </form>
  );
}

export function AdminCinemasPage() {
  const qc = useQueryClient();
  const cinemas = useQuery({ queryKey: ['admin', 'cinemas'], queryFn: ({ signal }) => adminApi.cinemas(signal) });
  const [selected, setSelected] = useState<number | null>(null);
  const [editingCinema, setEditingCinema] = useState<Cinema | 'new' | null>(null);
  const [studio, setStudio] = useState<StudioEdit | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const activeId = selected ?? cinemas.data?.[0]?.id ?? null;
  const detail = useQuery({
    queryKey: ['admin', 'cinema', activeId],
    queryFn: ({ signal }) => adminApi.cinema(activeId as number, signal),
    enabled: activeId !== null,
  });

  const refresh = () => {
    void qc.invalidateQueries({ queryKey: ['admin', 'cinemas'] });
    void qc.invalidateQueries({ queryKey: ['admin', 'cinema'] });
    void qc.invalidateQueries({ queryKey: ['cinemas'] });
    void qc.invalidateQueries({ queryKey: ['cities'] });
  };
  const remove = useMutation({
    mutationFn: (id: number) => adminApi.deleteCinema(id),
    onSuccess: () => (setSelected(null), refresh()),
    onError: (err) => setError(errorMessage(err)),
  });
  const openLayout = async (a: Auditorium) => {
    setError(null);
    try {
      const layout = await adminApi.layout(a.id);
      setStudio({ kind: 'layout', auditorium: a, config: layout.config });
    } catch (err) {
      setError(errorMessage(err));
    }
  };

  return (
    <div>
      <PageHeader
        title="Bioskop & Studio"
        description="Kelola cabang, studio, dan layout kursi yang dipakai auditorium 3D."
        action={
          <button type="button" className={adminButton.primary} onClick={() => setEditingCinema('new')}>
            + Tambah bioskop
          </button>
        }
      />
      {message && (
        <p className="mb-4 rounded bg-seat-available/10 px-3 py-2 text-sm text-seat-available" role="status">
          {message}
        </p>
      )}
      <FormError message={error} />
      {cinemas.isError ? (
        <ErrorState error={cinemas.error} onRetry={() => void cinemas.refetch()} />
      ) : !cinemas.data ? (
        <Skeleton className="h-64" />
      ) : (
        <div className="mt-2 grid gap-6 lg:grid-cols-[280px_1fr]">
          <ul className="space-y-2" aria-label="Daftar bioskop">
            {cinemas.data.map((c) => (
              <li key={c.id}>
                <button
                  type="button"
                  onClick={() => setSelected(c.id)}
                  aria-current={activeId === c.id}
                  className={`w-full rounded-lg border p-3 text-left transition ${
                    activeId === c.id ? 'border-white/40 bg-white/5' : 'border-white/10 hover:border-white/25'
                  }`}
                >
                  <p className="font-semibold text-mist-200">{c.name}</p>
                  <p className="text-xs text-mist-500">
                    {c.city} · {c.auditoriumCount} studio {c.isActive ? '' : '· nonaktif'}
                  </p>
                </button>
              </li>
            ))}
          </ul>

          <section>
            {detail.data && (
              <>
                <div className="mb-4 flex flex-wrap items-start justify-between gap-3">
                  <div>
                    <h2 className="text-xl font-bold text-white">{detail.data.name}</h2>
                    <p className="text-sm text-mist-400">
                      {detail.data.address}, {detail.data.city}
                    </p>
                  </div>
                  <div className="flex gap-2">
                    <button type="button" className={adminButton.secondary} onClick={() => setEditingCinema(detail.data)}>
                      Ubah info
                    </button>
                    <button type="button" className={adminButton.primary} onClick={() => setStudio({ kind: 'new', cinemaId: detail.data.id })}>
                      + Studio
                    </button>
                    <ConfirmButton label="Hapus bioskop" confirmLabel="Hapus?" onConfirm={() => remove.mutate(detail.data.id)} />
                  </div>
                </div>
                <Table head={['Studio', 'Format', 'Kapasitas', 'Layar', 'Status', '']} empty={detail.data.auditoriums.length === 0}>
                  {detail.data.auditoriums.map((a) => (
                    <tr key={a.id} className="text-mist-300">
                      <td className="px-3 py-2 font-semibold text-mist-200">{a.name}</td>
                      <td className="px-3 py-2">
                        {a.format === 'REGULAR' ? 'Reguler' : <FormatBadge format={a.format} />}
                      </td>
                      <td className="px-3 py-2">{a.capacity} kursi</td>
                      <td className="px-3 py-2">
                        {Number(a.screenWidth)}×{Number(a.screenHeight)} m
                      </td>
                      <td className="px-3 py-2">{a.isActive ? 'Aktif' : 'Nonaktif'}</td>
                      <td className="whitespace-nowrap px-3 py-2 text-right">
                        <button type="button" className={adminButton.link} onClick={() => setStudio({ kind: 'info', auditorium: a })}>
                          Info
                        </button>
                        <button type="button" className={adminButton.link} onClick={() => void openLayout(a)}>
                          Layout kursi
                        </button>
                      </td>
                    </tr>
                  ))}
                </Table>
              </>
            )}
          </section>
        </div>
      )}

      <Drawer
        title={editingCinema === 'new' ? 'Tambah bioskop' : 'Ubah bioskop'}
        open={editingCinema !== null}
        onClose={() => setEditingCinema(null)}
      >
        {editingCinema !== null && (
          <CinemaForm
            key={editingCinema === 'new' ? 'new' : editingCinema.id}
            cinema={editingCinema === 'new' ? null : editingCinema}
            onSaved={() => {
              setEditingCinema(null);
              refresh();
            }}
          />
        )}
      </Drawer>

      <Drawer
        wide
        title={
          studio?.kind === 'new'
            ? 'Studio baru'
            : studio?.kind === 'layout'
              ? `Layout kursi: ${studio.auditorium.name}`
              : `Studio: ${studio?.auditorium.name ?? ''}`
        }
        open={studio !== null}
        onClose={() => setStudio(null)}
      >
        {studio && (
          <StudioForm
            edit={studio}
            onSaved={(msg) => {
              setStudio(null);
              setMessage(msg);
              refresh();
            }}
          />
        )}
      </Drawer>
    </div>
  );
}
