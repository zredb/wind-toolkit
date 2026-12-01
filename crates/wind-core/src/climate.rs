#[derive(Debug, Clone, Copy)]
pub struct WindClimateSector {
    pub direction_from_deg: f32,
    pub frequency: f32,
    pub weibull_a_ms: Option<f32>,
    pub weibull_k: Option<f32>,
    pub mean_speed_ms: Option<f32>,
    pub power_density_w_m2: Option<f32>,
}

#[derive(Debug, Clone)]
pub struct WindClimate {
    pub reference_height_m: Option<f32>,
    pub sectors: Vec<WindClimateSector>,
}
