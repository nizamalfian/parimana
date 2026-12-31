mod commands;
mod converter;
mod history;
mod unit;

pub use commands::{Cli, Commands};
pub use unit::Unit;

use anyhow::{Ok, Result, anyhow, bail};

use history::{History, Record};
use std::path::Path;

/// Change unit text to be 'Unit', or something error
/// `role` contains "origin" atau "target" for user to know what incorrect argument is.
fn parse_unit(input: &str, role: &str) -> Result<Unit> {
    Unit::from_name(input).ok_or_else(|| anyhow!("[ERROR] Unit {role} '{input}' is unknown"))
}

pub fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::Convert { from, to, value } => {
            if !value.is_finite() {
                bail!("[ERROR] Value '{value}' is not invalid number");
            }

            let from = parse_unit(&from, "origin")?;
            let to = parse_unit(&to, "target")?;

            let result = converter::convert(value, from, to)?;
            if !result.is_finite() {
                bail!("[ERROR] Conversion result '{result}' is too large");
            }
            println!("{}", converter::format_conversion(value, from, result, to));
            save_record(Record {
                value,
                from,
                to,
                result,
            })?;
        }
        Commands::List => print_units(),
        Commands::History => print_history()?,
    }
    Ok(())
}

fn print_units() {
    println!("Supported units:");
    for (i, unit) in Unit::ALL.iter().enumerate() {
        println!("{}.  [{}]. {}", i + 1, unit.category().name(), unit.name());
    }
}

fn print_history() -> Result<()> {
    let history = History::load(Path::new(history::FILE_PATH))?;
    if history.conversions.is_empty() {
        println!("No conversion history yet.");
        return Ok(());
    }
    println!("Conversion history:");
    for (i, r) in history.conversions.iter().enumerate() {
        let line = converter::format_conversion(r.value, r.from, r.result, r.to);
        println!("{}. {line}", i + 1);
    }
    Ok(())
}

fn save_record(record: Record) -> Result<()> {
    let path = Path::new(history::FILE_PATH);
    let mut history = History::load(path)?;
    history.add(record);
    history.save(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_unit_error_mentions_unknown_name_and_role() {
        let err = parse_unit("kelvi", "target").unwrap_err();
        assert_eq!(err.to_string(), "[ERROR] Unit target 'kelvi' is unknown");
    }

    #[test]
    fn parse_unit_accepts_known_unit() {
        assert_eq!(parse_unit("celsius", "asal").unwrap(), Unit::Celsius);
    }
}
