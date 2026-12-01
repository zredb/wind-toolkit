use wind_core::WindField;
use std::fmt;

#[derive(Debug)]
pub enum DataSourceError {
    Io(std::io::Error),
    UnsupportedFormat(String),
    InvalidData(String),
}

impl fmt::Display for DataSourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O error: {e}"),
            Self::UnsupportedFormat(s) => write!(f, "unsupported format: {s}"),
            Self::InvalidData(s) => write!(f, "invalid wind data: {s}"),
        }
    }
}
impl std::error::Error for DataSourceError {}
impl From<std::io::Error> for DataSourceError {
    fn from(value: std::io::Error) -> Self { Self::Io(value) }
}

/// File readers and remote providers implement this boundary.
pub trait WindDataSource {
    fn description(&self) -> &str;
    fn load_field(&self, field_name: &str) -> Result<WindField, DataSourceError>;
}
