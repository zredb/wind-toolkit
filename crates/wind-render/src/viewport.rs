use wind_core::WorldPoint;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Viewport2D {
    pub world: Rect,
    pub screen_width: f32,
    pub screen_height: f32,
}

impl Viewport2D {
    pub fn world_to_screen(&self, point: WorldPoint) -> Option<(f32, f32)> {
        let dx = self.world.max_x - self.world.min_x;
        let dy = self.world.max_y - self.world.min_y;
        if dx <= 0.0 || dy <= 0.0 || self.screen_width <= 0.0 || self.screen_height <= 0.0 {
            return None;
        }
        let x = ((point.x - self.world.min_x) / dx) as f32 * self.screen_width;
        // Screen Y grows downward; world Y is treated as increasing upward.
        let y = (1.0 - (point.y - self.world.min_y) / dy) as f32 * self.screen_height;
        Some((x, y))
    }

    pub fn screen_to_world(&self, x: f32, y: f32) -> Option<WorldPoint> {
        if self.screen_width <= 0.0 || self.screen_height <= 0.0 {
            return None;
        }
        let nx = (x / self.screen_width) as f64;
        let ny = 1.0 - (y / self.screen_height) as f64;
        Some(WorldPoint {
            x: self.world.min_x + nx * (self.world.max_x - self.world.min_x),
            y: self.world.min_y + ny * (self.world.max_y - self.world.min_y),
        })
    }
}
