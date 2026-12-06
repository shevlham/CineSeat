/** Fungsi pemanggil endpoint REST, dipakai oleh hook TanStack Query di `features/`. */

import type {
  Booking,
  Payment,
  PaymentMethod,
  Ticket,
  AuthResponse,
  Cinema,
  CinemaDetail,
  Genre,
  Movie,
  MovieStatus,
  PageMeta,
  SeatMap,
  Showtime,
  User,
} from '@/types/api';
import { get, post, qs, request } from './api';

export const authApi = {
  login: (email: string, password: string) => post<AuthResponse>('/auth/login', { email, password }),
  register: (body: { email: string; password: string; fullName: string; phone?: string }) =>
    post<AuthResponse>('/auth/register', body),
  me: (signal?: AbortSignal) => get<User>('/auth/me', signal),
  config: (signal?: AbortSignal) => get<{ googleClientId: string | null }>('/auth/config', signal),
  google: (credential: string) => post<AuthResponse>('/auth/google', { credential }),
};

export interface MovieQuery {
  status?: MovieStatus;
  genre?: string;
  q?: string;
  city?: string;
  page?: number;
  pageSize?: number;
}

export const catalogApi = {
  genres: (signal?: AbortSignal) => get<Genre[]>('/genres', signal),
  movies: async (query: MovieQuery, signal?: AbortSignal) => {
    const res = await request<Movie[]>(`/movies${qs({ ...query })}`, { signal });
    return { movies: res.data, meta: res.meta as PageMeta };
  },
  movieBySlug: (slug: string, signal?: AbortSignal) =>
    get<Movie>(`/movies/slug/${encodeURIComponent(slug)}`, signal),
};

export const cinemaApi = {
  cities: (signal?: AbortSignal) => get<string[]>('/cities', signal),
  list: (city?: string, q?: string, signal?: AbortSignal) => get<Cinema[]>(`/cinemas${qs({ city, q })}`, signal),
  detail: (id: number, signal?: AbortSignal) => get<CinemaDetail>(`/cinemas/${id}`, signal),
};

export interface ShowtimeQuery {
  movieId?: number;
  cinemaId?: number;
  city?: string;
  /** Tanggal lokal bioskop (WIB), YYYY-MM-DD. */
  date?: string;
  limit?: number;
}

export const showtimeApi = {
  list: (query: ShowtimeQuery, signal?: AbortSignal) => get<Showtime[]>(`/showtimes${qs({ ...query })}`, signal),
  detail: (id: number, signal?: AbortSignal) => get<Showtime>(`/showtimes/${id}`, signal),
  seats: (id: number, signal?: AbortSignal) => get<SeatMap>(`/showtimes/${id}/seats`, signal),
};

export const bookingApi = {
  hold: (showtimeId: number, seatIds: readonly number[]) =>
    post<Booking>('/bookings/hold', { showtimeId, seatIds }),
  get: (id: number, signal?: AbortSignal) => get<Booking>(`/bookings/${id}`, signal),
  cancel: (id: number) => post<Booking>(`/bookings/${id}/cancel`, {}),
  mine: async (page: number, status?: string, signal?: AbortSignal) => {
    const res = await request<Booking[]>(`/users/me/bookings${qs({ page, pageSize: 10, status })}`, { signal });
    return { bookings: res.data, meta: res.meta as PageMeta };
  },
  pay: async (bookingId: number, method: PaymentMethod, outcome: 'SUCCESS' | 'DECLINED', idempotencyKey: string) =>
    (
      await request<{ payment: Payment; booking: Booking }>('/payments/simulate', {
        method: 'POST',
        body: { bookingId, method, simulateOutcome: outcome },
        headers: { 'Idempotency-Key': idempotencyKey },
      })
    ).data,
  ticket: (id: number, signal?: AbortSignal) => get<Ticket>(`/tickets/${id}`, signal),
};
