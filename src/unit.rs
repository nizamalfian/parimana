#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Celcius,
    Fahrenheit,
    Kelvin,
}

impl Unit {
    /// Change user's text input to 'Unit'.
    /// Return 'None' if unit is unknown.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_lowercase().as_str() {
            "celsius" => Some(Unit::Celcius),
            "fahrenheit" => Some(Unit::Fahrenheit),
            "kelvin" => Some(Unit::Kelvin),
            _ => None,
        }
    }

    /// Unit name, used at error message and `list` command
    pub fn name(&self) -> &'static str {
        match self {
            Unit::Celcius => "celsius",
            Unit::Fahrenheit => "fahrenheit",
            Unit::Kelvin => "kelvin",
        }
    }

    /// Unit symbol, used when showing conversion result
    pub fn symbol(&self) -> &'static str {
        match self {
            Unit::Celcius => "°C",
            Unit::Fahrenheit => "°F",
            Unit::Kelvin => "K",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    }
}
