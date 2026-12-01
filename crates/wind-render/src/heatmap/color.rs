#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct ColorScale {
    pub min: f32,
    pub max: f32,
}

impl ColorScale {
    pub fn map(&self, value: f32) -> Color {
        if !value.is_finite() || !self.min.is_finite() || !self.max.is_finite() || self.max <= self.min {
            return Color { r: 0.5, g: 0.5, b: 0.5, a: 0.0 };
        }
        let t = ((value - self.min) / (self.max - self.min)).clamp(0.0, 1.0);
        // Simple blue -> cyan -> yellow -> red ramp; replaceable by user palettes.
        let stops = [
            (0.0, [0.10, 0.20, 0.80]),
            (0.33, [0.00, 0.75, 0.85]),
            (0.66, [0.95, 0.85, 0.10]),
            (1.0, [0.85, 0.10, 0.08]),
        ];
        let pair = stops.windows(2).find(|w| t >= w[0].0 && t <= w[1].0)
            .unwrap_or(&stops[2..4]);
        let local = (t - pair[0].0) / (pair[1].0 - pair[0].0);
        let lerp = |a: f32, b: f32| a + (b - a) * local;
        Color {
            r: lerp(pair[0].1[0], pair[1].1[0]),
            g: lerp(pair[0].1[1], pair[1].1[1]),
            b: lerp(pair[0].1[2], pair[1].1[2]),
            a: 1.0,
        }
    }
}
