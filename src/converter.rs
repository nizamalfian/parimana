use crate::unit::Unit;
use anyhow::{Result, bail};

/// Convert `value` from `origin` to `target` unit
/// Strategy: convert first to basic unit, then target unit
/// Temperature basic unit is Celcius.
pub fn convert(value: f64, from: Unit, to: Unit) -> Result<f64> {
    if from.category() != to.category() {
        bail!(
            "[ERROR] cannot convert different category: [{}] {} -> [{}] {}",
            from.category().name(),
            from.name(),
            to.category().name(),
            to.name(),
        )
    }
    let base = to_base(value, from);
    Ok(from_base(base, to))
}

const METER_PER_CM: f64 = 0.01;
const METER_PER_INCH: f64 = 0.0254;
const METER_PER_KM: f64 = 1000.0;
const METER_PER_MILE: f64 = 1609.344;

/// Any unit -> basic unit
fn to_base(value: f64, unit: Unit) -> f64 {
    match unit {
        Unit::Celcius => value,
        Unit::Fahrenheit => (value - 32.0) * 5.0 / 9.0,
        Unit::Kelvin => value - 273.15,
        Unit::Cm => value * METER_PER_CM,
        Unit::Inch => value * METER_PER_INCH,
        Unit::Km => value * METER_PER_KM,
        Unit::Miles => value * METER_PER_MILE,
    }
}

/// Basic unit, any unit
fn from_base(base: f64, unit: Unit) -> f64 {
    match unit {
        Unit::Celcius => base,
        Unit::Fahrenheit => base * 9.0 / 5.0 + 32.0,
        Unit::Kelvin => base + 273.15,
        Unit::Cm => base / METER_PER_CM,
        Unit::Inch => base / METER_PER_INCH,
        Unit::Km => base / METER_PER_KM,
        Unit::Miles => base / METER_PER_MILE,
    }
}

/// Format a number to string, with 4 decimals, and trim trailing zeros
pub fn format_number(value: f64) -> String {
    // ` 0.0` changes -0.0 to 0.0
    let text = format!("{:.*}", decimals_for(value), value + 0.0);
    let trimmed = text.trim_end_matches('0');
    let text = if trimmed.ends_with('.') {
        format!("{trimmed}0")
    } else {
        trimmed.to_string()
    };
    // Small negative numeric can be rounded as "-0.0"
    if text == "-0.0" {
        "0.0".to_string()
    } else {
        text
    }
}

// Determine how many decimals to show for a number
fn decimals_for(value: f64) -> usize {
    let abs = value.abs();
    if abs == 0.0 || abs >= 1.0 {
        return 4;
    }
    let leading_zeros = (-abs.log10()).floor() as usize;
    (6 + leading_zeros).min(12)
}

/// Format a conversion result as a string, e.g. "100.0 °C = 212.0 °F"
pub fn format_conversion(value: f64, from: Unit, result: f64, to: Unit) -> String {
    format!(
        "{} {} = {} {}",
        format_number(value),
        from.symbol(),
        format_number(result),
        to.symbol(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn Celcius_to_fahrenheit() {
        assert_close(
            convert(100.0, Unit::Celcius, Unit::Fahrenheit).unwrap(),
            212.0,
        );
        assert_close(
            convert(-40.0, Unit::Celcius, Unit::Fahrenheit).unwrap(),
            -40.0,
        );
    }

    #[test]
    fn kelvin_to_Celcius() {
        assert_close(convert(273.15, Unit::Kelvin, Unit::Celcius).unwrap(), 0.0);
    }

    #[test]
    fn fahrenheit_to_kelvin() {
        assert_close(
            convert(32.0, Unit::Fahrenheit, Unit::Kelvin).unwrap(),
            273.15,
        );
        assert_close(
            convert(212.0, Unit::Fahrenheit, Unit::Kelvin).unwrap(),
            373.15,
        );
    }

    #[test]
    fn same_unit_returns_same_value() {
        assert_close(convert(42.5, Unit::Kelvin, Unit::Kelvin).unwrap(), 42.5);
    }

    #[test]
    fn cm_to_km_and_inch() {
        assert_close(convert(16000.0, Unit::Cm, Unit::Km).unwrap(), 0.16);
        assert_close(
            convert(100.0, Unit::Cm, Unit::Inch).unwrap(),
            39.370_078_740_157_48,
        );
    }

    #[test]
    fn miles_to_km() {
        assert_close(convert(1.0, Unit::Miles, Unit::Km).unwrap(), 1.609_344);
    }

    #[test]
    fn cross_category_conversion_is_an_error() {
        let err = convert(87.0, Unit::Cm, Unit::Celcius).unwrap_err();
        assert_eq!(
            err.to_string(),
            "[ERROR] cannot convert different category: [length] cm -> [temperature] celsius"
        );
    }

    #[test]
    fn format_number_keeps_one_decimal_for_whole_numbers() {
        assert_eq!(format_number(100.0), "100.0");
        assert_eq!(format_number(-40.0), "-40.0");
    }

    #[test]
    fn format_number_rounds_to_four_decimals_and_trims_zeros() {
        assert_eq!(format_number(0.16), "0.16");
        assert_eq!(format_number(39.370_078_740_157_48), "39.3701");
        assert_eq!(format_number(21.0 + 273.15), "294.15");
    }

    #[test]
    fn format_number_keeps_small_values_visible() {
        assert_eq!(format_number(0.00001), "0.00001");
        assert_eq!(format_number(-0.00001), "-0.00001");
        assert_eq!(format_number(0.16231), "0.16231");
        assert_eq!(format_number(1.0 / 3000.0), "0.000333333");
    }

    #[test]
    fn format_number_never_prints_negative_zero() {
        assert_eq!(format_number(-0.0), "0.0");
        assert_eq!(format_number(-1e-14), "0.0");
    }

    #[test]
    fn format_conversion_matches_spec_example() {
        assert_eq!(
            format_conversion(100.0, Unit::Celcius, 212.0, Unit::Fahrenheit),
            "100.0 °C = 212.0 °F"
        );
        assert_eq!(
            format_conversion(273.15, Unit::Kelvin, 0.0, Unit::Celcius),
            "273.15 K = 0.0 °C"
        );
        assert_eq!(
            format_conversion(16000.0, Unit::Cm, 0.16, Unit::Km),
            "16000.0 cm = 0.16 km"
        );
    }
}
