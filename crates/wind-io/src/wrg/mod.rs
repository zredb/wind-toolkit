//! WRG support belongs in this module.
//!
//! Important: WRG variants differ in headers, record layout, coordinate systems,
//! height layers and sector encoding. Implement a parser only after selecting a
//! concrete specification and adding representative fixture files.

use crate::DataSourceError;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct WrgFile {
    path: PathBuf,
}

impl WrgFile {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DataSourceError> {
        let path = path.as_ref().to_path_buf();
        if !path.is_file() {
            return Err(DataSourceError::InvalidData(format!(
                "WRG file does not exist: {}", path.display()
            )));
        }
        Ok(Self { path })
    }

    pub fn path(&self) -> &Path { &self.path }

    pub fn validate_container(&self) -> Result<(), DataSourceError> {
        // Placeholder: actual binary/text structure validation is format-specific.
        let metadata = std::fs::metadata(&self.path)?;
        if metadata.len() == 0 {
            return Err(DataSourceError::InvalidData("WRG file is empty".into()));
        }
        Err(DataSourceError::UnsupportedFormat(
            "WRG parser not yet implemented; select a WRG specification and fixtures".into()
        ))
    }
}
