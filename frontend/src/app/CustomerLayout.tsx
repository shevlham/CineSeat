import { useEffect, useRef, useState, type FormEvent } from 'react';
import { Link, NavLink, Outlet, useLocation, useNavigate } from 'react-router';
import { ChevronDownIcon, CloseIcon, MapPinIcon, SearchIcon, TicketIcon, UserIcon } from '@/components/icons';
import { SystemStatus } from '@/components/SystemStatus';
import { buttonStyles } from '@/components/ui';
import { useAuth } from '@/features/auth/useAuth';
import { useCities } from '@/features/queries';
import { useCity } from '@/hooks/useCity';

export function Logo({ className = '' }: { className?: string }) {
  return (
    <Link to="/" className={`font-display text-3xl leading-none tracking-wider text-brand-500 ${className}`} aria-label="CineSeat, beranda">
      CINESEAT
    </Link>
  );
}

const navClass = ({ isActive }: { isActive: boolean }) =>
  `text-sm transition-colors ${isActive ? 'font-semibold text-white' : 'text-mist-300 hover:text-mist-400'}`;

function CityPicker() {
  const { data: cities } = useCities();
  const [city, setCity] = useCity();
  return (
    <label className="relative flex items-center gap-1 text-sm text-mist-300">
      <MapPinIcon size={16} className="pointer-events-none absolute left-2 text-mist-400" />
      <span className="sr-only">Pilih kota</span>
      <select
        value={city}
        onChange={(e) => setCity(e.target.value)}
        className="cursor-pointer appearance-none rounded border border-white/15 bg-black/40 py-1.5 pl-7 pr-7 text-sm text-mist-200 hover:border-white/30"
      >
        <option value="">Semua kota</option>
        {cities?.map((c) => (
          <option key={c} value={c}>
            {c}
          </option>
        ))}
      </select>
      <ChevronDownIcon size={14} className="pointer-events-none absolute right-2 text-mist-400" />
    </label>
  );
}

function SearchBox() {
  const [open, setOpen] = useState(false);
  const [term, setTerm] = useState('');
  const input = useRef<HTMLInputElement>(null);
  const navigate = useNavigate();

  useEffect(() => {
    if (open) input.current?.focus();
  }, [open]);

  const submit = (e: FormEvent) => {
    e.preventDefault();
    const q = term.trim();
    navigate(q ? `/movies?q=${encodeURIComponent(q)}` : '/movies');
  };

  return (
    <form onSubmit={submit} role="search" className="flex items-center">
      <div
        className={`flex items-center overflow-hidden border transition-all duration-300 ${
          open ? 'w-44 border-white/70 bg-black/80 sm:w-60' : 'w-9 border-transparent'
        }`}
      >
        <button
          type={open ? 'submit' : 'button'}
          onClick={() => !open && setOpen(true)}
          className="flex h-9 w-9 shrink-0 items-center justify-center text-white"
          aria-label={open ? 'Cari' : 'Buka pencarian'}
        >
          <SearchIcon size={20} />
        </button>
        <input
          ref={input}
          value={term}
          onChange={(e) => setTerm(e.target.value)}
          onBlur={() => !term && setOpen(false)}
          onKeyDown={(e) => e.key === 'Escape' && (setTerm(''), setOpen(false))}
          placeholder="Judul film"
          aria-label="Cari judul film"
          tabIndex={open ? 0 : -1}
          className="w-full bg-transparent pr-2 text-sm text-white placeholder:text-mist-500 focus:outline-none"
        />
      </div>
    </form>
  );
}

function AccountMenu() {
  const { user, status, logout } = useAuth();
  const [open, setOpen] = useState(false);
  const menu = useRef<HTMLDivElement>(null);
  const location = useLocation();

  useEffect(() => setOpen(false), [location.pathname]);
  useEffect(() => {
    if (!open) return;
    const close = (e: MouseEvent) => {
      if (!menu.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener('mousedown', close);
    return () => document.removeEventListener('mousedown', close);
  }, [open]);

  if (status === 'loading') return <div className="h-8 w-8 animate-pulse rounded bg-ink-700" aria-hidden />;
  if (!user) {
    return (
      <Link
        to={`/login?next=${encodeURIComponent(location.pathname + location.search)}`}
        className={`${buttonStyles.brand} !px-4 !py-1.5 text-sm`}
      >
        Masuk
      </Link>
    );
  }

  return (
    <div ref={menu} className="relative">
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        aria-expanded={open}
        aria-haspopup="menu"
        className="flex items-center gap-1.5"
      >
        <span className="flex h-8 w-8 items-center justify-center rounded bg-brand-500 text-sm font-bold text-white">
          {user.fullName.charAt(0).toUpperCase()}
        </span>
        <ChevronDownIcon size={16} className={`transition ${open ? 'rotate-180' : ''}`} />
      </button>
      {open && (
        <div role="menu" className="absolute right-0 mt-3 w-56 animate-fade-in border border-white/10 bg-black/95 py-2 text-sm shadow-xl">
          <p className="truncate px-4 pb-2 text-xs text-mist-400">{user.email}</p>
          <Link role="menuitem" to="/account/bookings" className="flex items-center gap-2 px-4 py-2 hover:bg-white/10">
            <TicketIcon size={16} /> Tiket saya
          </Link>
          <Link role="menuitem" to="/account" className="flex items-center gap-2 px-4 py-2 hover:bg-white/10">
            <UserIcon size={16} /> Akun saya
          </Link>
          {user.role === 'ADMIN' && (
            <Link role="menuitem" to="/admin" className="flex items-center gap-2 px-4 py-2 text-gold-400 hover:bg-white/10">
              Panel admin
            </Link>
          )}
          <button
            role="menuitem"
            type="button"
            onClick={logout}
            className="w-full border-t border-white/10 px-4 py-2 text-left hover:bg-white/10"
          >
            Keluar dari CineSeat
          </button>
        </div>
      )}
    </div>
  );
}

function SiteHeader() {
  const [scrolled, setScrolled] = useState(false);
  const [mobileOpen, setMobileOpen] = useState(false);
  const location = useLocation();

  useEffect(() => {
    const onScroll = () => setScrolled(window.scrollY > 24);
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    return () => window.removeEventListener('scroll', onScroll);
  }, []);
  useEffect(() => setMobileOpen(false), [location.pathname]);

  return (
    <header
      className={`fixed inset-x-0 top-0 z-40 transition-colors duration-500 ${
        scrolled || mobileOpen ? 'bg-ink-900/95 shadow-lg backdrop-blur' : 'bg-gradient-to-b from-black/80 to-transparent'
      }`}
    >
      <div className="flex h-16 items-center gap-6 px-4 sm:h-[68px] sm:px-12">
        <Logo />
        <nav className="hidden items-center gap-5 md:flex" aria-label="Utama">
          <NavLink to="/" end className={navClass}>
            Beranda
          </NavLink>
          <NavLink to="/movies" className={navClass}>
            Film
          </NavLink>
          <NavLink to="/cinemas" className={navClass}>
            Bioskop
          </NavLink>
        </nav>
        <button
          type="button"
          onClick={() => setMobileOpen((v) => !v)}
          className="flex items-center gap-1 text-sm font-semibold text-white md:hidden"
          aria-expanded={mobileOpen}
          aria-controls="mobile-nav"
        >
          Jelajahi <ChevronDownIcon size={16} />
        </button>
        <div className="ml-auto flex items-center gap-3 sm:gap-5">
          <SearchBox />
          <div className="hidden sm:block">
            <CityPicker />
          </div>
          <AccountMenu />
        </div>
      </div>
      {mobileOpen && (
        <div id="mobile-nav" className="border-t border-white/10 px-4 pb-4 md:hidden">
          <nav className="flex flex-col gap-1 py-2" aria-label="Utama (seluler)">
            {[
              ['/', 'Beranda'],
              ['/movies', 'Film'],
              ['/cinemas', 'Bioskop'],
            ].map(([to, label]) => (
              <NavLink key={to} to={to as string} end={to === '/'} className={({ isActive }) => `rounded px-2 py-2 ${isActive ? 'bg-white/10 font-semibold text-white' : 'text-mist-300'}`}>
                {label}
              </NavLink>
            ))}
          </nav>
          <CityPicker />
          <button type="button" onClick={() => setMobileOpen(false)} className="sr-only">
            <CloseIcon /> Tutup menu
          </button>
        </div>
      )}
    </header>
  );
}

export function CustomerLayout() {
  const location = useLocation();
  useEffect(() => {
    if (!location.hash) window.scrollTo({ top: 0 });
  }, [location.pathname, location.hash]);

  return (
    <div className="flex min-h-dvh flex-col">
      <SiteHeader />
      <main className="flex-1">
        <Outlet />
      </main>
      <footer className="mt-16 border-t border-white/5 px-4 py-10 text-sm text-mist-500 sm:px-12">
        <div className="flex flex-col gap-6 sm:flex-row sm:items-start sm:justify-between">
          <div className="space-y-2">
            <p className="font-display text-2xl tracking-wider text-brand-500">CINESEAT</p>
            <p className="max-w-sm text-xs leading-relaxed">
              Pesan tiket bioskop dan lihat sudut pandang layar dari kursimu sebelum membeli.
            </p>
          </div>
          <nav className="grid grid-cols-2 gap-x-10 gap-y-2 text-xs" aria-label="Footer">
            <Link to="/movies" className="hover:underline">
              Semua film
            </Link>
            <Link to="/cinemas" className="hover:underline">
              Daftar bioskop
            </Link>
            <Link to="/movies?status=COMING_SOON" className="hover:underline">
              Segera tayang
            </Link>
            <Link to="/account/bookings" className="hover:underline">
              Tiket saya
            </Link>
          </nav>
        </div>
        <div className="mt-8 flex flex-col gap-2 text-xs sm:flex-row sm:items-center sm:justify-between">
          <p>© {new Date().getFullYear()} CineSeat · Proyek akademik, pembayaran disimulasikan.</p>
          <SystemStatus />
        </div>
      </footer>
    </div>
  );
}
