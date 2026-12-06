import { createContext, useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { setTokenProvider, setUnauthorizedHandler } from '@/services/api';
import { authApi } from '@/services/endpoints';
import type { AuthResponse, User } from '@/types/api';

const TOKEN_KEY = 'cineseat.token';

function readToken(): string | null {
  try {
    return localStorage.getItem(TOKEN_KEY);
  } catch {
    return null;
  }
}

function writeToken(token: string | null): void {
  try {
    if (token) localStorage.setItem(TOKEN_KEY, token);
    else localStorage.removeItem(TOKEN_KEY);
  } catch {
    // Storage tidak tersedia (mode privat); sesi tetap berjalan selama tab terbuka.
  }
}

export type AuthStatus = 'loading' | 'authenticated' | 'guest';

export interface AuthContextValue {
  user: User | null;
  status: AuthStatus;
  login: (email: string, password: string) => Promise<User>;
  register: (body: { email: string; password: string; fullName: string; phone?: string }) => Promise<User>;
  /** Masuk/daftar dengan ID token dari Google Identity Services. */
  loginWithGoogle: (credential: string) => Promise<User>;
  logout: () => void;
}

export const AuthContext = createContext<AuthContextValue | null>(null);

export function AuthProvider({ children }: { children: ReactNode }) {
  const queryClient = useQueryClient();
  const [token, setToken] = useState<string | null>(readToken);
  const tokenRef = useRef(token);
  tokenRef.current = token;

  const logout = useCallback(() => {
    writeToken(null);
    setToken(null);
    queryClient.removeQueries({ queryKey: ['auth'] });
  }, [queryClient]);

  // Token dibaca lewat ref agar request yang sedang berjalan selalu memakai nilai terbaru.
  useEffect(() => {
    setTokenProvider(() => tokenRef.current);
    setUnauthorizedHandler(logout);
  }, [logout]);

  const me = useQuery({
    queryKey: ['auth', 'me', token],
    queryFn: ({ signal }) => authApi.me(signal),
    enabled: token !== null,
    staleTime: 5 * 60_000,
    retry: false,
  });

  const accept = useCallback(
    (res: AuthResponse) => {
      writeToken(res.accessToken);
      tokenRef.current = res.accessToken;
      setToken(res.accessToken);
      queryClient.setQueryData(['auth', 'me', res.accessToken], res.user);
      return res.user;
    },
    [queryClient],
  );

  const value = useMemo<AuthContextValue>(() => {
    const user = token ? (me.data ?? null) : null;
    const status: AuthStatus = !token ? 'guest' : user ? 'authenticated' : me.isError ? 'guest' : 'loading';
    return {
      user,
      status,
      login: async (email, password) => accept(await authApi.login(email, password)),
      register: async (body) => accept(await authApi.register(body)),
      loginWithGoogle: async (credential) => accept(await authApi.google(credential)),
      logout,
    };
  }, [token, me.data, me.isError, accept, logout]);

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}
