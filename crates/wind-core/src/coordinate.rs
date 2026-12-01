/// Geographic coordinate in decimal degrees. This is not a projected coordinate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoPoint {
    pub longitude_deg: f64,
    pub latitude_deg: f64,
}

/// Projected/cartesian world coordinate. Units are defined by the dataset metadata.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldPoint {
    pub x: f64,
    pub y: f64,
}
