/** Tipe kontrak API — mencerminkan docs/api-specification.md. */

import type { LayoutConfig, ShowtimeSeat } from './auditorium';

export interface PageMeta {
  page: number;
  pageSize: number;
  total: number;
}

export interface ApiSuccess<T> {
  data: T;
  meta?: PageMeta;
}

export interface ApiErrorBody {
  error: {
    code: string;
    message: string;
    details?: unknown;
    requestId?: string;
  };
}

/** Nilai uang desimal dikirim sebagai string, mis. "50000.00". Jangan diubah ke float untuk menghitung total. */
export type Money = string;

/** Timestamp ISO-8601 UTC. */
export type IsoDateTime = string;

export type Role = 'CUSTOMER' | 'ADMIN';

export interface Health {
  status: 'ok';
  database: 'up' | 'down';
  instance: string;
  version: string;
}

export interface User {
  id: number;
  email: string;
  fullName: string;
  phone: string | null;
  role: Role;
  createdAt: IsoDateTime;
  /** false = akun dibuat lewat Google, tidak punya password lokal. */
  hasPassword: boolean;
  googleLinked: boolean;
}

export interface AuthResponse {
  accessToken: string;
  tokenType: 'Bearer';
  expiresIn: number;
  user: User;
}

export interface Genre {
  id: number;
  name: string;
  slug: string;
}

export type MovieStatus = 'COMING_SOON' | 'NOW_SHOWING' | 'ENDED';
export type AgeRating = 'SU' | '13+' | '17+' | '21+';

export interface Movie {
  id: number;
  title: string;
  slug: string;
  synopsis: string;
  durationMinutes: number;
  ageRating: AgeRating;
  releaseDate: string;
  status: MovieStatus;
  director: string | null;
  castMembers: string | null;
  language: string | null;
  posterUrl: string | null;
  backdropUrl: string | null;
  trailerUrl: string | null;
  genres: Genre[];
}

export interface Cinema {
  id: number;
  name: string;
  slug: string;
  address: string;
  city: string;
  description: string | null;
  imageUrl: string | null;
  isActive: boolean;
  auditoriumCount: number;
}

export interface Auditorium {
  id: number;
  cinemaId: number;
  name: string;
  format: string;
  capacity: number;
  screenWidth: string;
  screenHeight: string;
  activeLayoutId: number | null;
  isActive: boolean;
}

export interface CinemaDetail extends Cinema {
  auditoriums: Auditorium[];
}

export type SeatCategoryKey = 'REGULAR' | 'PREMIUM' | 'VIP';

export interface Showtime {
  id: number;
  movieId: number;
  auditoriumId: number;
  layoutId: number;
  startsAt: IsoDateTime;
  endsAt: IsoDateTime;
  basePrice: Money;
  status: 'SCHEDULED' | 'CANCELLED' | 'COMPLETED';
  categoryPrices: Record<SeatCategoryKey, Money>;
  totalSeats: number;
  availableSeats: number;
  movie: {
    id: number;
    title: string;
    slug: string;
    durationMinutes: number;
    ageRating: AgeRating;
    posterUrl: string | null;
    backdropUrl: string | null;
  };
  cinema: { id: number; name: string; city: string };
  auditorium: { id: number; name: string; format: string };
}

export interface SeatMap {
  showtimeId: number;
  layout: LayoutConfig;
  holdTtlSeconds: number;
  serverTime: IsoDateTime;
  seats: ShowtimeSeat[];
}

export type BookingStatus = 'HELD' | 'CONFIRMED' | 'CANCELLED' | 'EXPIRED';

export interface BookedSeat {
  seatId: number;
  label: string;
  category: SeatCategoryKey;
  price: Money;
}

export interface BookingShowtime {
  id: number;
  startsAt: IsoDateTime;
  endsAt: IsoDateTime;
  movie: { id: number; title: string; slug: string; ageRating: AgeRating; posterUrl: string | null };
  cinema: { id: number; name: string; city: string };
  auditorium: { id: number; name: string; format: string };
}

export interface TicketSummary {
  id: number;
  ticketCode: string;
  qrPayload: string;
  status: 'VALID' | 'USED' | 'VOID';
  seatId: number;
  seatLabel: string;
}

export interface Booking {
  id: number;
  bookingCode: string;
  status: BookingStatus;
  userId: number;
  showtime: BookingShowtime;
  seats: BookedSeat[];
  totalAmount: Money;
  expiresAt: IsoDateTime;
  confirmedAt: IsoDateTime | null;
  cancelledAt: IsoDateTime | null;
  createdAt: IsoDateTime;
  tickets: TicketSummary[];
}

export type PaymentMethod = 'SIM_CARD' | 'SIM_EWALLET' | 'SIM_VA';

export interface Payment {
  id: number;
  bookingId: number;
  paymentRef: string;
  amount: Money;
  method: PaymentMethod;
  status: 'SUCCEEDED' | 'FAILED';
  failureReason: string | null;
  processedAt: IsoDateTime;
}

export interface Ticket {
  id: number;
  ticketCode: string;
  qrPayload: string;
  status: 'VALID' | 'USED' | 'VOID';
  issuedAt: IsoDateTime;
  seat: { id: number; label: string; category: SeatCategoryKey };
  bookingId: number;
  bookingCode: string;
  showtime: BookingShowtime;
}

export type ValidationResultCode =
  | 'ACCEPTED'
  | 'VALID'
  | 'REJECTED_USED'
  | 'REJECTED_VOID'
  | 'REJECTED_NOT_TODAY'
  | 'REJECTED_INVALID';

export interface DashboardStats {
  from: string;
  to: string;
  revenue: Money;
  ticketsSold: number;
  bookingsConfirmed: number;
  bookingsCancelled: number;
  activeHolds: number;
  occupancyRate: number;
  showtimesInRange: number;
  revenueByDay: { date: string; revenue: Money; tickets: number }[];
  topMovies: { movieId: number; title: string; ticketsSold: number; revenue: Money }[];
  totals: { movies: number; cinemas: number; auditoriums: number; customers: number; upcomingShowtimes: number };
}
