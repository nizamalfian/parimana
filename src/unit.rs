use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    Celcius,
    Fahrenheit,
    Kelvin,
    Cm,
    Inch,
    Km,
    Miles,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Temperature,
    Length,
}

impl Category {
    pub fn name(&self) -> &'static str {
        match self {
            Category::Temperature => "temperature",
            Category::Length => "length",
        }
    }
}

impl Unit {
    /// Change user's text input to 'Unit'.
    /// Return 'None' if unit is unknown.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_lowercase().as_str() {
            "celsius" => Some(Unit::Celcius),
            "fahrenheit" => Some(Unit::Fahrenheit),
            "kelvin" => Some(Unit::Kelvin),
            "cm" => Some(Unit::Cm),
            "inch" => Some(Unit::Inch),
            "km" => Some(Unit::Km),
            "miles" => Some(Unit::Miles),
            _ => None,
        }
    }

    /// List of all units, used for `list` command
    pub const ALL: [Unit; 7] = [
        Unit::Celcius,
        Unit::Fahrenheit,
        Unit::Kelvin,
        Unit::Cm,
        Unit::Inch,
        Unit::Km,
        Unit::Miles,
    ];

    /// Unit name, used at error message and `list` command
    pub fn name(&self) -> &'static str {
        match self {
            Unit::Celcius => "celsius",
            Unit::Fahrenheit => "fahrenheit",
            Unit::Kelvin => "kelvin",
            Unit::Cm => "cm",
            Unit::Inch => "inch",
            Unit::Km => "km",
            Unit::Miles => "miles",
        }
    }

    pub fn category(&self) -> Category {
        match self {
            Unit::Celcius | Unit::Fahrenheit | Unit::Kelvin => Category::Temperature,
            Unit::Cm | Unit::Inch | Unit::Km | Unit::Miles => Category::Length,
        }
    }

    /// Unit symbol, used when showing conversion result
    pub fn symbol(&self) -> &'static str {
        match self {
            Unit::Celcius => "°C",
            Unit::Fahrenheit => "°F",
            Unit::Kelvin => "K",
            Unit::Cm => "cm",
            Unit::Inch => "inch",
            Unit::Km => "km",
            Unit::Miles => "miles",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_name_recognizes_length_units() {
        assert_eq!(Unit::from_name("cm"), Some(Unit::Cm));
        assert_eq!(Unit::from_name("inch"), Some(Unit::Inch));
        assert_eq!(Unit::from_name("km"), Some(Unit::Km));
        assert_eq!(Unit::from_name("miles"), Some(Unit::Miles));
    }

    #[test]
    fn from_name_recognizes_temperature_units() {
        assert_eq!(Unit::from_name("celsius"), Some(Unit::Celcius));
        assert_eq!(Unit::from_name("fahrenheit"), Some(Unit::Fahrenheit));
        assert_eq!(Unit::from_name("kelvin"), Some(Unit::Kelvin));
    }

    #[test]
    fn from_name_ignores_case_and_spaces() {
        assert_eq!(Unit::from_name("  Celsius "), Some(Unit::Celcius));
        assert_eq!(Unit::from_name("KELVIN"), Some(Unit::Kelvin));
    }

    #[test]
    fn from_name_returns_none_for_unknown_unit() {
        assert_eq!(Unit::from_name("kelvi"), None);
        assert_eq!(Unit::from_name(""), None);
    }

    #[test]
    fn symbol_and_name() {
        assert_eq!(Unit::Celcius.symbol(), "°C");
        assert_eq!(Unit::Kelvin.symbol(), "K");
        assert_eq!(Unit::Fahrenheit.name(), "fahrenheit");
        assert_eq!(Unit::Miles.symbol(), "miles");
    }

    #[test]
    fn category_groups_units() {
        assert_eq!(Unit::Kelvin.category(), Category::Temperature);
        assert_eq!(Unit::Inch.category(), Category::Length);
        assert_eq!(Category::Temperature.name(), "temperature");
        assert_eq!(Category::Length.name(), "length");
     }

    #[test]
    fn every_unit_in_all_can_be_parsed_back_from_its_name() {
        for unit in Unit::ALL {
            assert_eq!(Unit::from_name(unit.name()), Some(unit));
        }
    }
}
