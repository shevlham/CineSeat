//! Konfigurasi layout auditorium (disimpan sebagai JSON di `auditorium_layouts.config`)
//! dan kursi hasil generator. Lihat docs/architecture.md §7.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SeatCategory {
    Regular,
    Premium,
    Vip,
}

impl SeatCategory {
    pub const ALL: [SeatCategory; 3] = [Self::Regular, Self::Premium, Self::Vip];

    /// Nilai ENUM di MySQL.
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Regular => "REGULAR",
            Self::Premium => "PREMIUM",
            Self::Vip => "VIP",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Aisle {
    /// Kolom (berbasis 1) yang setelahnya disisipkan celah aisle.
    pub after_column: u32,
    pub width: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RowCategory {
    pub rows: Vec<String>,
    pub category: SeatCategory,
}

/// Pengali harga per kategori kursi (harga kursi = `base_price × pengali`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CategoryPricing {
    #[serde(rename = "REGULAR")]
    pub regular: f64,
    #[serde(rename = "PREMIUM")]
    pub premium: f64,
    #[serde(rename = "VIP")]
    pub vip: f64,
}

impl CategoryPricing {
    pub fn multiplier(&self, category: SeatCategory) -> f64 {
        match category {
            SeatCategory::Regular => self.regular,
            SeatCategory::Premium => self.premium,
            SeatCategory::Vip => self.vip,
        }
    }
}

impl Default for CategoryPricing {
    fn default() -> Self {
        Self {
            regular: 1.0,
            premium: 1.25,
            vip: 1.6,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LayoutConfig {
    pub rows: u32,
    pub columns: u32,
    pub seat_spacing_x: f64,
    pub row_spacing: f64,
    #[serde(default)]
    pub row_rise: f64,
    pub first_row_distance: f64,
    #[serde(default)]
    pub aisles: Vec<Aisle>,
    #[serde(default)]
    pub curvature_radius: Option<f64>,
    pub screen_position: Vec3,
    pub screen_width: f64,
    pub screen_height: f64,
    #[serde(default)]
    pub row_categories: Vec<RowCategory>,
    #[serde(default)]
    pub disabled_seats: Vec<String>,
    #[serde(default)]
    pub category_pricing: CategoryPricing,
}

/// Satu kursi hasil generator; dipetakan 1:1 ke baris tabel `seats`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedSeat {
    pub row_label: String,
    pub seat_number: u32,
    pub label: String,
    pub category: SeatCategory,
    pub position: Vec3,
    pub rotation_y: f64,
    pub is_active: bool,
}
