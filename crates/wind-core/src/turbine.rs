#[derive(Debug, Clone, Copy)]
pub struct TurbineCurvePoint {
    pub wind_speed_ms: f32,
    pub power_kw: Option<f32>,
    pub thrust_coefficient: Option<f32>,
}

#[derive(Debug, Clone)]
pub struct TurbineDefinition {
    pub name: String,
    pub rated_power_kw: Option<f64>,
    pub hub_height_m: Option<f32>,
    pub rotor_diameter_m: Option<f32>,
    pub curve: Vec<TurbineCurvePoint>,
}
