/** Hook TanStack Query untuk data publik (katalog, bioskop, jadwal, peta kursi). */

import { keepPreviousData, useQuery } from '@tanstack/react-query';
import {
  catalogApi,
  cinemaApi,
  showtimeApi,
  type MovieQuery,
  type ShowtimeQuery,
} from '@/services/endpoints';

export function useGenres() {
  return useQuery({
    queryKey: ['genres'],
    queryFn: ({ signal }) => catalogApi.genres(signal),
    staleTime: 10 * 60_000,
  });
}

export function useMovies(query: MovieQuery) {
  return useQuery({
    queryKey: ['movies', query],
    queryFn: ({ signal }) => catalogApi.movies(query, signal),
    placeholderData: keepPreviousData,
  });
}

export function useMovie(slug: string | undefined) {
  return useQuery({
    queryKey: ['movie', slug],
    queryFn: ({ signal }) => catalogApi.movieBySlug(slug as string, signal),
    enabled: Boolean(slug),
  });
}

export function useCities() {
  return useQuery({
    queryKey: ['cities'],
    queryFn: ({ signal }) => cinemaApi.cities(signal),
    staleTime: 10 * 60_000,
  });
}

export function useCinemas(city?: string, q?: string) {
  return useQuery({
    queryKey: ['cinemas', city ?? '', q ?? ''],
    queryFn: ({ signal }) => cinemaApi.list(city || undefined, q || undefined, signal),
    placeholderData: keepPreviousData,
  });
}

export function useCinema(id: number) {
  return useQuery({
    queryKey: ['cinema', id],
    queryFn: ({ signal }) => cinemaApi.detail(id, signal),
    enabled: Number.isFinite(id) && id > 0,
  });
}

export function useShowtimes(query: ShowtimeQuery, enabled = true) {
  return useQuery({
    queryKey: ['showtimes', query],
    queryFn: ({ signal }) => showtimeApi.list(query, signal),
    enabled,
    staleTime: 30_000,
    placeholderData: keepPreviousData,
  });
}

export function useShowtime(id: number) {
  return useQuery({
    queryKey: ['showtime', id],
    queryFn: ({ signal }) => showtimeApi.detail(id, signal),
    enabled: Number.isFinite(id) && id > 0,
  });
}

/** Peta kursi di-refetch tiap 5 detik agar status kursi orang lain cepat terlihat. */
export function useSeatMap(id: number) {
  return useQuery({
    queryKey: ['seat-map', id],
    queryFn: ({ signal }) => showtimeApi.seats(id, signal),
    enabled: Number.isFinite(id) && id > 0,
    refetchInterval: 5_000,
    staleTime: 0,
  });
}
