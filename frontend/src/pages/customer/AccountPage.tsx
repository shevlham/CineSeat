import { Link, Navigate, useLocation } from 'react-router';
import { Skeleton, buttonStyles } from '@/components/ui';
import { useAuth } from '@/features/auth/useAuth';

const joinedFmt = new Intl.DateTimeFormat('id-ID', { day: 'numeric', month: 'long', year: 'numeric' });

export function AccountPage() {
  const { user, status, logout } = useAuth();
  const location = useLocation();

  if (status === 'loading') return <Skeleton className="mx-4 mt-28 h-48 sm:mx-12" />;
  if (!user) return <Navigate to={`/login?next=${encodeURIComponent(location.pathname)}`} replace />;

  const rows: [string, string][] = [
    ['Nama', user.fullName],
    ['Email', user.email],
    ['Nomor HP', user.phone ?? '—'],
    ['Peran', user.role === 'ADMIN' ? 'Admin' : 'Pelanggan'],
    [
      'Metode masuk',
      [user.hasPassword && 'Email & password', user.googleLinked && 'Google'].filter(Boolean).join(' · ') || '—',
    ],
    ['Bergabung', joinedFmt.format(new Date(user.createdAt))],
  ];

  return (
    <div className="mx-auto max-w-3xl px-4 pt-24 sm:px-6 sm:pt-28">
      <h1 className="font-display text-5xl tracking-wide text-white">Akun</h1>
      <section className="mt-6 rounded-lg border border-white/10 bg-ink-850">
        <div className="flex items-center gap-4 border-b border-white/10 p-5">
          <span className="flex h-14 w-14 items-center justify-center rounded bg-brand-500 text-2xl font-bold text-white">
            {user.fullName.charAt(0).toUpperCase()}
          </span>
          <div>
            <p className="text-lg font-semibold text-mist-200">{user.fullName}</p>
            <p className="text-sm text-mist-400">{user.email}</p>
          </div>
        </div>
        <dl className="divide-y divide-white/5">
          {rows.map(([label, value]) => (
            <div key={label} className="grid grid-cols-3 gap-4 px-5 py-3 text-sm">
              <dt className="text-mist-500">{label}</dt>
              <dd className="col-span-2 text-mist-200">{value}</dd>
            </div>
          ))}
        </dl>
      </section>
      <div className="mt-6 flex flex-wrap gap-3">
        <Link to="/account/bookings" className={buttonStyles.primary}>
          Tiket saya
        </Link>
        {user.role === 'ADMIN' && (
          <Link to="/admin" className={buttonStyles.secondary}>
            Panel admin
          </Link>
        )}
      </div>
      <button type="button" onClick={logout} className={`${buttonStyles.ghost} mt-4`}>
        Keluar dari CineSeat
      </button>
    </div>
  );
}
