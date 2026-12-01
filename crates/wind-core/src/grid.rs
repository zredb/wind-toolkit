use crate::WorldPoint;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GridIndex {
    pub row: usize,
    pub col: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridShape {
    pub rows: usize,
    pub cols: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GridError {
    EmptyGrid,
    ValueCountMismatch { expected: usize, actual: usize },
    InvalidSpacing,
    IndexOutOfBounds(GridIndex),
}

impl fmt::Display for GridError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyGrid => write!(f, "grid dimensions must be non-zero"),
            Self::ValueCountMismatch { expected, actual } =>
                write!(f, "expected {expected} values, got {actual}"),
            Self::InvalidSpacing => write!(f, "grid spacing must be finite and non-zero"),
            Self::IndexOutOfBounds(i) => write!(f, "grid index out of bounds: ({}, {})", i.row, i.col),
        }
    }
}

impl std::error::Error for GridError {}

/// Regular row-major 2D grid. `origin` is the world coordinate of cell (0, 0).
#[derive(Debug, Clone)]
pub struct Grid2D {
    shape: GridShape,
    origin: WorldPoint,
    spacing_x: f64,
    spacing_y: f64,
    values: Vec<f32>,
}

impl Grid2D {
    pub fn new(
        rows: usize,
        cols: usize,
        origin: WorldPoint,
        spacing_x: f64,
        spacing_y: f64,
        values: Vec<f32>,
    ) -> Result<Self, GridError> {
        if rows == 0 || cols == 0 {
            return Err(GridError::EmptyGrid);
        }
        if !spacing_x.is_finite() || !spacing_y.is_finite()
            || spacing_x == 0.0 || spacing_y == 0.0 {
            return Err(GridError::InvalidSpacing);
        }
        let expected = rows.checked_mul(cols).ok_or(GridError::EmptyGrid)?;
        if values.len() != expected {
            return Err(GridError::ValueCountMismatch { expected, actual: values.len() });
        }
        Ok(Self {
            shape: GridShape { rows, cols },
            origin,
            spacing_x,
            spacing_y,
            values,
        })
    }

    pub fn shape(&self) -> GridShape { self.shape }
    pub fn origin(&self) -> WorldPoint { self.origin }
    pub fn spacing(&self) -> (f64, f64) { (self.spacing_x, self.spacing_y) }
    pub fn values(&self) -> &[f32] { &self.values }

    pub fn value(&self, index: GridIndex) -> Option<f32> {
        self.offset(index).map(|offset| self.values[offset])
    }

    pub fn world_at(&self, index: GridIndex) -> Option<WorldPoint> {
        self.offset(index)?;
        Some(WorldPoint {
            x: self.origin.x + index.col as f64 * self.spacing_x,
            y: self.origin.y + index.row as f64 * self.spacing_y,
        })
    }

    pub fn index_at_world(&self, point: WorldPoint) -> Option<GridIndex> {
        let col = ((point.x - self.origin.x) / self.spacing_x).round();
        let row = ((point.y - self.origin.y) / self.spacing_y).round();
        if !row.is_finite() || !col.is_finite() || row < 0.0 || col < 0.0 {
            return None;
        }
        let index = GridIndex { row: row as usize, col: col as usize };
        self.offset(index).map(|_| index)
    }

    fn offset(&self, index: GridIndex) -> Option<usize> {
        if index.row >= self.shape.rows || index.col >= self.shape.cols {
            return None;
        }
        Some(index.row * self.shape.cols + index.col)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_major_access_and_world_mapping() {
        let grid = Grid2D::new(
            2, 3, WorldPoint { x: 100.0, y: 200.0 }, 10.0, 20.0,
            vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
        ).unwrap();

        let index = GridIndex { row: 1, col: 2 };
        assert_eq!(grid.value(index), Some(6.0));
        assert_eq!(grid.world_at(index), Some(WorldPoint { x: 120.0, y: 220.0 }));
        assert_eq!(grid.index_at_world(WorldPoint { x: 120.0, y: 220.0 }), Some(index));
    }
}
