use crate::Grid2D;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    WindSpeed,
    WindPowerDensity,
    WeibullA,
    WeibullK,
    WindDirection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindUnit {
    MeterPerSecond,
    WattPerSquareMeter,
    MeterPerSecondScale,
    Dimensionless,
    Degree,
}

#[derive(Debug, Clone)]
pub struct WindFieldMetadata {
    pub name: String,
    pub kind: FieldKind,
    pub unit: WindUnit,
    pub height_m: Option<f32>,
    pub source_description: Option<String>,
}

#[derive(Debug, Clone)]
pub struct WindField {
    pub metadata: WindFieldMetadata,
    pub grid: Grid2D,
}
