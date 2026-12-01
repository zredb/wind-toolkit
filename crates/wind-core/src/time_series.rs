#[derive(Debug, Clone)]
pub struct WindTimeSeries {
    /// Unix timestamp in seconds. Values must be strictly increasing for validated series.
    pub timestamps: Vec<i64>,
    pub wind_speed_ms: Vec<f32>,
    pub wind_direction_deg: Option<Vec<f32>>,
    pub temperature_c: Option<Vec<f32>>,
}

impl WindTimeSeries {
    pub fn validate(&self) -> Result<(), String> {
        let n = self.timestamps.len();
        if n == 0 { return Err("time series is empty".into()); }
        if self.wind_speed_ms.len() != n {
            return Err("wind speed length does not match timestamps".into());
        }
        if self.wind_direction_deg.as_ref().is_some_and(|v| v.len() != n) {
            return Err("wind direction length does not match timestamps".into());
        }
        if self.temperature_c.as_ref().is_some_and(|v| v.len() != n) {
            return Err("temperature length does not match timestamps".into());
        }
        if self.timestamps.windows(2).any(|w| w[0] >= w[1]) {
            return Err("timestamps must be strictly increasing".into());
        }
        Ok(())
    }
}
