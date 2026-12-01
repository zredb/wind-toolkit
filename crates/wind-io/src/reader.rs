use crate::{DataSourceError, FormatId};
use std::path::Path;
use wind_core::WindDataset;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeResult {
    Match,
    Maybe,
    NoMatch,
}

/// A format reader should validate content, not trust the filename extension alone.
pub trait FormatReader: Send + Sync {
    fn format(&self) -> FormatId;
    fn probe(&self, path: &Path) -> Result<ProbeResult, DataSourceError>;
    fn read(&self, path: &Path) -> Result<WindDataset, DataSourceError>;
}

pub trait FormatWriter: Send + Sync {
    fn format(&self) -> FormatId;
    fn write(&self, dataset: &WindDataset, path: &Path) -> Result<(), DataSourceError>;
}
