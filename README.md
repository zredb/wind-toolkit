# Wind Toolkit

Rust workspace for wind-resource analysis and visualization.

## Workspace

- `wind-core`: GUI- and renderer-independent domain models: grids, wind fields,
  time series, wind climate and turbine curves.
- `wind-io`: format catalogue, reader/writer contracts, registry and WRG entry point.
- `wind-render`: chart contracts, viewport, picking and heatmap preparation.
- `wind-app`: small executable demonstrating the domain and rendering-preparation layers.

## File formats

The architecture catalogue includes:
- Wind climate: TAB, OWC, OMWC, LIB, GWC, PWC.
- Resource grids/results: WRG, RSF, WWR, WWF.
- Terrain/GIS: MAP, BNA, GRD, ASC, GeoTIFF, Shapefile, GeoJSON, GeoPackage.
- Meteorological models: NetCDF, GRIB, HDF5.
- Turbine: WTG, POW.
- Time series and exchange: CSV, TXT/DAT.
- Export targets: CSV, TXT, GeoTIFF, NetCDF, GeoPackage, Surfer GRD.

See [docs/file-formats.md](docs/file-formats.md) for the detailed matrix and caveats.

**Important:** the catalogue and reader interfaces are present, but these proprietary,
application-specific and scientific formats are not all parsed yet. The current
WRG reader is a placeholder. Production support requires format specifications
and real fixture files. `ImplementationStatus::Planned` makes this explicit.

## Build

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo run -p wind-app
```

## Architecture decisions

1. Domain data does not depend on GPUI, wgpu, or figgy-renderer.
2. `wind-render` prepares display data and defines renderer contracts. Concrete
   GPUI/wgpu/figgy adapters should live in separate crates.
3. Keep original grid indices in every display primitive so picking can return
   the source cell, even after future LOD/aggregation.
4. Streaming, LOD and downsampling are separate concerns.
5. Never infer a producer-specific format schema from its extension alone.

## Real sample data

The package includes two authentic WRG files supplied by the project owner under `examples/data/wrg/`. They are copied byte-for-byte; see `docs/sample-data-manifest.json` for provenance, dimensions, record counts and SHA-256 hashes. Run `python scripts_verify_sample_data.py` to verify them.

No other native-format fixtures are included yet. In particular, do not treat generated/demo values as authentic wind measurements or resource data. See `examples/data/README.md` for the missing-format list and authoritative source references for NLR WIND Toolkit CSV/SRW and Copernicus ERA5.
