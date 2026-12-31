use crate::unit::Unit;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// History entry for a conversion
pub const FILE_PATH: &str = "conversion.json";

/// Read history from file, return empty vector if file not found
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub value: f64,
    pub from: Unit,
    pub to: Unit,
    pub result: f64,
}

/// History of conversions
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct History {
    pub conversions: Vec<Record>,
}

impl History {
    
    /// Load history from file, return empty history if file not found
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let data = fs::read_to_string(path).with_context(|| format!("[ERROR] Failed to load file {}", path.display()))?;
        if data.trim().is_empty() {
            return Ok(Self::default());
        }
        serde_json::from_str(&data).with_context(
            || {
                format!(
                    "[ERROR] File content {} is not valid JSON history",
                    path.display()
                )
            }
        )
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let data = serde_json::to_string_pretty(self)?;
        fs::write(path, data).with_context(
            || format!(
                "[ERROR] Failed to save file {}", path.display()
            )
        )
    }

    pub fn add(&mut self, record: Record) {
        self.conversions.push(record);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// Create a temporary file path for testing, and remove it if exists
    fn temp_path(name: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("unitconv-test-{}-{name}.json", std::process::id()));
        let _ = fs::remove_file(&path);
        path
    }

    fn sample_record() -> Record {
        Record {
            value: 16000.0,
            from: Unit::Cm,
            to: Unit::Km,
            result: 0.16,
        }
    }

    #[test]
    fn load_missing_file_returns_empty_history() {
        let history = History::load(&temp_path("missing")).unwrap();
        assert!(history.conversions.is_empty());
    }

    #[test]
    fn load_empty_file_returns_empty_history() {
        let path = temp_path("empty");
        fs::write(&path, "").unwrap();
        assert!(History::load(&path).unwrap().conversions.is_empty());
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn save_then_load_returns_same_records() {
        let path = temp_path("roundtrip");
        let mut history = History::default();
        history.add(sample_record());
        history.save(&path).unwrap();

        let loaded = History::load(&path).unwrap();
        assert_eq!(loaded.conversions, vec![sample_record()]);
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn saved_json_uses_lowercase_unit_names() {
        let path = temp_path("json-shape");
        let mut history = History::default();
        history.add(sample_record());
        history.save(&path).unwrap();

        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"conversions\""));
        assert!(text.contains("\"from\": \"cm\""));
        assert!(text.contains("\"to\": \"km\""));
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn load_corrupted_file_is_an_error() {
        let path = temp_path("corrupted");
        fs::write(&path, "ini bukan json").unwrap();
        let err = History::load(&path).unwrap_err();
        assert!(err.to_string().contains("bukan JSON riwayat yang valid"));
        fs::remove_file(&path).unwrap();
    }
}
