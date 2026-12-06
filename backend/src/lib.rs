//! CineSeat API — modular monolith.
//!
//! Pelapisan (lihat docs/architecture.md §3):
//! routes → middleware → handlers → services → repositories → MySQL

pub mod config;
pub mod db;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod repositories;
pub mod routes;
pub mod seed;
pub mod services;
pub mod state;
pub mod utils;

pub use state::AppState;
