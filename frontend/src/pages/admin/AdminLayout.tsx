import { useState } from 'react';
import { Link, Navigate, NavLink, Outlet, useLocation } from 'react-router';
import { Skeleton } from '@/components/ui';
import { useAuth } from '@/features/auth/useAuth';

const NAV = [
  { to: '/admin', label: 'Dashboard', end: true },
  { to: '/admin/movies', label: 'Film' },
  { to: '/admin/genres', label: 'Genre' },
  { to: '/admin/cinemas', label: 'Bioskop & Studio' },
  { to: '/admin/showtimes', label: 'Jadwal Tayang' },
  { to: '/admin/bookings', label: 'Pemesanan' },
  { to: '/admin/tickets', label: 'Validasi Tiket' },
];

/** Kerangka area admin, terpisah dari tampilan customer. Hanya untuk role ADMIN. */
export function AdminLayout() {
  const { user, status, logout } = useAuth();
  const location = useLocation();
  const [open, setOpen] = useState(false);

  if (status === 'loading') return <Skeleton className="m-8 h-64" />;
  if (!user) return <Navigate to={`/login?next=${encodeURIComponent(location.pathname)}`} replace />;
  if (user.role !== 'ADMIN') {
    return (
      <div className="flex min-h-dvh flex-col items-center justify-center gap-4 px-4 text-center">
        <p className="font-display text-6xl text-brand-500">403</p>
        <p className="text-mist-400">Halaman ini khusus admin CineSeat.</p>
        <Link to="/" className="text-sm font-semibold text-white underline">
          Kembali ke beranda
        </Link>
      </div>
    );
  }

  const nav = (
    <nav className="space-y-1" aria-label="Menu admin">
      {NAV.map((n) => (
        <NavLink
          key={n.to}
          to={n.to}
          end={n.end}
          onClick={() => setOpen(false)}
          className={({ isActive }) =>
            `block rounded px-3 py-2 text-sm transition ${isActive ? 'bg-white/10 font-semibold text-white' : 'text-mist-400 hover:bg-white/5 hover:text-mist-200'}`
          }
        >
          {n.label}
        </NavLink>
      ))}
    </nav>
  );

  return (
    <div className="min-h-dvh bg-ink-950 lg:grid lg:grid-cols-[232px_1fr]">
      <aside className="hidden border-r border-white/10 bg-ink-900 p-4 lg:flex lg:min-h-dvh lg:flex-col">
        <Link to="/admin" className="mb-6 block px-3 font-display text-3xl tracking-wider text-brand-500">
          CINESEAT <span className="align-middle font-sans text-[10px] font-bold tracking-widest text-mist-400">ADMIN</span>
        </Link>
        {nav}
        <div className="mt-auto space-y-2 border-t border-white/10 pt-4 text-xs text-mist-500">
          <p className="truncate px-3">{user.email}</p>
          <Link to="/" className="block rounded px-3 py-1.5 hover:bg-white/5 hover:text-mist-300">
            Lihat situs customer
          </Link>
          <button type="button" onClick={logout} className="block w-full rounded px-3 py-1.5 text-left hover:bg-white/5 hover:text-mist-300">
            Keluar
          </button>
        </div>
      </aside>

      <header className="flex items-center justify-between border-b border-white/10 bg-ink-900 px-4 py-3 lg:hidden">
        <Link to="/admin" className="font-display text-2xl tracking-wider text-brand-500">
          CINESEAT ADMIN
        </Link>
        <button type="button" onClick={() => setOpen((v) => !v)} aria-expanded={open} className="rounded border border-white/20 px-3 py-1 text-sm">
          Menu
        </button>
      </header>
      {open && <div className="border-b border-white/10 bg-ink-900 p-3 lg:hidden">{nav}</div>}

      <main className="min-w-0 overflow-x-hidden p-4 sm:p-8">
        <Outlet />
      </main>
    </div>
  );
}
