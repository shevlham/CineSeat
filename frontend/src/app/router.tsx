import { createBrowserRouter } from 'react-router';
import { PageNotFound } from '@/components/ui';
import { AccountPage } from '@/pages/customer/AccountPage';
import { LoginPage, RegisterPage } from '@/pages/customer/AuthPages';
import { BookingDetailPage, MyBookingsPage } from '@/pages/customer/BookingPages';
import { CheckoutPage } from '@/pages/customer/CheckoutPage';
import { CinemaDetailPage } from '@/pages/customer/CinemaDetailPage';
import { CinemasPage } from '@/pages/customer/CinemasPage';
import { HomePage } from '@/pages/customer/HomePage';
import { MovieDetailPage } from '@/pages/customer/MovieDetailPage';
import { MoviesPage } from '@/pages/customer/MoviesPage';
import { ShowtimePage } from '@/pages/customer/ShowtimePage';
import { CustomerLayout } from './CustomerLayout';

/** Tabel rute: area customer (gaya layanan streaming) dan area admin terpisah dengan role guard. */
export const router = createBrowserRouter([
  { path: '/login', element: <LoginPage /> },
  { path: '/register', element: <RegisterPage /> },
  // Area admin dimuat terpisah (code splitting): pelanggan tidak mengunduh kode admin.
  {
    path: '/admin',
    lazy: async () => ({ Component: (await import('@/pages/admin/AdminLayout')).AdminLayout }),
    children: [
      { index: true, lazy: async () => ({ Component: (await import('@/pages/admin/AdminDashboardPage')).AdminDashboardPage }) },
      { path: 'movies', lazy: async () => ({ Component: (await import('@/pages/admin/AdminCatalogPages')).AdminMoviesPage }) },
      { path: 'genres', lazy: async () => ({ Component: (await import('@/pages/admin/AdminCatalogPages')).AdminGenresPage }) },
      { path: 'cinemas', lazy: async () => ({ Component: (await import('@/pages/admin/AdminCinemasPage')).AdminCinemasPage }) },
      { path: 'showtimes', lazy: async () => ({ Component: (await import('@/pages/admin/AdminOperationsPages')).AdminShowtimesPage }) },
      { path: 'bookings', lazy: async () => ({ Component: (await import('@/pages/admin/AdminOperationsPages')).AdminBookingsPage }) },
      { path: 'tickets', lazy: async () => ({ Component: (await import('@/pages/admin/AdminOperationsPages')).AdminTicketsPage }) },
    ],
  },
  {
    element: <CustomerLayout />,
    children: [
      { index: true, element: <HomePage /> },
      { path: 'movies', element: <MoviesPage /> },
      { path: 'movies/:slug', element: <MovieDetailPage /> },
      { path: 'cinemas', element: <CinemasPage /> },
      { path: 'cinemas/:id', element: <CinemaDetailPage /> },
      { path: 'showtimes/:id', element: <ShowtimePage /> },
      { path: 'checkout/:id', element: <CheckoutPage /> },
      { path: 'bookings/:id', element: <BookingDetailPage /> },
      { path: 'account', element: <AccountPage /> },
      { path: 'account/bookings', element: <MyBookingsPage /> },
      { path: '*', element: <PageNotFound /> },
    ],
  },
]);
