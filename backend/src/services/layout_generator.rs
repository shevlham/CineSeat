//! Generator layout auditorium prosedural: dari `LayoutConfig` menjadi daftar kursi dengan
//! koordinat 3D. Algoritma dijelaskan di docs/architecture.md §7.3.
//!
//! Fungsi di sini murni (tanpa I/O) sehingga hasilnya deterministik dan mudah diuji.
//! Port TypeScript untuk pratinjau editor (Fase 6) harus menghasilkan output yang sama
//! untuk fixture di `docs/fixtures/`.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::json;

use crate::models::layout::{GeneratedSeat, LayoutConfig, SeatCategory, Vec3};
use crate::utils::AppError;

pub const MAX_ROWS: u32 = 40;
pub const MAX_COLUMNS: u32 = 50;

/// Error validasi per field, mis. `{"rows": ["must be between 1 and 40"]}`.
#[derive(Debug, Default, PartialEq)]
pub struct LayoutErrors(pub BTreeMap<String, Vec<String>>);

impl LayoutErrors {
    fn add(&mut self, field: &str, message: impl Into<String>) {
        self.0
            .entry(field.to_owned())
            .or_default()
            .push(message.into());
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl From<LayoutErrors> for AppError {
    fn from(e: LayoutErrors) -> Self {
        AppError::Validation(json!(e.0))
    }
}

/// Label baris: 0 → "A", 25 → "Z", 26 → "AA", 27 → "AB", ...
pub fn row_label(index: u32) -> String {
    let mut n = index + 1;
    let mut label = Vec::new();
    while n > 0 {
        let rem = (n - 1) % 26;
        label.push(b'A' + rem as u8);
        n = (n - 1) / 26;
    }
    label.reverse();
    String::from_utf8(label).expect("ASCII")
}

fn finite_positive(errors: &mut LayoutErrors, field: &str, value: f64, max: f64) {
    if !value.is_finite() || value <= 0.0 || value > max {
        errors.add(field, format!("must be greater than 0 and at most {max}"));
    }
}

/// Memvalidasi konfigurasi. Semua error dikumpulkan sekaligus agar admin bisa
/// memperbaiki semuanya dalam satu kali simpan.
pub fn validate(config: &LayoutConfig) -> Result<(), LayoutErrors> {
    let mut errors = LayoutErrors::default();

    if !(1..=MAX_ROWS).contains(&config.rows) {
        errors.add("rows", format!("must be between 1 and {MAX_ROWS}"));
    }
    if !(1..=MAX_COLUMNS).contains(&config.columns) {
        errors.add("columns", format!("must be between 1 and {MAX_COLUMNS}"));
    }
    finite_positive(&mut errors, "seatSpacingX", config.seat_spacing_x, 10.0);
    finite_positive(&mut errors, "rowSpacing", config.row_spacing, 10.0);
    finite_positive(
        &mut errors,
        "firstRowDistance",
        config.first_row_distance,
        100.0,
    );
    finite_positive(&mut errors, "screenWidth", config.screen_width, 100.0);
    finite_positive(&mut errors, "screenHeight", config.screen_height, 50.0);
    if !config.row_rise.is_finite() || !(0.0..=2.0).contains(&config.row_rise) {
        errors.add("rowRise", "must be between 0 and 2");
    }
    let p = config.screen_position;
    if ![p.x, p.y, p.z]
        .iter()
        .all(|v| v.is_finite() && v.abs() <= 1000.0)
    {
        errors.add(
            "screenPosition",
            "coordinates must be finite and within ±1000",
        );
    }

    let mut seen_aisles = HashSet::new();
    for aisle in &config.aisles {
        if aisle.after_column < 1 || aisle.after_column >= config.columns {
            errors.add(
                "aisles",
                format!(
                    "afterColumn {} must be between 1 and {}",
                    aisle.after_column,
                    config.columns.saturating_sub(1)
                ),
            );
        }
        if !aisle.width.is_finite() || aisle.width <= 0.0 || aisle.width > 10.0 {
            errors.add("aisles", "width must be greater than 0 and at most 10");
        }
        if !seen_aisles.insert(aisle.after_column) {
            errors.add(
                "aisles",
                format!("duplicate afterColumn {}", aisle.after_column),
            );
        }
    }

    if let Some(r) = config.curvature_radius {
        let half_width = total_width(config) / 2.0;
        if !r.is_finite() || r <= half_width || r > 1000.0 {
            errors.add(
                "curvatureRadius",
                format!("must be greater than half the seating width ({half_width:.2}) and at most 1000"),
            );
        }
    }

    let valid_rows: HashSet<String> = (0..config.rows.min(MAX_ROWS)).map(row_label).collect();
    let mut categorised = HashSet::new();
    for rc in &config.row_categories {
        for row in &rc.rows {
            if !valid_rows.contains(row) {
                errors.add("rowCategories", format!("row {row} does not exist"));
            } else if !categorised.insert(row.clone()) {
                errors.add(
                    "rowCategories",
                    format!("row {row} is assigned more than once"),
                );
            }
        }
    }

    for label in &config.disabled_seats {
        if !seat_label_exists(config, label) {
            errors.add("disabledSeats", format!("seat {label} does not exist"));
        }
    }

    for category in SeatCategory::ALL {
        let m = config.category_pricing.multiplier(category);
        if !m.is_finite() || m <= 0.0 || m > 10.0 {
            errors.add(
                "categoryPricing",
                format!(
                    "{} multiplier must be greater than 0 and at most 10",
                    category.as_db()
                ),
            );
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn seat_label_exists(config: &LayoutConfig, label: &str) -> bool {
    let split = label.find(|c: char| c.is_ascii_digit());
    let Some(split) = split else { return false };
    let (row, number) = label.split_at(split);
    let Ok(number) = number.parse::<u32>() else {
        return false;
    };
    (1..=config.columns).contains(&number)
        && (0..config.rows.min(MAX_ROWS)).any(|r| row_label(r) == row)
}

fn total_width(config: &LayoutConfig) -> f64 {
    let gaps: f64 = config.aisles.iter().map(|a| a.width).sum();
    f64::from(config.columns.saturating_sub(1)) * config.seat_spacing_x + gaps
}

fn round_to(value: f64, decimals: i32) -> f64 {
    let factor = 10f64.powi(decimals);
    let rounded = (value * factor).round() / factor;
    // Hindari "-0.0" pada output JSON/DB.
    if rounded == 0.0 {
        0.0
    } else {
        rounded
    }
}

/// Memvalidasi lalu membangkitkan semua kursi, urut baris (A dulu) lalu nomor kursi.
///
/// Koordinat: meter, `+y` ke atas, layar di `screenPosition` menghadap `+z`.
/// Baris A paling dekat layar; kursi nomor 1 berada di sisi kiri saat menghadap layar (`-x`).
pub fn generate(config: &LayoutConfig) -> Result<Vec<GeneratedSeat>, LayoutErrors> {
    validate(config)?;

    let screen = config.screen_position;
    let width = total_width(config);
    let disabled: HashSet<&str> = config.disabled_seats.iter().map(String::as_str).collect();
    let categories: HashMap<&str, SeatCategory> = config
        .row_categories
        .iter()
        .flat_map(|rc| rc.rows.iter().map(move |r| (r.as_str(), rc.category)))
        .collect();

    let mut seats = Vec::with_capacity((config.rows * config.columns) as usize);
    for r in 0..config.rows {
        let row = row_label(r);
        let category = categories
            .get(row.as_str())
            .copied()
            .unwrap_or(SeatCategory::Regular);
        let z_row = screen.z + config.first_row_distance + f64::from(r) * config.row_spacing;
        let y = f64::from(r) * config.row_rise;

        for c in 0..config.columns {
            let column = c + 1;
            let aisle_offset: f64 = config
                .aisles
                .iter()
                .filter(|a| a.after_column <= c)
                .map(|a| a.width)
                .sum();
            let flat_x = f64::from(c) * config.seat_spacing_x + aisle_offset - width / 2.0;

            let (x, z) = match config.curvature_radius {
                Some(radius) => {
                    let theta = flat_x / radius;
                    (
                        screen.x + radius * theta.sin(),
                        z_row - radius * (1.0 - theta.cos()),
                    )
                }
                None => (screen.x + flat_x, z_row),
            };

            // Sumbu lokal +z model kursi = arah hadap; arahkan ke tengah layar.
            let rotation_y = (screen.x - x).atan2(screen.z - z);
            let label = format!("{row}{column}");

            seats.push(GeneratedSeat {
                is_active: !disabled.contains(label.as_str()),
                row_label: row.clone(),
                seat_number: column,
                label,
                category,
                position: Vec3 {
                    x: round_to(x, 3),
                    y: round_to(y, 3),
                    z: round_to(z, 3),
                },
                rotation_y: round_to(rotation_y, 5),
            });
        }
    }
    Ok(seats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::layout::{Aisle, CategoryPricing, RowCategory};
    use std::f64::consts::PI;

    fn base() -> LayoutConfig {
        LayoutConfig {
            rows: 8,
            columns: 12,
            seat_spacing_x: 1.2,
            row_spacing: 1.8,
            row_rise: 0.35,
            first_row_distance: 6.0,
            aisles: vec![],
            curvature_radius: None,
            screen_position: Vec3 {
                x: 0.0,
                y: 4.0,
                z: -12.0,
            },
            screen_width: 14.0,
            screen_height: 6.0,
            row_categories: vec![],
            disabled_seats: vec![],
            category_pricing: CategoryPricing::default(),
        }
    }

    fn seat<'a>(seats: &'a [GeneratedSeat], label: &str) -> &'a GeneratedSeat {
        seats.iter().find(|s| s.label == label).unwrap()
    }

    #[test]
    fn row_labels_continue_past_z() {
        assert_eq!(row_label(0), "A");
        assert_eq!(row_label(25), "Z");
        assert_eq!(row_label(26), "AA");
        assert_eq!(row_label(27), "AB");
        assert_eq!(row_label(51), "AZ");
        assert_eq!(row_label(52), "BA");
    }

    #[test]
    fn generates_rows_times_columns_with_unique_labels() {
        let seats = generate(&base()).unwrap();
        assert_eq!(seats.len(), 96);
        let labels: HashSet<_> = seats.iter().map(|s| s.label.clone()).collect();
        assert_eq!(labels.len(), 96);
        assert_eq!(seats[0].label, "A1");
        assert_eq!(seats[95].label, "H12");
    }

    #[test]
    fn layout_is_symmetric_and_centred_on_screen() {
        let seats = generate(&base()).unwrap();
        let a1 = seat(&seats, "A1");
        let a12 = seat(&seats, "A12");
        assert!((a1.position.x + a12.position.x).abs() < 1e-9);
        assert!(a1.position.x < a12.position.x, "seat 1 is on the left (-x)");
        assert!((a12.position.x - a1.position.x - 11.0 * 1.2).abs() < 1e-9);
    }

    #[test]
    fn rows_step_back_and_rise() {
        let seats = generate(&base()).unwrap();
        let a = seat(&seats, "A6");
        let b = seat(&seats, "B6");
        let h = seat(&seats, "H6");
        assert_eq!(a.position.z, -6.0);
        assert!((b.position.z - a.position.z - 1.8).abs() < 1e-9);
        assert_eq!(a.position.y, 0.0);
        assert!((h.position.y - 7.0 * 0.35).abs() < 1e-9);
    }

    #[test]
    fn every_seat_faces_the_screen_centre() {
        let cfg = base();
        for s in generate(&cfg).unwrap() {
            let dir_x = cfg.screen_position.x - s.position.x;
            let dir_z = cfg.screen_position.z - s.position.z;
            let len = (dir_x * dir_x + dir_z * dir_z).sqrt();
            // Arah hadap = rotasi sumbu +z sebesar rotation_y terhadap +y.
            let (fx, fz) = (s.rotation_y.sin(), s.rotation_y.cos());
            let dot = (fx * dir_x + fz * dir_z) / len;
            assert!(
                dot > 0.99999,
                "{} does not face the screen (dot={dot})",
                s.label
            );
        }
    }

    #[test]
    fn centre_seat_rotation_is_pi() {
        let mut cfg = base();
        cfg.columns = 3;
        let seats = generate(&cfg).unwrap();
        assert!((seat(&seats, "A2").rotation_y.abs() - PI).abs() < 1e-4);
    }

    #[test]
    fn aisles_insert_gaps_after_given_columns() {
        let mut cfg = base();
        cfg.aisles = vec![Aisle {
            after_column: 4,
            width: 1.4,
        }];
        let seats = generate(&cfg).unwrap();
        let gap = seat(&seats, "A5").position.x - seat(&seats, "A4").position.x;
        let normal = seat(&seats, "A4").position.x - seat(&seats, "A3").position.x;
        assert!((gap - (1.2 + 1.4)).abs() < 1e-9);
        assert!((normal - 1.2).abs() < 1e-9);
        // Tetap simetris terhadap sumbu layar.
        assert!((seat(&seats, "A1").position.x + seat(&seats, "A12").position.x).abs() < 1e-9);
    }

    #[test]
    fn curved_rows_bend_side_seats_towards_the_screen() {
        let mut cfg = base();
        cfg.curvature_radius = Some(20.0);
        let seats = generate(&cfg).unwrap();
        let side = seat(&seats, "A1");
        let centre_z = -6.0;
        assert!(
            side.position.z < centre_z,
            "side seat should be closer to the screen"
        );
        assert!((side.position.x + seat(&seats, "A12").position.x).abs() < 1e-9);
    }

    #[test]
    fn categories_and_disabled_seats_are_applied() {
        let mut cfg = base();
        cfg.row_categories = vec![
            RowCategory {
                rows: vec!["G".into()],
                category: SeatCategory::Premium,
            },
            RowCategory {
                rows: vec!["H".into()],
                category: SeatCategory::Vip,
            },
        ];
        cfg.disabled_seats = vec!["A1".into(), "A12".into()];
        let seats = generate(&cfg).unwrap();
        assert_eq!(seat(&seats, "A5").category, SeatCategory::Regular);
        assert_eq!(seat(&seats, "G5").category, SeatCategory::Premium);
        assert_eq!(seat(&seats, "H5").category, SeatCategory::Vip);
        assert!(!seat(&seats, "A1").is_active);
        assert!(!seat(&seats, "A12").is_active);
        assert_eq!(seats.iter().filter(|s| s.is_active).count(), 94);
    }

    #[test]
    fn validation_collects_all_errors() {
        let mut cfg = base();
        cfg.rows = 0;
        cfg.row_spacing = -1.0;
        cfg.aisles = vec![Aisle {
            after_column: 12,
            width: 1.0,
        }];
        cfg.disabled_seats = vec!["Z99".into()];
        cfg.row_categories = vec![RowCategory {
            rows: vec!["Q".into()],
            category: SeatCategory::Vip,
        }];
        cfg.category_pricing.vip = 0.0;
        cfg.curvature_radius = Some(1.0);
        let errors = validate(&cfg).unwrap_err().0;
        for field in [
            "rows",
            "rowSpacing",
            "aisles",
            "disabledSeats",
            "rowCategories",
            "categoryPricing",
            "curvatureRadius",
        ] {
            assert!(
                errors.contains_key(field),
                "missing error for {field}: {errors:?}"
            );
        }
    }

    #[test]
    fn rejects_non_finite_numbers() {
        let mut cfg = base();
        cfg.row_spacing = f64::NAN;
        cfg.screen_position.z = f64::INFINITY;
        let errors = validate(&cfg).unwrap_err().0;
        assert!(errors.contains_key("rowSpacing"));
        assert!(errors.contains_key("screenPosition"));
    }

    #[test]
    fn config_json_uses_camel_case_and_rejects_unknown_fields() {
        let json = r#"{"rows":2,"columns":3,"seatSpacingX":1.2,"rowSpacing":1.8,
            "firstRowDistance":6,"screenPosition":{"x":0,"y":4,"z":-12},
            "screenWidth":14,"screenHeight":6}"#;
        let cfg: LayoutConfig = serde_json::from_str(json).unwrap();
        assert_eq!(cfg.category_pricing, CategoryPricing::default());
        assert_eq!(generate(&cfg).unwrap().len(), 6);

        let bad = json.replace("\"rows\":2", "\"rows\":2,\"oops\":1");
        assert!(serde_json::from_str::<LayoutConfig>(&bad).is_err());
    }

    /// Golden fixture: output generator harus sama persis dengan file `*.expected.json`.
    /// Port TS (Fase 6) diuji terhadap file yang sama. Perbarui dengan `UPDATE_GOLDEN=1 cargo test`.
    #[test]
    fn matches_golden_fixtures() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/fixtures");
        for name in [
            "layout-standard",
            "layout-stadium",
            "layout-premiere-curved",
        ] {
            let input = std::fs::read_to_string(dir.join(format!("{name}.json"))).unwrap();
            let cfg: LayoutConfig = serde_json::from_str(&input).unwrap();
            let actual = serde_json::to_string_pretty(&generate(&cfg).unwrap()).unwrap() + "\n";
            let expected_path = dir.join(format!("{name}.expected.json"));
            if std::env::var_os("UPDATE_GOLDEN").is_some() {
                std::fs::write(&expected_path, &actual).unwrap();
            }
            let expected = std::fs::read_to_string(&expected_path)
                .unwrap_or_else(|_| {
                    panic!("missing {expected_path:?}; run UPDATE_GOLDEN=1 cargo test")
                })
                .replace("\r\n", "\n");
            assert_eq!(actual, expected, "{name} differs from golden output");
        }
    }
}
