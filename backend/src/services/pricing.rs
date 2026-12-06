//! Perhitungan harga. Uang selalu `Decimal` (2 desimal), tidak pernah float.

use std::collections::BTreeMap;
use std::str::FromStr;

use rust_decimal::{Decimal, RoundingStrategy};

use crate::models::layout::{CategoryPricing, SeatCategory};

/// Harga kursi = harga dasar × pengali kategori, dibulatkan ke 2 desimal (half-up).
pub fn seat_price(base: Decimal, multiplier: f64) -> Decimal {
    // `{}` pada f64 menghasilkan representasi terpendek (1.2 → "1.2"), jadi bebas galat biner.
    let m = Decimal::from_str(&format!("{multiplier}")).unwrap_or(Decimal::ONE);
    let mut price = (base * m).round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
    price.rescale(2);
    price
}

/// Harga ketiga kategori untuk sebuah jadwal tayang.
pub fn category_prices(base: Decimal, pricing: &CategoryPricing) -> BTreeMap<String, Decimal> {
    SeatCategory::ALL
        .iter()
        .map(|c| {
            (
                c.as_db().to_owned(),
                seat_price(base, pricing.multiplier(*c)),
            )
        })
        .collect()
}

pub fn multiplier_for(pricing: &CategoryPricing, category: &str) -> f64 {
    match category {
        "PREMIUM" => pricing.premium,
        "VIP" => pricing.vip,
        _ => pricing.regular,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prices_are_exact_and_two_decimals() {
        let base = Decimal::new(45_000, 0);
        assert_eq!(seat_price(base, 1.0).to_string(), "45000.00");
        assert_eq!(seat_price(base, 1.2).to_string(), "54000.00");
        assert_eq!(seat_price(base, 1.25).to_string(), "56250.00");
        assert_eq!(
            seat_price(Decimal::new(33_333, 2), 1.5).to_string(),
            "500.00"
        );
    }

    #[test]
    fn category_prices_cover_all_categories() {
        let prices = category_prices(Decimal::new(50_000, 0), &CategoryPricing::default());
        assert_eq!(prices["REGULAR"].to_string(), "50000.00");
        assert_eq!(prices["PREMIUM"].to_string(), "62500.00");
        assert_eq!(prices["VIP"].to_string(), "80000.00");
    }
}
