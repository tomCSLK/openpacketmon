//! The choices of the last export of packets (format, separator of CSV, what text holds).

use serde::{Deserialize, Serialize};

use crate::config::conf::deserialize_or_default;

/// The format of an export
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    #[default]
    Pcap,
    Csv,
    Text,
}

/// What separates the fields of a CSV file
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum CsvSeparator {
    /// As RFC 4180 and other packet analyzers write it
    #[default]
    Comma,
    /// As a spreadsheet with German settings reads it
    Semicolon,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(default)]
pub struct ExportConf {
    #[serde(deserialize_with = "deserialize_or_default")]
    pub format: ExportFormat,
    #[serde(deserialize_with = "deserialize_or_default")]
    pub separator: CsvSeparator,
    /// Text: the layers of each packet below its line
    #[serde(deserialize_with = "deserialize_or_on")]
    pub layers: bool,
    /// Text: the bytes of each packet as a hex dump
    #[serde(deserialize_with = "deserialize_or_default")]
    pub bytes: bool,
}

impl Default for ExportConf {
    fn default() -> Self {
        Self {
            format: ExportFormat::default(),
            separator: CsvSeparator::default(),
            layers: true,
            bytes: false,
        }
    }
}

/// An invalid value falls back to the default, which is on
#[allow(clippy::unnecessary_wraps, reason = "serde expects a Result")]
fn deserialize_or_on<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    Ok(bool::deserialize(deserializer).unwrap_or(true))
}

#[cfg(test)]
mod tests {
    use super::{CsvSeparator, ExportFormat};
    use crate::config::conf::Conf;

    #[test]
    fn the_choices_of_the_export_are_kept_and_fall_back_to_the_defaults() {
        let old: Conf = toml::from_str("language = \"de\"\n").unwrap();
        assert_eq!(old.export.format, ExportFormat::Pcap);
        assert_eq!(old.export.separator, CsvSeparator::Comma);
        assert!(old.export.layers);
        assert!(!old.export.bytes);
        let invalid: Conf =
            toml::from_str("[export]\nformat = \"pdf\"\nlayers = 3\nbytes = true\n").unwrap();
        assert_eq!(invalid.export.format, ExportFormat::Pcap);
        assert!(invalid.export.layers);
        assert!(invalid.export.bytes);
        let mut conf = Conf::default();
        conf.export.format = ExportFormat::Csv;
        conf.export.separator = CsvSeparator::Semicolon;
        conf.export.layers = false;
        let written = toml::to_string(&conf).unwrap();
        assert!(written.contains("format = \"csv\""), "{written}");
        let read: Conf = toml::from_str(&written).unwrap();
        assert_eq!(read.export, conf.export);
    }
}
