use crate::Rect;
use wind_core::WorldPoint;
use std::fmt;

#[derive(Debug, Clone)]
pub struct ChartModel {
    pub title: String,
    pub world_bounds: Rect,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ChartHit {
    GridCell { row: usize, col: usize, value: f32 },
    DataPoint { series: usize, index: usize },
}

#[derive(Debug)]
pub struct RenderError(pub String);
impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.0) }
}
impl std::error::Error for RenderError {}

/// Backend contract. Concrete GPUI/wgpu/figgy implementations live in adapter crates.
pub trait ChartRenderer {
    fn resize(&mut self, width: u32, height: u32);
    fn hit_test(&self, screen_x: f32, screen_y: f32) -> Option<ChartHit>;
    fn world_to_screen(&self, point: WorldPoint) -> Option<(f32, f32)>;
}
