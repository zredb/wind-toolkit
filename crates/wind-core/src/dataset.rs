use crate::{WindClimate, WindField, WindTimeSeries, TurbineDefinition};

#[derive(Debug, Clone)]
pub struct DatasetMetadata {
    pub name: String,
    pub source: Option<String>,
    pub crs: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone)]
pub enum WindDataset {
    TimeSeries { metadata: DatasetMetadata, data: WindTimeSeries },
    WindClimate { metadata: DatasetMetadata, data: WindClimate },
    ResourceField { metadata: DatasetMetadata, data: WindField },
    Turbine { metadata: DatasetMetadata, data: TurbineDefinition },
    /// Container for model output or GIS/meteorological data not yet normalized
    /// into a more specialized domain type.
    External { metadata: DatasetMetadata, family: String },
}
