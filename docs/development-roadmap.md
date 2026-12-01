# Development roadmap

## Milestone 1 — format inventory and real fixtures
- [x] Format catalogue covering the discussed wind-resource formats
- [x] Normalized models for time series, wind climate, grids and turbine curves
- [x] Reader/writer traits and registry
- [ ] Collect real sample files and identify producer/version variants
- [ ] Implement WRG parser and golden-file tests
- [ ] Implement configurable CSV/TXT time-series import

## Milestone 2 — core wind-resource readers
- [ ] TAB and other wind-climate readers (OWC/OMWC/LIB/GWC/PWC)
- [ ] RSF/WWR/WWF readers after schema confirmation
- [ ] WTG/POW turbine data readers
- [ ] MAP and BNA terrain/boundary readers

## Milestone 3 — GIS and scientific data
- [ ] ASC and Surfer GRD
- [ ] GeoTIFF, Shapefile, GeoJSON, GeoPackage
- [ ] NetCDF and HDF5
- [ ] GRIB decoding and parameter metadata mapping
- [ ] CRS transformation and unit normalization

## Milestone 4 — visualization
- [x] Heatmap color mapping and cell preparation
- [ ] wgpu pipeline and texture/buffer upload
- [ ] GPUI host surface integration
- [ ] pan/zoom and hover tooltip
- [ ] wind rose, Weibull, contour and vector field

## Milestone 5 — scale and export
- [ ] tiled data source and streaming
- [ ] min/max envelope and spatial LOD
- [ ] GPU memory budget and eviction
- [ ] CSV/TXT, GeoTIFF, NetCDF, GeoPackage and Surfer GRD export
- [ ] representative performance benchmarks
