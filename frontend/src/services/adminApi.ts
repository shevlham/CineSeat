/** Endpoint khusus admin (butuh token dengan role ADMIN). */

import type { Booking, Cinema, CinemaDetail, DashboardStats, Genre, Movie, PageMeta, Showtime, Ticket, ValidationResultCode } from '@/types/api';
import type { LayoutConfig, Seat, SeatCategory } from '@/types/auditorium';
import { del, get, patch, post, put, qs, request } from './api';

export interface MovieInput {
  title: string;
  synopsis: string;
  durationMinutes: number;
  ageRating: string;
  releaseDate: string;
  status: string;
  director?: string;
  castMembers?: string;
  language?: string;
  posterUrl?: string;
  backdropUrl?: string;
  trailerUrl?: string;
  genreIds: number[];
}

export interface CinemaInput {
  name: string;
  address: string;
  city: string;
  description?: string;
  imageUrl?: string;
  isActive: boolean;
}

export interface LayoutWithSeats {
  layout: { id: number; auditoriumId: number; version: number; seatCount: number; config: LayoutConfig; createdAt: string };
  seats: Seat[];
  movedShowtimes?: number;
}

export const adminApi = {
  dashboard: (query: { from?: string; to?: string; cinemaId?: number }, signal?: AbortSignal) =>
    get<DashboardStats>(`/admin/dashboard${qs({ ...query })}`, signal),

  createGenre: (name: string) => post<Genre>('/genres', { name }),
  updateGenre: (id: number, name: string) => put<Genre>(`/genres/${id}`, { name }),
  deleteGenre: (id: number) => del(`/genres/${id}`),

  movies: async (query: { q?: string; status?: string; page?: number }, signal?: AbortSignal) => {
    const res = await request<Movie[]>(`/movies${qs({ ...query, pageSize: 20 })}`, { signal });
    return { movies: res.data, meta: res.meta as PageMeta };
  },
  createMovie: (body: MovieInput) => post<Movie>('/movies', body),
  updateMovie: (id: number, body: MovieInput) => put<Movie>(`/movies/${id}`, body),
  deleteMovie: (id: number) => del(`/movies/${id}`),

  cinemas: (signal?: AbortSignal) => get<Cinema[]>('/admin/cinemas', signal),
  cinema: (id: number, signal?: AbortSignal) => get<CinemaDetail>(`/cinemas/${id}`, signal),
  createCinema: (body: CinemaInput) => post<CinemaDetail>('/cinemas', body),
  updateCinema: (id: number, body: CinemaInput) => put<CinemaDetail>(`/cinemas/${id}`, body),
  deleteCinema: (id: number) => del(`/cinemas/${id}`),

  createAuditorium: (body: { cinemaId: number; name: string; format: string; layout: LayoutConfig }) =>
    post<LayoutWithSeats>('/auditoriums', body),
  updateAuditorium: (id: number, body: { name: string; format: string; isActive: boolean }) =>
    put(`/auditoriums/${id}`, body),
  layout: (auditoriumId: number, signal?: AbortSignal) =>
    get<LayoutWithSeats['layout']>(`/auditoriums/${auditoriumId}/layout`, signal),
  replaceLayout: (auditoriumId: number, config: LayoutConfig) =>
    put<LayoutWithSeats>(`/auditoriums/${auditoriumId}/layout`, config),
  patchSeat: (seatId: number, body: { category?: SeatCategory; isActive?: boolean }) => patch<Seat>(`/seats/${seatId}`, body),

  showtimes: (query: { cinemaId?: number; date?: string; status?: string }, signal?: AbortSignal) =>
    get<Showtime[]>(`/showtimes${qs({ ...query, includePast: true, limit: 500 })}`, signal),
  createShowtime: (body: { movieId: number; auditoriumId: number; startsAt: string; basePrice: string }) =>
    post<Showtime>('/showtimes', body),
  updateShowtime: (id: number, body: { movieId: number; startsAt: string; basePrice: string }) =>
    put<Showtime>(`/showtimes/${id}`, body),
  cancelShowtime: (id: number) => post<Showtime>(`/showtimes/${id}/cancel`, {}),

  bookings: async (query: { status?: string; cinemaId?: number; q?: string; page?: number }, signal?: AbortSignal) => {
    const res = await request<Booking[]>(`/admin/bookings${qs({ ...query, pageSize: 20 })}`, { signal });
    return { bookings: res.data, meta: res.meta as PageMeta };
  },
  cancelBooking: (id: number) => post<Booking>(`/bookings/${id}/cancel`, {}),

  validateTicket: (qrPayload: string, commit: boolean) =>
    post<{ result: ValidationResultCode; ticket: Ticket | null }>('/tickets/validate', { qrPayload, commit }),
};
