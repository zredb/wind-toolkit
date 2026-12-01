use wind_core::{FieldKind, Grid2D, WindField, WindFieldMetadata, WindUnit, WorldPoint};
use wind_render::heatmap::{prepare_heatmap, ColorScale};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Synthetic 5 x 6 grid: replace this with a real WRG data source.
    let rows = 5;
    let cols = 6;
    let values: Vec<f32> = (0..rows * cols)
        .map(|i| 5.0 + (i as f32 * 0.37).sin() * 2.0 + (i % cols) as f32 * 0.15)
        .collect();

    let grid = Grid2D::new(
        rows,
        cols,
        WorldPoint { x: 250_000.0, y: 2_500_000.0 },
        100.0,
        100.0,
        values,
    )?;

    let field = WindField {
        metadata: WindFieldMetadata {
            name: "Mean wind speed".into(),
            kind: FieldKind::WindSpeed,
            unit: WindUnit::MeterPerSecond,
            height_m: Some(100.0),
            source_description: Some("Synthetic demonstration grid".into()),
        },
        grid,
    };

    let cells = prepare_heatmap(
        &field.grid,
        ColorScale { min: 3.0, max: 9.0 },
    );

    println!("Wind Toolkit architecture demo");
    println!("Field: {}", field.metadata.name);
    println!("Grid: {} x {}", field.grid.shape().rows, field.grid.shape().cols);
    println!("Prepared heatmap cells: {}", cells.len());
    println!("Next: connect a real WRG reader and a GPUI/wgpu renderer.");

    Ok(())
}
