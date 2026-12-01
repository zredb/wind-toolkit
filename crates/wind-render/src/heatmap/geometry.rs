use super::{Color, ColorScale};
use wind_core::{Grid2D, GridIndex};

/// CPU-side instance data prepared for a future GPU instanced renderer.
#[derive(Debug, Clone, Copy)]
pub struct HeatCellInstance {
    pub index: GridIndex,
    pub center_x: f64,
    pub center_y: f64,
    pub color: Color,
}

pub fn prepare_heatmap(grid: &Grid2D, scale: ColorScale) -> Vec<HeatCellInstance> {
    let shape = grid.shape();
    let mut cells = Vec::with_capacity(shape.rows * shape.cols);
    for row in 0..shape.rows {
        for col in 0..shape.cols {
            let index = GridIndex { row, col };
            let Some(value) = grid.value(index) else { continue };
            if !value.is_finite() { continue; }
            let Some(center) = grid.world_at(index) else { continue };
            cells.push(HeatCellInstance {
                index,
                center_x: center.x,
                center_y: center.y,
                color: scale.map(value),
            });
        }
    }
    cells
}
