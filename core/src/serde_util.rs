//! Reading the C# Money Grove's JSON: amounts as exact numbers, and null where a list or object was expected.

use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer};

/// A missing value or null becomes the default, as the C# Money Grove's FixUp does.
pub fn or_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

/// Amounts, written as exact JSON numbers (812.45), as .NET writes decimals. A null reads as 0.
pub mod dec {
    use super::*;
    use serde::Serializer;

    pub fn serialize<S: Serializer>(v: &Decimal, s: S) -> Result<S::Ok, S::Error> {
        rust_decimal::serde::arbitrary_precision::serialize(v, s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Decimal, D::Error> {
        Ok(rust_decimal::serde::arbitrary_precision_option::deserialize(d)?.unwrap_or(Decimal::ZERO))
    }
}

pub mod dec_opt {
    use super::*;
    use serde::Serializer;

    pub fn serialize<S: Serializer>(v: &Option<Decimal>, s: S) -> Result<S::Ok, S::Error> {
        rust_decimal::serde::arbitrary_precision_option::serialize(v, s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Decimal>, D::Error> {
        rust_decimal::serde::arbitrary_precision_option::deserialize(d)
    }
}

/// C#'s Math.Round(x, 2): to even at the midpoint (banker's rounding).
pub fn round2(v: Decimal) -> Decimal {
    v.round_dp_with_strategy(2, rust_decimal::RoundingStrategy::MidpointNearestEven)
}

/// Case-insensitive ordering, like StringComparer.CurrentCultureIgnoreCase for everyday words.
pub fn cmp_ci(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_lowercase().cmp(&b.to_lowercase())
}

pub fn eq_ci(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// C#'s (decimal)someDouble: the double rounded to 15 significant digits.
pub fn dec_from_f64(v: f64) -> Decimal {
    if !v.is_finite() {
        return Decimal::ZERO;
    }
    Decimal::from_scientific(&format!("{v:.14e}")).map(|d| d.normalize()).unwrap_or(Decimal::ZERO)
}
