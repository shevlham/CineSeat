import { useEffect, useRef, useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { authApi } from '@/services/endpoints';

/** Subset API Google Identity Services yang dipakai. */
interface GoogleAccountsId {
  initialize(options: {
    client_id: string;
    callback: (response: { credential: string }) => void;
    ux_mode?: 'popup' | 'redirect';
    auto_select?: boolean;
    cancel_on_tap_outside?: boolean;
  }): void;
  renderButton(
    parent: HTMLElement,
    options: {
      type?: 'standard' | 'icon';
      theme?: 'outline' | 'filled_blue' | 'filled_black';
      size?: 'large' | 'medium' | 'small';
      text?: 'signin_with' | 'signup_with' | 'continue_with';
      shape?: 'rectangular' | 'pill';
      width?: number;
      locale?: string;
    },
  ): void;
}

declare global {
  interface Window {
    google?: { accounts: { id: GoogleAccountsId } };
  }
}

const SCRIPT_SRC = 'https://accounts.google.com/gsi/client';
let scriptPromise: Promise<void> | null = null;

/** Memuat skrip Google Identity Services sekali saja. */
function loadGoogleScript(): Promise<void> {
  if (window.google?.accounts?.id) return Promise.resolve();
  scriptPromise ??= new Promise<void>((resolve, reject) => {
    const script = document.createElement('script');
    script.src = SCRIPT_SRC;
    script.async = true;
    script.defer = true;
    script.onload = () => resolve();
    script.onerror = () => {
      scriptPromise = null;
      reject(new Error('Google script failed to load'));
    };
    document.head.appendChild(script);
  });
  return scriptPromise;
}

interface GoogleSignInProps {
  /** Teks tombol: "Masuk dengan Google" atau "Daftar dengan Google". */
  mode: 'signin' | 'signup';
  onCredential: (credential: string) => void;
  disabled?: boolean;
}

/**
 * Tombol resmi "Sign in with Google". Client ID diambil dari backend (`GET /api/auth/config`)
 * sehingga hanya perlu diatur di satu tempat (GOOGLE_CLIENT_ID di backend/.env).
 */
export function GoogleSignIn({ mode, onCredential, disabled }: GoogleSignInProps) {
  const container = useRef<HTMLDivElement>(null);
  const callback = useRef(onCredential);
  callback.current = onCredential;
  const [loadError, setLoadError] = useState(false);
  const config = useQuery({
    queryKey: ['auth', 'config'],
    queryFn: ({ signal }) => authApi.config(signal),
    staleTime: Infinity,
  });
  const clientId = config.data?.googleClientId ?? null;

  useEffect(() => {
    if (!clientId || !container.current) return;
    let cancelled = false;
    loadGoogleScript()
      .then(() => {
        const gis = window.google?.accounts.id;
        if (cancelled || !gis || !container.current) return;
        gis.initialize({
          client_id: clientId,
          callback: (res) => callback.current(res.credential),
          ux_mode: 'popup',
          cancel_on_tap_outside: true,
        });
        container.current.innerHTML = '';
        gis.renderButton(container.current, {
          type: 'standard',
          theme: 'filled_black',
          size: 'large',
          shape: 'rectangular',
          text: mode === 'signup' ? 'signup_with' : 'continue_with',
          width: Math.min(360, container.current.clientWidth || 360),
          locale: 'id',
        });
      })
      .catch(() => !cancelled && setLoadError(true));
    return () => {
      cancelled = true;
    };
  }, [clientId, mode]);

  if (config.isPending) return <div className="h-10 animate-pulse rounded bg-ink-700/70" aria-hidden />;
  if (!clientId) {
    return (
      <p className="rounded border border-dashed border-white/15 px-3 py-2 text-center text-xs text-mist-500">
        Login dengan Google belum diaktifkan di server (atur <code className="text-mist-400">GOOGLE_CLIENT_ID</code>).
      </p>
    );
  }
  if (loadError) {
    return (
      <p className="rounded bg-white/5 px-3 py-2 text-center text-xs text-mist-400" role="alert">
        Tombol Google tidak dapat dimuat. Periksa koneksi internet lalu muat ulang halaman.
      </p>
    );
  }
  return (
    <div
      ref={container}
      className={`flex min-h-10 justify-center ${disabled ? 'pointer-events-none opacity-50' : ''}`}
      aria-label={mode === 'signup' ? 'Daftar dengan Google' : 'Masuk dengan Google'}
    />
  );
}
