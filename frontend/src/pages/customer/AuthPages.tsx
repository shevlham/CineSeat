import { useState, type FormEvent, type ReactNode } from 'react';
import { Link, Navigate, useNavigate, useSearchParams } from 'react-router';
import { Logo } from '@/app/CustomerLayout';
import { EyeIcon, EyeOffIcon } from '@/components/icons';
import { buttonStyles } from '@/components/ui';
import { GoogleSignIn } from '@/features/auth/GoogleSignIn';
import { useAuth } from '@/features/auth/useAuth';
import { ApiError } from '@/services/api';

/** Hanya izinkan redirect internal (mencegah open redirect lewat `?next=`). */
function safeNext(value: string | null): string {
  return value && value.startsWith('/') && !value.startsWith('//') ? value : '/';
}

const FIELD_LABEL: Record<string, string> = {
  email: 'Email',
  password: 'Password',
  fullName: 'Nama lengkap',
  phone: 'Nomor HP',
};

/** Terjemahan pesan validasi backend yang paling umum. */
function translate(message: string): string {
  if (message.startsWith('must be a valid email')) return 'Format email tidak valid.';
  if (message.startsWith('must be between 8 and 128')) return 'Minimal 8 karakter.';
  if (message.startsWith('must be between 2 and 120')) return 'Minimal 2 karakter.';
  if (message.startsWith('must contain only digits')) return 'Hanya angka, spasi, +, - dan tanda kurung.';
  return message;
}

function describe(err: unknown): { form: string | null; fields: Record<string, string> } {
  if (err instanceof ApiError) {
    if (err.code === 'INVALID_CREDENTIALS') return { form: 'Email atau password salah.', fields: {} };
    if (err.code === 'EMAIL_TAKEN') return { form: null, fields: { email: 'Email ini sudah terdaftar. Silakan masuk.' } };
    if (err.code === 'NETWORK_ERROR') return { form: 'Tidak dapat terhubung ke server.', fields: {} };
    if (err.code === 'INVALID_GOOGLE_TOKEN' || err.code === 'TOKEN_EXPIRED')
      return { form: 'Login Google gagal diverifikasi. Silakan coba lagi.', fields: {} };
    if (err.code === 'GOOGLE_EMAIL_NOT_VERIFIED')
      return { form: 'Email akun Google kamu belum terverifikasi.', fields: {} };
    if (err.code === 'GOOGLE_ACCOUNT_MISMATCH')
      return { form: 'Email ini sudah tertaut ke akun Google lain. Masuk dengan email dan password.', fields: {} };
    if (err.code === 'GOOGLE_NOT_CONFIGURED') return { form: 'Login Google belum diaktifkan di server.', fields: {} };
    const fieldErrors = err.fieldErrors();
    const fields: Record<string, string> = {};
    for (const [k, v] of Object.entries(fieldErrors)) fields[k] = translate(v[0] ?? '');
    if (Object.keys(fields).length > 0) return { form: null, fields };
    return { form: err.message, fields: {} };
  }
  return { form: 'Terjadi kesalahan. Coba lagi.', fields: {} };
}

/** Pemisah "atau" + tombol Google. Dipakai di halaman Masuk dan Daftar. */
function GoogleSection({
  mode,
  next,
  onError,
}: {
  mode: 'signin' | 'signup';
  next: string;
  onError: (e: { form: string | null; fields: Record<string, string> }) => void;
}) {
  const { loginWithGoogle } = useAuth();
  const navigate = useNavigate();
  const [busy, setBusy] = useState(false);
  const onCredential = async (credential: string) => {
    setBusy(true);
    onError({ form: null, fields: {} });
    try {
      await loginWithGoogle(credential);
      navigate(next, { replace: true });
    } catch (err) {
      onError(describe(err));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="mt-6">
      <div className="mb-4 flex items-center gap-3 text-xs uppercase tracking-wider text-mist-500">
        <span className="h-px flex-1 bg-white/15" />
        atau
        <span className="h-px flex-1 bg-white/15" />
      </div>
      <GoogleSignIn mode={mode} onCredential={(c) => void onCredential(c)} disabled={busy} />
      {busy && <p className="mt-2 text-center text-xs text-mist-400">Memproses login Google…</p>}
    </div>
  );
}

function AuthShell({ title, children, footer }: { title: string; children: ReactNode; footer: ReactNode }) {
  return (
    <div
      className="relative flex min-h-dvh flex-col"
      style={{
        background:
          'radial-gradient(ellipse at 20% 0%, rgba(220,38,64,0.35), transparent 55%), radial-gradient(ellipse at 90% 100%, rgba(59,130,246,0.18), transparent 50%), #0a0a0a',
      }}
    >
      <div className="px-4 py-6 sm:px-12">
        <Logo className="text-4xl" />
      </div>
      <div className="flex flex-1 items-start justify-center px-4 pb-16 sm:items-center">
        <div className="w-full max-w-md animate-fade-in rounded-md bg-black/75 px-6 py-10 shadow-2xl sm:px-14 sm:py-14">
          <h1 className="text-3xl font-bold text-white">{title}</h1>
          {children}
          <div className="mt-8 text-sm text-mist-500">{footer}</div>
        </div>
      </div>
    </div>
  );
}

function Field({
  name,
  type = 'text',
  value,
  onChange,
  error,
  autoComplete,
  required = true,
}: {
  name: string;
  type?: string;
  value: string;
  onChange: (v: string) => void;
  error?: string;
  autoComplete?: string;
  required?: boolean;
}) {
  const id = `f-${name}`;
  const isPassword = type === 'password';
  const [reveal, setReveal] = useState(false);
  return (
    <div>
      <label htmlFor={id} className="sr-only">
        {FIELD_LABEL[name]}
      </label>
      <div className="relative">
        <input
          id={id}
          name={name}
          type={isPassword && reveal ? 'text' : type}
          value={value}
          onChange={(e) => onChange(e.target.value)}
          placeholder={`${FIELD_LABEL[name]}${required ? '' : ' (opsional)'}`}
          autoComplete={autoComplete}
          required={required}
          aria-invalid={Boolean(error)}
          aria-describedby={error ? `${id}-err` : undefined}
          className={`w-full rounded border bg-ink-700/70 px-4 py-3.5 text-white placeholder:text-mist-500 focus:bg-ink-600/70 focus:outline-none ${
            isPassword ? 'pr-12' : ''
          } ${error ? 'border-brand-500' : 'border-transparent focus:border-mist-400'}`}
        />
        {isPassword && (
          <button
            type="button"
            onClick={() => setReveal((v) => !v)}
            aria-label={reveal ? 'Sembunyikan password' : 'Tampilkan password'}
            aria-pressed={reveal}
            aria-controls={id}
            className="absolute inset-y-0 right-0 flex w-12 items-center justify-center text-mist-400 transition hover:text-white focus-visible:text-white focus-visible:outline-none"
          >
            {reveal ? <EyeOffIcon size={20} /> : <EyeIcon size={20} />}
          </button>
        )}
      </div>
      {error && (
        <p id={`${id}-err`} className="mt-1 text-xs text-brand-400">
          {error}
        </p>
      )}
    </div>
  );
}

export function LoginPage() {
  const { login, status } = useAuth();
  const navigate = useNavigate();
  const [params] = useSearchParams();
  const next = safeNext(params.get('next'));
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<{ form: string | null; fields: Record<string, string> }>({ form: null, fields: {} });

  if (status === 'authenticated') return <Navigate to={next} replace />;

  const submit = async (e: FormEvent) => {
    e.preventDefault();
    setBusy(true);
    setError({ form: null, fields: {} });
    try {
      await login(email, password);
      navigate(next, { replace: true });
    } catch (err) {
      setError(describe(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <AuthShell
      title="Masuk"
      footer={
        <>
          Baru di CineSeat?{' '}
          <Link to={`/register?next=${encodeURIComponent(next)}`} className="font-semibold text-white hover:underline">
            Daftar sekarang.
          </Link>
        </>
      }
    >
      <form onSubmit={submit} className="mt-7 space-y-4" noValidate>
        {error.form && (
          <p className="rounded bg-gold-400/90 px-4 py-3 text-sm text-ink-950" role="alert">
            {error.form}
          </p>
        )}
        <Field name="email" type="email" value={email} onChange={setEmail} error={error.fields.email} autoComplete="email" />
        <Field
          name="password"
          type="password"
          value={password}
          onChange={setPassword}
          error={error.fields.password}
          autoComplete="current-password"
        />
        <button type="submit" disabled={busy} className={`${buttonStyles.brand} w-full !py-3`}>
          {busy ? 'Memproses…' : 'Masuk'}
        </button>
      </form>
      <GoogleSection mode="signin" next={next} onError={setError} />
    </AuthShell>
  );
}

export function RegisterPage() {
  const { register, status } = useAuth();
  const navigate = useNavigate();
  const [params] = useSearchParams();
  const next = safeNext(params.get('next'));
  const [form, setForm] = useState({ fullName: '', email: '', phone: '', password: '' });
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<{ form: string | null; fields: Record<string, string> }>({ form: null, fields: {} });

  if (status === 'authenticated') return <Navigate to={next} replace />;
  const set = (key: keyof typeof form) => (v: string) => setForm((f) => ({ ...f, [key]: v }));

  const submit = async (e: FormEvent) => {
    e.preventDefault();
    if (form.password.length < 8) {
      setError({ form: null, fields: { password: 'Minimal 8 karakter.' } });
      return;
    }
    setBusy(true);
    setError({ form: null, fields: {} });
    try {
      await register({
        fullName: form.fullName,
        email: form.email,
        password: form.password,
        phone: form.phone || undefined,
      });
      navigate(next, { replace: true });
    } catch (err) {
      setError(describe(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <AuthShell
      title="Daftar"
      footer={
        <>
          Sudah punya akun?{' '}
          <Link to={`/login?next=${encodeURIComponent(next)}`} className="font-semibold text-white hover:underline">
            Masuk.
          </Link>
        </>
      }
    >
      <form onSubmit={submit} className="mt-7 space-y-4" noValidate>
        {error.form && (
          <p className="rounded bg-gold-400/90 px-4 py-3 text-sm text-ink-950" role="alert">
            {error.form}
          </p>
        )}
        <Field name="fullName" value={form.fullName} onChange={set('fullName')} error={error.fields.fullName} autoComplete="name" />
        <Field name="email" type="email" value={form.email} onChange={set('email')} error={error.fields.email} autoComplete="email" />
        <Field
          name="phone"
          type="tel"
          value={form.phone}
          onChange={set('phone')}
          error={error.fields.phone}
          autoComplete="tel"
          required={false}
        />
        <Field
          name="password"
          type="password"
          value={form.password}
          onChange={set('password')}
          error={error.fields.password}
          autoComplete="new-password"
        />
        <button type="submit" disabled={busy} className={`${buttonStyles.brand} w-full !py-3`}>
          {busy ? 'Membuat akun…' : 'Buat akun'}
        </button>
      </form>
      <GoogleSection mode="signup" next={next} onError={setError} />
    </AuthShell>
  );
}
