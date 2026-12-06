//! Bioskop, auditorium, layout, dan kursi (DTO API).

use chrono::{DateTime, Utc};
use rust_decimal::{prelude::ToPrimitive, Decimal};
use serde::{Deserialize, Serialize};

use crate::models::layout::{LayoutConfig, SeatCategory, Vec3};
use crate::repositories::auditoriums::{AuditoriumRow, LayoutRow, SeatRow};
use crate::utils::time::utc;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Cinema {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub address: String,
    pub city: String,
    pub description: Option<String>,
    pub image_url: Option<String>,
    pub is_active: bool,
    #[sqlx(default)]
    pub auditorium_count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CinemaDetail {
    #[serde(flatten)]
    pub cinema: Cinema,
    pub auditoriums: Vec<Auditorium>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CinemaInput {
    pub name: String,
    pub address: String,
    pub city: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Default, Deserialize)]
pub struct CinemaFilter {
    pub city: Option<String>,
    pub q: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Auditorium {
    pub id: u64,
    pub cinema_id: u64,
    pub name: String,
    pub format: String,
    pub capacity: u32,
    pub screen_width: Decimal,
    pub screen_height: Decimal,
    pub active_layout_id: Option<u64>,
    pub is_active: bool,
}

impl From<AuditoriumRow> for Auditorium {
    fn from(a: AuditoriumRow) -> Self {
        Self {
            id: a.id,
            cinema_id: a.cinema_id,
            name: a.name,
            format: a.format,
            capacity: a.capacity,
            screen_width: a.screen_width,
            screen_height: a.screen_height,
            active_layout_id: a.active_layout_id,
            is_active: a.is_active,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditoriumCreate {
    pub cinema_id: u64,
    pub name: String,
    #[serde(default = "default_format")]
    pub format: String,
    pub layout: LayoutConfig,
}

fn default_format() -> String {
    "REGULAR".into()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditoriumUpdate {
    pub name: String,
    pub format: String,
    pub is_active: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Layout {
    pub id: u64,
    pub auditorium_id: u64,
    pub version: u32,
    pub seat_count: u32,
    pub config: LayoutConfig,
    pub created_at: DateTime<Utc>,
}

impl From<LayoutRow> for Layout {
    fn from(l: LayoutRow) -> Self {
        Self {
            id: l.id,
            auditorium_id: l.auditorium_id,
            version: l.version,
            seat_count: l.seat_count,
            config: l.config.0,
            created_at: utc(l.created_at),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Seat {
    pub id: u64,
    pub row_label: String,
    pub seat_number: u16,
    pub label: String,
    pub category: String,
    pub position: Vec3,
    pub rotation_y: f64,
    pub is_active: bool,
}

impl From<SeatRow> for Seat {
    fn from(s: SeatRow) -> Self {
        let f = |d: Decimal| d.to_f64().unwrap_or_default();
        Self {
            id: s.id,
            row_label: s.row_label,
            seat_number: s.seat_number,
            label: s.label,
            category: s.category,
            position: Vec3 {
                x: f(s.pos_x),
                y: f(s.pos_y),
                z: f(s.pos_z),
            },
            rotation_y: f(s.rotation_y),
            is_active: s.is_active,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutWithSeats {
    pub layout: Layout,
    pub seats: Vec<Seat>,
    /// Jumlah jadwal tayang mendatang (tanpa booking) yang dipindah ke layout baru.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moved_showtimes: Option<u64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeatPatch {
    pub category: Option<SeatCategory>,
    pub is_active: Option<bool>,
}
