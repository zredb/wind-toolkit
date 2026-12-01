# Architecture

```text
GPUI application
  ├── project/workspace UI
  ├── chart host and input routing
  └── wind application services
        ├── wind-core (domain)
        ├── wind-io (format catalogue, readers, writers, registry)
        └── wind-render (chart models and display preparation)
              ├── wind-figgy (future generic-chart adapter)
              └── wind-wgpu (future domain renderer)
```

## Data and format layer

`wind-core` owns normalized domain types: `WindTimeSeries`, `WindClimate`,
`WindField`, `Grid2D`, and `TurbineDefinition`.

`wind-io` owns format-specific concerns. `FormatRegistry` registers independent
`FormatReader` and `FormatWriter` implementations. The central catalogue is a
capability/discovery matrix, not a claim that all parsers are already complete.

Use content probing in addition to extension matching. Keep producer/version
profiles separate for formats whose schemas are not universal.

## Rendering layer

`Viewport2D` maps world coordinates to screen coordinates. `GridHit` maps a
screen click back to the original grid cell. The heatmap module currently creates
CPU-side colored cell instances; it does not perform GPU rendering yet.

## Large datasets

For large grids, do not create one GPUI element per cell. Upload contiguous arrays
to GPU buffers/textures. Keep a stable source index mapping for picking. Add tiled
loading and LOD after correctness is established.
