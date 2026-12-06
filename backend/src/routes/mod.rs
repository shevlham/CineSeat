//! Tabel rute. Lihat docs/api-specification.md untuk kontrak setiap endpoint.
//! Semua endpoint Fase 1–9.

use axum::{
    routing::{get, patch, post},
    Router,
};

use crate::{
    handlers::{admin, auth, bookings, catalog, cinemas, health, not_found, showtimes},
    middleware, AppState,
};

pub fn build(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health::health))
        // Autentikasi
        .route("/auth/register", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route("/auth/google", post(auth::google))
        .route("/auth/config", get(auth::config))
        .route("/auth/me", get(auth::me))
        // Katalog
        .route(
            "/genres",
            get(catalog::list_genres).post(catalog::create_genre),
        )
        .route(
            "/genres/{id}",
            get(not_found)
                .put(catalog::update_genre)
                .delete(catalog::delete_genre),
        )
        .route(
            "/movies",
            get(catalog::list_movies).post(catalog::create_movie),
        )
        .route(
            "/movies/{id}",
            get(catalog::get_movie)
                .put(catalog::update_movie)
                .delete(catalog::delete_movie),
        )
        .route("/movies/slug/{slug}", get(catalog::get_movie_by_slug))
        // Bioskop & auditorium
        .route("/cities", get(cinemas::cities))
        .route("/cinemas", get(cinemas::list).post(cinemas::create))
        .route(
            "/cinemas/{id}",
            get(cinemas::get)
                .put(cinemas::update)
                .delete(cinemas::delete),
        )
        .route("/cinemas/{id}/auditoriums", get(cinemas::list_auditoriums))
        .route("/auditoriums", post(cinemas::create_auditorium))
        .route("/auditoriums/layout/preview", post(cinemas::preview_layout))
        .route(
            "/auditoriums/{id}",
            get(cinemas::get_auditorium).put(cinemas::update_auditorium),
        )
        .route(
            "/auditoriums/{id}/layout",
            get(cinemas::get_layout).put(cinemas::replace_layout),
        )
        .route("/auditoriums/{id}/seats", get(cinemas::auditorium_seats))
        .route("/seats/{id}", patch(cinemas::patch_seat))
        // Jadwal tayang
        .route("/showtimes", get(showtimes::list).post(showtimes::create))
        .route(
            "/showtimes/{id}",
            get(showtimes::get).put(showtimes::update),
        )
        .route("/showtimes/{id}/cancel", post(showtimes::cancel))
        .route("/showtimes/{id}/seats", get(showtimes::seat_map))
        // Booking, pembayaran simulasi, tiket
        .route("/bookings/hold", post(bookings::hold))
        .route("/bookings/{id}", get(bookings::get))
        .route("/bookings/{id}/confirm", post(bookings::confirm))
        .route("/bookings/{id}/cancel", post(bookings::cancel))
        .route("/users/me/bookings", get(bookings::my_bookings))
        .route("/payments/simulate", post(bookings::simulate_payment))
        .route("/payments/{id}", get(bookings::get_payment))
        .route("/tickets/validate", post(bookings::validate_ticket))
        .route("/tickets/{id}", get(bookings::get_ticket))
        // Admin
        .route("/admin/dashboard", get(admin::dashboard))
        .route("/admin/bookings", get(bookings::admin_bookings))
        .route("/admin/cinemas", get(admin::cinemas))
        .fallback(not_found);

    let router = Router::new().nest("/api", api);
    middleware::apply(router, &state.config).with_state(state)
}
