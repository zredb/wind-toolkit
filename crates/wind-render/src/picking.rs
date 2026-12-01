use crate::Viewport2D;
use wind_core::{Grid2D, GridIndex};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridHit {
    pub index: GridIndex,
    pub value: f32,
}

pub fn pick_grid_cell(
    grid: &Grid2D,
    viewport: &Viewport2D,
    screen_x: f32,
    screen_y: f32,
) -> Option<GridHit> {
    let world = viewport.screen_to_world(screen_x, screen_y)?;
    let index = grid.index_at_world(world)?;
    let value = grid.value(index)?;
    Some(GridHit { index, value })
}
